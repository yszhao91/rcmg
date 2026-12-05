//! 两个解析 B-Rep 操作数之间的交线图与接触语义构建。

mod coincident_imprint;
mod face_candidates;
mod graph_diagnostic;
mod timing;

extern crate alloc;

use alloc::{format, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId};

use crate::exact_face_bounds::face_bounds;
use crate::{
    AnalyticFacePreparationCache, ExactFacePairIntersection, ExactFacePairIntersectionError,
    ExactFacePairIntersectionOptions, ExactFacePairRelation, ExactIntersectionGraph,
    IntersectionFaceRef, IntersectionGraphError, IntersectionOperand,
    exact_face_pair_intersection::intersect_analytic_face_pair_with_prepared_domains,
};
pub use coincident_imprint::CoincidentFaceImprintError;
use coincident_imprint::{
    PreparedFaceBoundary, TopologyBoundaryIndex, imprint_coincident_face_boundaries,
};
use face_candidates::candidate_tool_faces;
use timing::{IntersectionBuildStage, IntersectionBuildTiming};

/// 一对切触面及其离散接触点。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactFaceContact {
    /// 目标体面。
    pub target_face: FaceId,
    /// 工具体面。
    pub tool_face: FaceId,
    /// 离散接触点；曲线切触时可以为空。
    pub points: Vec<XYZ<f32>>,
}

/// 一对支撑面重合的修剪面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactCoincidentFacePair {
    /// 目标体面。
    pub target_face: FaceId,
    /// 工具体面。
    pub tool_face: FaceId,
}

/// 两个操作数的完整解析求交集合。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactAnalyticIntersectionSet {
    /// 横截交线拓扑图。
    pub graph: ExactIntersectionGraph,
    /// 切触面记录。
    pub contacts: Vec<ExactFaceContact>,
    /// 支撑面重合记录。
    pub coincident_faces: Vec<ExactCoincidentFacePair>,
    /// 通过空间宽相、进入解析窄相位的面对分类结果。
    pub face_pairs: Vec<ExactFacePairIntersection>,
}

/// 操作数交线图构建错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactIntersectionBuildError {
    /// 交线图容差无效。
    InvalidOptions,
    /// 一个面对求交失败。
    FacePair {
        /// 目标操作数中的面标识符。
        target_face: FaceId,
        /// 工具操作数中的面标识符。
        tool_face: FaceId,
        /// 底层操作返回的具体错误。
        error: ExactFacePairIntersectionError,
    },
    /// 重合修剪面的内部边界无法压入双方交线图。
    CoincidentImprint {
        /// 目标操作数中的面标识符。
        target_face: FaceId,
        /// 工具操作数中的面标识符。
        tool_face: FaceId,
        /// 边界压印失败原因。
        error: CoincidentFaceImprintError,
    },
    /// 交线图拓扑构造失败。
    Graph(IntersectionGraphError),
}

impl fmt::Display for ExactIntersectionBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOptions => formatter.write_str("解析交线图构建选项无效"),
            Self::FacePair {
                target_face,
                tool_face,
                error,
            } => write!(
                formatter,
                "目标面 {:?} 与工具面 {:?} 求交失败: {error}",
                target_face, tool_face,
            ),
            Self::CoincidentImprint {
                target_face,
                tool_face,
                error,
            } => write!(
                formatter,
                "目标重合面 {:?} 与工具重合面 {:?} 的修剪边界压印失败: {error}",
                target_face, tool_face,
            ),
            Self::Graph(error) => write!(formatter, "解析交线图构造失败: {error}"),
        }
    }
}

/// 遍历两个操作数的指定面集合，构建横截交线图与接触语义。
pub fn build_analytic_intersection_set(
    target: &BRepTopology,
    target_faces: &[FaceId],
    tool: &BRepTopology,
    tool_faces: &[FaceId],
    options: ExactFacePairIntersectionOptions,
) -> Result<ExactAnalyticIntersectionSet, ExactIntersectionBuildError> {
    let mut cache = AnalyticFacePreparationCache::default();
    build_analytic_intersection_set_with_cache(
        target,
        target_faces,
        tool,
        tool_faces,
        options,
        &mut cache,
    )
}

