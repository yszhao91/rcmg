//! 轴对齐矩形参数面的四侧精确延伸。

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec::Vec,
};
use rcmg_topo::{
    BRepPCurve, BRepTopology, EdgeId, EdgeOrientation, FaceId, OrientedEdge,
    PCurveDomainOptions, VertexId,
};

use crate::{
    exact_surface_differential::{ExactSurfaceDifferentialOptions, evaluate_surface_differential},
    exact_surface_outer_untrim::{
        ExactSurfaceOuterUntrimElement, ExactSurfaceOuterUntrimOptions, restore_outer_bounds,
    },
};

/// 四条参数边沿曲面上的模型空间延伸距离。
#[derive(Debug, Clone, Copy)]
pub struct ExactSurfaceExtendOptions {
    /// 沿 U 参数下界方向扩展的空间距离。
    pub u_min_distance: f32,
    /// 沿 U 参数上界方向扩展的空间距离。
    pub u_max_distance: f32,
    /// 沿 V 参数下界方向扩展的空间距离。
    pub v_min_distance: f32,
    /// 沿 V 参数上界方向扩展的空间距离。
    pub v_max_distance: f32,
    /// 几何计算容差。
    pub tolerance: f32,
    /// 自适应细分的最大深度。
    pub max_depth: u8,
}

/// 曲面延伸结果元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceExtendElement {
    /// 边子形状或结果元素。
    Edge(EdgeId),
    /// 面子形状或结果元素。
    Face(FaceId),
    /// 壳子形状、抽壳特征或结果元素。
    Shell(rcmg_topo::ShellId),
}

/// 曲面延伸稳定来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSurfaceExtendProvenance {
    /// 来源输入的稳定名称。
    pub source_name: String,
    /// 元素在操作结果中的语义角色。
    pub role: String,
    /// 来源记录所指向的结果元素。
    pub element: ExactSurfaceExtendElement,
}

/// 曲面延伸结果。
#[derive(Debug, Clone)]
pub struct ExactSurfaceExtendResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 结果拓扑的稳定来源记录。
    pub provenance: Vec<ExactSurfaceExtendProvenance>,
    /// 操作前的曲面参数边界。
    pub original_bounds: [f32; 4],
    /// 扩展后的曲面参数边界。
    pub extended_bounds: [f32; 4],
}

/// 曲面延伸失败类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceExtendError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 引用的面不存在。
    MissingFace,
    /// 曲面参数域无效。
    InvalidParameterDomain,
    /// 外裁剪边界不是可扩展的矩形域。
    NonRectangularOuterTrim,
    /// 曲面局部度量退化。
    DegenerateSurfaceMetric,
    /// 外边界重建失败。
    OuterBoundaryRebuild,
    /// 引用的环不存在。
    MissingLoop,
    /// 引用的边不存在。
    MissingEdge,
    /// 有向边缺少参数曲线。
    MissingPCurve,
    /// 引用的顶点不存在。
    MissingVertex,
    /// 生成的结果拓扑未通过校验。
    InvalidResult,
}

impl core::fmt::Display for ExactSurfaceExtendError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "曲面延伸输入无效",
            Self::MissingFace => "曲面延伸目标面不存在",
            Self::InvalidParameterDomain => "目标面的 p-curve 参数域无效",
            Self::NonRectangularOuterTrim => "目标面外环不是轴对齐矩形参数域",
            Self::DegenerateSurfaceMetric => "目标面参数方向度量退化",
            Self::OuterBoundaryRebuild => "延伸外边界重建失败",
            Self::MissingLoop => "延伸目标内部环不存在",
            Self::MissingEdge => "延伸目标内部边不存在",
            Self::MissingPCurve => "延伸目标内部环缺少 p-curve",
            Self::MissingVertex => "延伸目标内部顶点不存在",
            Self::InvalidResult => "曲面延伸结果拓扑无效",
        })
    }
}

