//! 重合修剪面的内部边界压印。

mod boundary_equivalence;
mod boundary_index;
mod graph_coverage;
mod timing;

use boundary_equivalence::{
    authority_curve, boundary_may_enter_other, face_has_equivalent_boundary, point_location,
};
use graph_coverage::{continuation_strand, graph_uncovered_ranges};

extern crate alloc;

use alloc::{format, vec::Vec};
use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, FaceId, ParameterFaceLocation, TessellatedParameterFace,
};

use crate::{
    ExactCircle3, ExactFacePairIntersectionOptions, ExactIntersectionCurve3,
    ExactIntersectionTrimError, ExactLine, IntersectionFaceRef, IntersectionGraphError,
    IntersectionOperand,
    exact_intersection_trim::{FaceParameterization, trim_intersection_curve_on_face_geometry},
};

pub(super) use boundary_index::{PreparedFaceBoundary, TopologyBoundaryIndex};
use timing::{CoincidentImprintStage, CoincidentImprintTiming};

/// 重合修剪面边界压印错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoincidentFaceImprintError {
    /// 面、环、边或参数域引用失效。
    InvalidTopology,
    /// 重合面不具备可投影的解析参数化。
    UnsupportedSurface,
    /// 真正进入对方内部的边界曲线尚无权威交线表示。
    UnsupportedBoundaryCurve(EdgeId),
    /// 边界区间无法同步裁剪到两张修剪面，并保留可重放参数上下文。
    Trim {
        /// 提供权威空间曲线的边界边。
        edge: EdgeId,
        /// 转换到权威曲线后的原生参数区间位模式。
        range_bits: [u32; 2],
        /// 双面同步裁剪的原始失败原因。
        source: ExactIntersectionTrimError,
    },
    /// 压印边无法加入全局交线图。
    Graph(IntersectionGraphError),
}

impl fmt::Display for CoincidentFaceImprintError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTopology => formatter.write_str("重合面拓扑或参数域无效"),
            Self::UnsupportedSurface => formatter.write_str("重合面缺少可投影的解析参数化"),
            Self::UnsupportedBoundaryCurve(edge) => {
                write!(formatter, "内部边界 {:?} 尚无权威交线曲线表示", edge)
            }
            Self::Trim {
                edge,
                range_bits,
                source,
            } => write!(
                formatter,
                "重合边界 {:?} 在原生参数区间 ({}, {}) 同步裁剪失败: {source}",
                edge,
                f32::from_bits(range_bits[0]),
                f32::from_bits(range_bits[1]),
            ),
            Self::Graph(error) => write!(formatter, "重合边界交线图构造失败: {error}"),
        }
    }
}

/// 将双方严格位于另一修剪面内部的边界区段加入共享交线图。
pub(super) fn imprint_coincident_face_boundaries(
    graph: &mut crate::ExactIntersectionGraph,
    target: &BRepTopology,
    target_face: FaceId,
    tool: &BRepTopology,
    tool_face: FaceId,
    boundaries: [&PreparedFaceBoundary; 2],
    options: ExactFacePairIntersectionOptions,
) -> Result<(), CoincidentFaceImprintError> {
    let mut timing = CoincidentImprintTiming::start(target_face, tool_face);
    let target_geometry = &target
        .faces
        .get(target_face.0)
        .ok_or(CoincidentFaceImprintError::InvalidTopology)?
        .surface;
    let tool_geometry = &tool
        .faces
        .get(tool_face.0)
        .ok_or(CoincidentFaceImprintError::InvalidTopology)?
        .surface;
    let target_parameterization = FaceParameterization::from_geometry(target_geometry)
        .ok_or(CoincidentFaceImprintError::UnsupportedSurface)?;
    let tool_parameterization = FaceParameterization::from_geometry(tool_geometry)
        .ok_or(CoincidentFaceImprintError::UnsupportedSurface)?;
    let target_domain = crate::exact_face_preparation::prepare_tessellated_face_domain(
        target,
        target_face,
        options.domain,
    )
    .map_err(|_| CoincidentFaceImprintError::InvalidTopology)?;
    let tool_domain = crate::exact_face_preparation::prepare_tessellated_face_domain(
        tool,
        tool_face,
        options.domain,
    )
    .map_err(|_| CoincidentFaceImprintError::InvalidTopology)?;
    let mut trim_options = options.trim;
    trim_options.geometric_tolerance = trim_options
        .geometric_tolerance
        .max(options.geometric_tolerance);
    trim_options.parameter_tolerance = trim_options
        .parameter_tolerance
        .max(options.geometric_tolerance);
    trim_options.surface_tolerance = trim_options
        .surface_tolerance
        .max(options.geometric_tolerance);

    let context = ImprintContext {
        target,
        target_face,
        target_geometry,
        target_parameterization,
        target_domain: &target_domain,
        target_boundary: boundaries[0],
        tool,
        tool_face,
        tool_geometry,
        tool_parameterization,
        tool_domain: &tool_domain,
        tool_boundary: boundaries[1],
        trim_options,
        tolerance: options.geometric_tolerance,
    };
    imprint_face_boundaries(graph, &context, BoundaryOwner::Target, &mut timing)?;
    imprint_face_boundaries(graph, &context, BoundaryOwner::Tool, &mut timing)?;
    timing.finish();
    Ok(())
}

#[derive(Clone, Copy)]
enum BoundaryOwner {
    Target,
    Tool,
}