/// 使用共享参数域缓存批量构建横截交线图。
pub(crate) fn build_analytic_intersection_set_with_cache(
    target: &BRepTopology,
    target_faces: &[FaceId],
    tool: &BRepTopology,
    tool_faces: &[FaceId],
    options: ExactFacePairIntersectionOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<ExactAnalyticIntersectionSet, ExactIntersectionBuildError> {
    if !options.geometric_tolerance.is_finite() || options.geometric_tolerance <= 0.0 {
        return Err(ExactIntersectionBuildError::InvalidOptions);
    }
    let mut timing = IntersectionBuildTiming::start();
    let mut graph = ExactIntersectionGraph::new(options.geometric_tolerance)
        .map_err(ExactIntersectionBuildError::Graph)?;
    let mut contacts = Vec::new();
    let mut coincident_faces = Vec::new();
    let mut face_pairs = Vec::new();
    let (target_bounds, tool_bounds) = timing.measure(IntersectionBuildStage::FaceBounds, || {
        let target_bounds = target_faces
            .iter()
            .map(|face| face_bounds(target, *face))
            .collect::<Vec<_>>();
        let tool_bounds = tool_faces
            .iter()
            .map(|face| face_bounds(tool, *face))
            .collect::<Vec<_>>();
        (target_bounds, tool_bounds)
    });
    let candidate_tools = timing.measure(IntersectionBuildStage::BroadPhase, || {
        candidate_tool_faces(&target_bounds, &tool_bounds, options.geometric_tolerance)
    });
    let mut target_domains = alloc::vec![None; target_faces.len()];
    let mut tool_domains = alloc::vec![None; tool_faces.len()];
    let mut target_boundaries = (0..target_faces.len()).map(|_| None).collect::<Vec<_>>();
    let mut tool_boundaries = (0..tool_faces.len()).map(|_| None).collect::<Vec<_>>();
    let mut target_boundary_index = None;
    let mut tool_boundary_index = None;
    for (target_index, target_face) in target_faces.iter().copied().enumerate() {
        for tool_index in candidate_tools[target_index].iter().copied() {
            let tool_face = tool_faces[tool_index];
            if target_domains[target_index].is_none() {
                target_domains[target_index] = Some(timing.measure(
                    IntersectionBuildStage::DomainPreparation,
                    || {
                        cache
                            .prepare_domain(target, target_face, options.domain)
                            .map_err(|error| ExactIntersectionBuildError::FacePair {
                                target_face,
                                tool_face,
                                error: ExactFacePairIntersectionError::ParameterDomain {
                                    face_id: target_face,
                                    error,
                                },
                            })
                    },
                )?);
            }
            if tool_domains[tool_index].is_none() {
                tool_domains[tool_index] = Some(timing.measure(
                    IntersectionBuildStage::DomainPreparation,
                    || {
                        cache
                            .prepare_domain(tool, tool_face, options.domain)
                            .map_err(|error| ExactIntersectionBuildError::FacePair {
                                target_face,
                                tool_face,
                                error: ExactFacePairIntersectionError::ParameterDomain {
                                    face_id: tool_face,
                                    error,
                                },
                            })
                    },
                )?);
            }
            #[cfg(feature = "std")]
            let pair_started =
                crate::exact_boolean_trace::timing_enabled().then(std::time::Instant::now);
            let pair = timing
                .measure(IntersectionBuildStage::FaceIntersection, || {
                    intersect_analytic_face_pair_with_prepared_domains(
                        target,
                        target_face,
                        target_domains[target_index]
                            .as_deref()
                            .expect("目标面域已准备"),
                        tool,
                        tool_face,
                        tool_domains[tool_index].as_deref().expect("工具面域已准备"),
                        options,
                    )
                })
                .map_err(|error| ExactIntersectionBuildError::FacePair {
                    target_face,
                    tool_face,
                    error,
                })?;
            #[cfg(feature = "std")]
            if let Some(started) = pair_started {
                let elapsed = started.elapsed();
                if elapsed >= std::time::Duration::from_millis(1) {
                    std::eprintln!(
                        "RCMG face pair timing: target={target_face:?}, target_kind={}, tool={tool_face:?}, tool_kind={}, relation={:?}, curves={}, elapsed={elapsed:?}",
                        trace_surface_kind(&target.faces[target_face.0].surface),
                        trace_surface_kind(&tool.faces[tool_face.0].surface),
                        pair.relation,
                        pair.curves.len(),
                    );
                }
            }
            match pair.relation {
                ExactFacePairRelation::Transverse => {
                    timing.measure(IntersectionBuildStage::GraphInsertion, || {
                        for (index, segment) in pair.curves.iter().enumerate() {
                            graph
                                .add_segment(
                                    segment.curve.clone(),
                                    (segment.interval.start, segment.interval.end),
                                    IntersectionFaceRef {
                                        operand: IntersectionOperand::Target,
                                        face_id: target_face,
                                    },
                                    IntersectionFaceRef {
                                        operand: IntersectionOperand::Tool(0),
                                        face_id: tool_face,
                                    },
                                    format!(
                                        "target-face-{}:tool-face-{}:segment-{index}",
                                        target_face.0, tool_face.0
                                    ),
                                )
                                .map_err(|error| {
                                    graph_diagnostic::trace(
                                        &segment.curve,
                                        (segment.interval.start, segment.interval.end),
                                        options.geometric_tolerance,
                                        &error,
                                    );
                                    ExactIntersectionBuildError::Graph(error)
                                })?;
                        }
                        Ok::<(), ExactIntersectionBuildError>(())
                    })?;
                }
                ExactFacePairRelation::Tangent => contacts.push(ExactFaceContact {
                    target_face,
                    tool_face,
                    points: pair.contact_points.clone(),
                }),
                ExactFacePairRelation::Coincident => {
                    coincident_faces.push(ExactCoincidentFacePair {
                        target_face,
                        tool_face,
                    });
                    timing
                        .measure(IntersectionBuildStage::CoincidentImprint, || {
                            if target_boundary_index.is_none() {
                                target_boundary_index = Some(TopologyBoundaryIndex::new(target)?);
                            }
                            if tool_boundary_index.is_none() {
                                tool_boundary_index = Some(TopologyBoundaryIndex::new(tool)?);
                            }
                            if target_boundaries[target_index].is_none() {
                                target_boundaries[target_index] = Some(PreparedFaceBoundary::new(
                                    target,
                                    target_face,
                                    target_boundary_index
                                        .as_ref()
                                        .expect("目标拓扑边界索引已准备"),
                                    options.geometric_tolerance,
                                )?);
                            }
                            if tool_boundaries[tool_index].is_none() {
                                tool_boundaries[tool_index] = Some(PreparedFaceBoundary::new(
                                    tool,
                                    tool_face,
                                    tool_boundary_index
                                        .as_ref()
                                        .expect("工具拓扑边界索引已准备"),
                                    options.geometric_tolerance,
                                )?);
                            }
                            imprint_coincident_face_boundaries(
                                &mut graph,
                                target,
                                target_face,
                                tool,
                                tool_face,
                                [
                                    target_boundaries[target_index]
                                        .as_ref()
                                        .expect("目标边界索引已准备"),
                                    tool_boundaries[tool_index]
                                        .as_ref()
                                        .expect("工具边界索引已准备"),
                                ],
                                options,
                            )
                        })
                        .map_err(|error| ExactIntersectionBuildError::CoincidentImprint {
                            target_face,
                            tool_face,
                            error,
                        })?;
                }
                ExactFacePairRelation::Disjoint => {}
            }
            face_pairs.push(pair);
        }
    }
    timing
        .measure(IntersectionBuildStage::GraphValidation, || graph.validate())
        .map_err(ExactIntersectionBuildError::Graph)?;
    timing.finish(graph.edges.len());
    Ok(ExactAnalyticIntersectionSet {
        graph,
        contacts,
        coincident_faces,
        face_pairs,
    })
}

#[cfg(feature = "std")]
fn trace_surface_kind(surface: &rcmg_topo::SurfaceGeometry) -> &'static str {
    match surface {
        rcmg_topo::SurfaceGeometry::Plane(_) => "plane",
        rcmg_topo::SurfaceGeometry::Cylinder(_) => "cylinder",
        rcmg_topo::SurfaceGeometry::CurveExtrusion { profile, .. } => match profile {
            rcmg_topo::CurveGeometry::Line { .. } => "extrusion/line",
            rcmg_topo::CurveGeometry::CircularArc { .. } => "extrusion/arc",
            rcmg_topo::CurveGeometry::Nurbs(_) => "extrusion/nurbs",
            _ => "extrusion/other",
        },
        _ => "other",
    }
}