/// 延伸单个裁剪面的指定参数侧，并保留全部内部裁剪环。
pub fn extend_rectangular_face(
    source_name: &str,
    source: &BRepTopology,
    face_id: FaceId,
    options: ExactSurfaceExtendOptions,
) -> Result<ExactSurfaceExtendResult, ExactSurfaceExtendError> {
    if source.validate().is_err() || source_name.trim().is_empty() || !valid_options(options) {
        return Err(ExactSurfaceExtendError::InvalidInput);
    }
    let face = source
        .get_face(face_id)
        .cloned()
        .ok_or(ExactSurfaceExtendError::MissingFace)?;
    let bounds = rectangular_bounds(source, face_id, options.tolerance)?;
    let middle_u = (bounds[0] + bounds[1]) * 0.5;
    let middle_v = (bounds[2] + bounds[3]) * 0.5;
    let metric = |uv, u_direction| -> Result<f32, ExactSurfaceExtendError> {
        let frame = evaluate_surface_differential(
            &face.surface,
            uv,
            ExactSurfaceDifferentialOptions::default(),
        )
        .map_err(|_| ExactSurfaceExtendError::DegenerateSurfaceMetric)?;
        let value = if u_direction {
            frame.derivative_u.length()
        } else {
            frame.derivative_v.length()
        };
        (value.is_finite() && value > 1.0e-10)
            .then_some(value)
            .ok_or(ExactSurfaceExtendError::DegenerateSurfaceMetric)
    };
    let delta = |distance: f32, uv: [f32; 2], u_direction: bool| {
        if distance == 0.0 {
            Ok(0.0)
        } else {
            metric(uv, u_direction).map(|value| distance / value)
        }
    };
    let extended = [
        bounds[0] - delta(options.u_min_distance, [bounds[0], middle_v], true)?,
        bounds[1] + delta(options.u_max_distance, [bounds[1], middle_v], true)?,
        bounds[2] - delta(options.v_min_distance, [middle_u, bounds[2]], false)?,
        bounds[3] + delta(options.v_max_distance, [middle_u, bounds[3]], false)?,
    ];
    let rebuilt = restore_outer_bounds(
        source_name,
        source,
        &[face_id],
        ExactSurfaceOuterUntrimOptions {
            parameter_bounds: Some(extended),
            tolerance: options.tolerance,
            max_depth: options.max_depth,
        },
    )
    .map_err(|_| ExactSurfaceExtendError::OuterBoundaryRebuild)?;
    let mut topology = rebuilt.topology;
    let result_face = FaceId(0);
    let mut provenance = rebuilt
        .provenance
        .into_iter()
        .map(|item| ExactSurfaceExtendProvenance {
            source_name: item.source_name,
            role: item.role.replace("restored", "extended"),
            element: match item.element {
                ExactSurfaceOuterUntrimElement::Edge(id) => ExactSurfaceExtendElement::Edge(id),
                ExactSurfaceOuterUntrimElement::Face(id) => ExactSurfaceExtendElement::Face(id),
                ExactSurfaceOuterUntrimElement::Shell(id) => ExactSurfaceExtendElement::Shell(id),
            },
        })
        .collect::<Vec<_>>();
    copy_inner_loops(
        source_name,
        source,
        face_id,
        &face.inner_loops,
        result_face,
        &mut topology,
        &mut provenance,
    )?;
    topology
        .validate()
        .map_err(|_| ExactSurfaceExtendError::InvalidResult)?;
    Ok(ExactSurfaceExtendResult {
        topology,
        provenance,
        original_bounds: bounds,
        extended_bounds: extended,
    })
}

fn rectangular_bounds(
    source: &BRepTopology,
    face_id: FaceId,
    world_tolerance: f32,
) -> Result<[f32; 4], ExactSurfaceExtendError> {
    let domain = crate::exact_face_preparation::prepare_tessellated_face_domain(
        source,
        face_id,
        PCurveDomainOptions {
            tolerance: 1.0e-6,
            max_depth: 16,
        },
    )
        .map_err(|_| ExactSurfaceExtendError::InvalidParameterDomain)?;
    let points = domain.outer_points();
    if points.len() < 4 {
        return Err(ExactSurfaceExtendError::NonRectangularOuterTrim);
    }
    let bounds = [
        points
            .iter()
            .map(|point| point[0])
            .fold(f32::INFINITY, f32::min),
        points
            .iter()
            .map(|point| point[0])
            .fold(f32::NEG_INFINITY, f32::max),
        points
            .iter()
            .map(|point| point[1])
            .fold(f32::INFINITY, f32::min),
        points
            .iter()
            .map(|point| point[1])
            .fold(f32::NEG_INFINITY, f32::max),
    ];
    let extent = (bounds[1] - bounds[0])
        .abs()
        .max((bounds[3] - bounds[2]).abs());
    let tolerance = (extent * 1.0e-5).max(world_tolerance * 1.0e-3).max(1.0e-7);
    let mut sides = [false; 4];
    for point in points {
        let distances = [
            (point[0] - bounds[0]).abs(),
            (point[0] - bounds[1]).abs(),
            (point[1] - bounds[2]).abs(),
            (point[1] - bounds[3]).abs(),
        ];
        let nearest = distances
            .iter()
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(b.1))
            .ok_or(ExactSurfaceExtendError::NonRectangularOuterTrim)?;
        if *nearest.1 > tolerance {
            return Err(ExactSurfaceExtendError::NonRectangularOuterTrim);
        }
        sides[nearest.0] = true;
    }
    if !sides.into_iter().all(|value| value) || bounds[1] <= bounds[0] || bounds[3] <= bounds[2] {
        return Err(ExactSurfaceExtendError::NonRectangularOuterTrim);
    }
    Ok(bounds)
}