struct ImprintContext<'a> {
    target: &'a BRepTopology,
    target_face: FaceId,
    target_geometry: &'a rcmg_topo::SurfaceGeometry,
    target_parameterization: FaceParameterization<'a>,
    target_domain: &'a TessellatedParameterFace,
    target_boundary: &'a PreparedFaceBoundary,
    tool: &'a BRepTopology,
    tool_face: FaceId,
    tool_geometry: &'a rcmg_topo::SurfaceGeometry,
    tool_parameterization: FaceParameterization<'a>,
    tool_domain: &'a TessellatedParameterFace,
    tool_boundary: &'a PreparedFaceBoundary,
    trim_options: crate::ExactIntersectionTrimOptions,
    tolerance: f32,
}

fn imprint_face_boundaries(
    graph: &mut crate::ExactIntersectionGraph,
    context: &ImprintContext<'_>,
    owner: BoundaryOwner,
    timing: &mut CoincidentImprintTiming,
) -> Result<(), CoincidentFaceImprintError> {
    let (
        topology,
        other_topology,
        other_geometry,
        other_parameterization,
        other_domain,
        boundary,
        other_boundary,
    ) = match owner {
        BoundaryOwner::Target => (
            context.target,
            context.tool,
            context.tool_geometry,
            context.tool_parameterization,
            context.tool_domain,
            context.target_boundary,
            context.tool_boundary,
        ),
        BoundaryOwner::Tool => (
            context.tool,
            context.target,
            context.target_geometry,
            context.target_parameterization,
            context.target_domain,
            context.tool_boundary,
            context.target_boundary,
        ),
    };
    for edge_id in boundary.edges().iter().copied() {
        if timing.measure(CoincidentImprintStage::SeamLookup, || {
            boundary.is_internal_same_support_seam(edge_id)
        }) {
            continue;
        }
        let edge = topology
            .edges
            .get(edge_id.0)
            .ok_or(CoincidentFaceImprintError::InvalidTopology)?;
        // 零参数跨度没有边界测度，不能进入同步裁剪；完整周期边的跨度非零，
        // 即使空间端点重合也会继续参与压印。
        if edge.parameter_range.0 == edge.parameter_range.1 {
            continue;
        }
        if timing.measure(CoincidentImprintStage::BoundaryMatch, || {
            face_has_equivalent_boundary(
                other_topology,
                other_boundary.edges(),
                &edge.curve,
                edge.parameter_range,
                context.tolerance,
            )
        })? {
            continue;
        }
        let Some((curve, range)) = authority_curve(&edge.curve, edge.parameter_range) else {
            if boundary_may_enter_other(
                &edge.curve,
                edge.parameter_range,
                other_parameterization,
                other_domain,
                context.tolerance,
            ) {
                return Err(CoincidentFaceImprintError::UnsupportedBoundaryCurve(
                    edge_id,
                ));
            }
            continue;
        };
        // 局部圆弧参数换到权威圆参考轴后，低于坐标量化分辨率的微区间
        // 可能塌缩为同一参数；它没有可裁剪的几何测度。
        if range.0 == range.1 {
            continue;
        }
        let intervals = timing
            .measure(CoincidentImprintStage::DualTrim, || {
                trim_intersection_curve_on_face_geometry(
                    &curve,
                    range,
                    other_geometry,
                    other_domain,
                    context.trim_options,
                    context.tolerance,
                )
            })
            .map_err(|source| CoincidentFaceImprintError::Trim {
                edge: edge_id,
                range_bits: [range.0.to_bits(), range.1.to_bits()],
                source,
            })?;
        for interval in intervals {
            let middle = curve.evaluate((interval.start + interval.end) * 0.5);
            if timing.measure(CoincidentImprintStage::DomainClassification, || {
                point_location(
                    other_parameterization,
                    other_domain,
                    middle,
                    context.tolerance,
                )
            }) != Some(ParameterFaceLocation::Inside)
            {
                continue;
            }
            let range = (interval.start, interval.end);
            let uncovered = timing.measure(CoincidentImprintStage::GraphCoverage, || {
                graph_uncovered_ranges(
                    graph,
                    &curve,
                    range,
                    context.target_face,
                    context.tool_face,
                    context.tolerance,
                )
            });
            for range in uncovered {
                let graph_edge = timing.measure(CoincidentImprintStage::GraphInsertion, || {
                    let inherited_strand = continuation_strand(
                        graph,
                        &curve,
                        range,
                        context.target_face,
                        context.tool_face,
                        context.tolerance,
                    );
                    let previous_edge_count = graph.edges.len();
                    let graph_edge = graph
                        .add_segment(
                            curve.clone(),
                            range,
                            IntersectionFaceRef {
                                operand: IntersectionOperand::Target,
                                face_id: context.target_face,
                            },
                            IntersectionFaceRef {
                                operand: IntersectionOperand::Tool(0),
                                face_id: context.tool_face,
                            },
                            format!(
                                "coincident-target-face-{}:tool-face-{}:boundary-edge-{}",
                                context.target_face.0, context.tool_face.0, edge_id.0
                            ),
                        )
                        .map_err(|error| {
                            super::graph_diagnostic::trace(
                                &curve,
                                range,
                                context.tolerance,
                                &error,
                            );
                            CoincidentFaceImprintError::Graph(error)
                        })?;
                    if graph_edge.0 >= previous_edge_count
                        && let Some(strand) = inherited_strand
                    {
                        graph.edges[graph_edge.0].strand_id = strand;
                    }
                    Ok::<_, CoincidentFaceImprintError>(graph_edge)
                })?;
                if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
                    std::eprintln!(
                        "RCMG coincident boundary imprint: graph_edge={:?}, target_face={:?}, tool_face={:?}, source_edge={:?}, range={:?}",
                        graph_edge,
                        context.target_face,
                        context.tool_face,
                        edge_id,
                        range,
                    );
                }
            }
        }
    }
    Ok(())
}