fn copy_inner_loops(
    source_name: &str,
    source: &BRepTopology,
    source_face: FaceId,
    source_loops: &[rcmg_topo::LoopId],
    result_face: FaceId,
    target: &mut BRepTopology,
    provenance: &mut Vec<ExactSurfaceExtendProvenance>,
) -> Result<(), ExactSurfaceExtendError> {
    let mut vertices = BTreeMap::<usize, VertexId>::new();
    let mut edges = BTreeMap::<usize, EdgeId>::new();
    for source_loop_id in source_loops {
        let source_loop = source
            .get_loop(*source_loop_id)
            .cloned()
            .ok_or(ExactSurfaceExtendError::MissingLoop)?;
        let loop_id = target.add_loop(false);
        for (edge_index, oriented) in source_loop.edges.iter().enumerate() {
            let pcurve = source
                .pcurve(source_face, *source_loop_id, edge_index)
                .cloned()
                .ok_or(ExactSurfaceExtendError::MissingPCurve)?;
            let edge = if let Some(edge) = edges.get(&oriented.edge_id.0) {
                *edge
            } else {
                let source_edge = source
                    .get_edge(oriented.edge_id)
                    .cloned()
                    .ok_or(ExactSurfaceExtendError::MissingEdge)?;
                let start = copy_vertex(source, target, &mut vertices, source_edge.start_vertex)?;
                let end = copy_vertex(source, target, &mut vertices, source_edge.end_vertex)?;
                let edge =
                    target.add_edge(start, end, source_edge.curve, source_edge.parameter_range);
                target.edges[edge.0].degenerate = source_edge.degenerate;
                edges.insert(oriented.edge_id.0, edge);
                provenance.push(ExactSurfaceExtendProvenance {
                    source_name: format!("{source_name}/inner-edge/{}", oriented.edge_id.0),
                    role: "retained_inner_boundary".to_string(),
                    element: ExactSurfaceExtendElement::Edge(edge),
                });
                edge
            };
            target.loops[loop_id.0].add_edge(match oriented.orientation {
                EdgeOrientation::Forward => OrientedEdge::forward(edge),
                EdgeOrientation::Reversed => OrientedEdge::reversed(edge),
            });
            target.add_pcurve(BRepPCurve {
                face_id: result_face,
                loop_id,
                edge_index,
                edge_id: edge,
                curve: pcurve.curve,
                parameter_range: pcurve.parameter_range,
            });
        }
        target.faces[result_face.0].add_inner_loop(loop_id);
    }
    Ok(())
}

fn copy_vertex(
    source: &BRepTopology,
    target: &mut BRepTopology,
    vertices: &mut BTreeMap<usize, VertexId>,
    source_id: VertexId,
) -> Result<VertexId, ExactSurfaceExtendError> {
    if let Some(vertex) = vertices.get(&source_id.0) {
        return Ok(*vertex);
    }
    let source_vertex = source
        .get_vertex(source_id)
        .ok_or(ExactSurfaceExtendError::MissingVertex)?;
    let vertex = target.add_vertex(source_vertex.point);
    target.vertices[vertex.0].tolerance = source_vertex.tolerance;
    vertices.insert(source_id.0, vertex);
    Ok(vertex)
}

fn valid_options(options: ExactSurfaceExtendOptions) -> bool {
    let distances = [
        options.u_min_distance,
        options.u_max_distance,
        options.v_min_distance,
        options.v_max_distance,
    ];
    distances
        .iter()
        .all(|value| value.is_finite() && *value >= 0.0)
        && distances.iter().any(|value| *value > 0.0)
        && options.tolerance.is_finite()
        && options.tolerance > 0.0
}
