//! 从 B-Rep 面边 p-curve 生成曲面边界微分轨迹并分析连续性。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;

use rcmg_surface::{
    SurfaceBoundaryDifferential, SurfaceBoundaryTrace, SurfaceContinuityError,
    SurfaceContinuityOptions, SurfaceContinuityReport, analyze_surface_continuity,
};
use rcmg_topo::tessellation::evaluate_curve;
use rcmg_topo::{
    BRepPCurve, BRepTopology, EdgeId, EdgeOrientation, FaceId, FaceOrientation, PCurveError,
};

use crate::exact_surface_differential::{
    ExactSurfaceDifferentialError, ExactSurfaceDifferentialOptions, evaluate_surface_differential,
    evaluate_surface_normal_curvature,
};

/// B-Rep 边界轨迹采样选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSurfaceBoundaryTraceOptions {
    /// 开放边包含两端点，闭合边不重复终点。
    pub sample_count: usize,
    /// p-curve 数值切向步长相对边参数跨度的比例。
    pub tangent_step_fraction: f32,
    /// p-curve 曲面点与三维边点允许的最大偏差。
    pub embedding_tolerance: f32,
    /// 底层曲面微分选项。
    pub differential: ExactSurfaceDifferentialOptions,
}

impl Default for ExactSurfaceBoundaryTraceOptions {
    fn default() -> Self {
        Self {
            sample_count: 33,
            tangent_step_fraction: 1.0e-4,
            embedding_tolerance: 1.0e-5,
            differential: ExactSurfaceDifferentialOptions::default(),
        }
    }
}

/// B-Rep 边界微分适配错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceBoundaryTraceError {
    /// 采样数量或容差无效。
    InvalidOptions,
    /// 面或边 ID 越界。
    InvalidTopologyReference,
    /// 指定边没有在目标面的任何环中出现。
    EdgeNotOnFace,
    /// 同一边在目标面出现多次，调用方必须指定具体边使用。
    AmbiguousEdgeUse,
    /// 面边使用缺少对应 p-curve。
    MissingPCurve,
    /// p-curve 数据或求值失败。
    PCurve(PCurveError),
    /// 曲面位置或微分求值失败。
    Differential(ExactSurfaceDifferentialError),
    /// p-curve 映射与三维边几何不一致。
    InconsistentEmbedding,
    /// 两条微分轨迹连续性分析失败。
    Continuity(SurfaceContinuityError),
}

impl fmt::Display for ExactSurfaceBoundaryTraceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOptions => formatter.write_str("B-Rep 曲面边界采样选项无效"),
            Self::InvalidTopologyReference => formatter.write_str("B-Rep 面或边引用越界"),
            Self::EdgeNotOnFace => formatter.write_str("指定边不属于目标面"),
            Self::AmbiguousEdgeUse => formatter.write_str("指定边在目标面存在多个边使用"),
            Self::MissingPCurve => formatter.write_str("目标面边使用缺少 p-curve"),
            Self::PCurve(error) => write!(formatter, "p-curve 求值失败: {error}"),
            Self::Differential(error) => write!(formatter, "曲面微分求值失败: {error}"),
            Self::InconsistentEmbedding => formatter.write_str("p-curve 与三维边几何不一致"),
            Self::Continuity(error) => write!(formatter, "曲面连续性分析失败: {error}"),
        }
    }
}

impl std::error::Error for ExactSurfaceBoundaryTraceError {}

/// 从指定面上的唯一边使用生成有序边界微分轨迹。
pub fn build_brep_surface_boundary_trace(
    topology: &BRepTopology,
    face_id: FaceId,
    edge_id: EdgeId,
    options: ExactSurfaceBoundaryTraceOptions,
) -> Result<SurfaceBoundaryTrace, ExactSurfaceBoundaryTraceError> {
    validate_options(options)?;
    let face = topology
        .faces
        .get(face_id.0)
        .ok_or(ExactSurfaceBoundaryTraceError::InvalidTopologyReference)?;
    let edge = topology
        .edges
        .get(edge_id.0)
        .ok_or(ExactSurfaceBoundaryTraceError::InvalidTopologyReference)?;
    let mut occurrences = Vec::new();
    for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
        let loop_item = topology
            .loops
            .get(loop_id.0)
            .ok_or(ExactSurfaceBoundaryTraceError::InvalidTopologyReference)?;
        occurrences.extend(
            loop_item
                .edges
                .iter()
                .enumerate()
                .filter_map(|(index, item)| {
                    (item.edge_id == edge_id).then_some((loop_id, index, item.orientation))
                }),
        );
    }
    let [(loop_id, edge_index, orientation)] = occurrences.as_slice() else {
        return Err(if occurrences.is_empty() {
            ExactSurfaceBoundaryTraceError::EdgeNotOnFace
        } else {
            ExactSurfaceBoundaryTraceError::AmbiguousEdgeUse
        });
    };
    let pcurve = topology
        .pcurve(face_id, *loop_id, *edge_index)
        .ok_or(ExactSurfaceBoundaryTraceError::MissingPCurve)?;
    if pcurve.edge_id != edge_id || pcurve.parameter_range != edge.parameter_range {
        return Err(ExactSurfaceBoundaryTraceError::InconsistentEmbedding);
    }
    pcurve
        .curve
        .validate()
        .map_err(ExactSurfaceBoundaryTraceError::PCurve)?;
    let closed = edge.start_vertex == edge.end_vertex && !edge.degenerate;
    if closed && options.sample_count < 3 {
        return Err(ExactSurfaceBoundaryTraceError::InvalidOptions);
    }
    let parameter_range = match orientation {
        EdgeOrientation::Forward => edge.parameter_range,
        EdgeOrientation::Reversed => (edge.parameter_range.1, edge.parameter_range.0),
    };
    let mut samples = Vec::with_capacity(options.sample_count);
    for index in 0..options.sample_count {
        let fraction = if closed {
            index as f32 / options.sample_count as f32
        } else {
            index as f32 / (options.sample_count - 1) as f32
        };
        let parameter = parameter_range.0 + (parameter_range.1 - parameter_range.0) * fraction;
        samples.push(sample(
            topology,
            face_id,
            edge_id,
            pcurve,
            parameter,
            parameter_range,
            options,
        )?);
    }
    Ok(SurfaceBoundaryTrace { samples, closed })
}

/// 直接分析两张 B-Rep 面沿同一共享边达到的 G0/G1/G2 等级。
pub fn analyze_brep_edge_continuity(
    topology: &BRepTopology,
    first_face: FaceId,
    second_face: FaceId,
    edge_id: EdgeId,
    trace_options: ExactSurfaceBoundaryTraceOptions,
    continuity_options: SurfaceContinuityOptions,
) -> Result<SurfaceContinuityReport, ExactSurfaceBoundaryTraceError> {
    let first = build_brep_surface_boundary_trace(topology, first_face, edge_id, trace_options)?;
    let second = build_brep_surface_boundary_trace(topology, second_face, edge_id, trace_options)?;
    analyze_surface_continuity(&first, &second, continuity_options)
        .map_err(ExactSurfaceBoundaryTraceError::Continuity)
}

fn sample(
    topology: &BRepTopology,
    face_id: FaceId,
    edge_id: EdgeId,
    pcurve: &BRepPCurve,
    parameter: f32,
    oriented_range: (f32, f32),
    options: ExactSurfaceBoundaryTraceOptions,
) -> Result<SurfaceBoundaryDifferential, ExactSurfaceBoundaryTraceError> {
    let face = &topology.faces[face_id.0];
    let edge = &topology.edges[edge_id.0];
    let uv = pcurve
        .curve
        .evaluate(parameter)
        .map_err(ExactSurfaceBoundaryTraceError::PCurve)?;
    let frame = evaluate_surface_differential(&face.surface, uv, options.differential)
        .map_err(ExactSurfaceBoundaryTraceError::Differential)?;
    let edge_point = evaluate_curve(&edge.curve, parameter);
    if (frame.point - edge_point).length() > options.embedding_tolerance {
        return Err(ExactSurfaceBoundaryTraceError::InconsistentEmbedding);
    }
    let uv_tangent = pcurve_tangent(pcurve, parameter, oriented_range, options)?;
    let mut boundary_tangent =
        frame.derivative_u * uv_tangent[0] + frame.derivative_v * uv_tangent[1];
    let tangent_length = boundary_tangent.length();
    if !tangent_length.is_finite() || tangent_length <= options.differential.singular_tolerance {
        return Err(ExactSurfaceBoundaryTraceError::Differential(
            ExactSurfaceDifferentialError::DegenerateDirection,
        ));
    }
    boundary_tangent /= tangent_length;
    let mut normal = frame.normal;
    if face.orientation == FaceOrientation::Reversed {
        normal = -normal;
    }
    let cross_boundary = normal.cross(boundary_tangent);
    let curvature =
        evaluate_surface_normal_curvature(&face.surface, uv, cross_boundary, options.differential)
            .map_err(ExactSurfaceBoundaryTraceError::Differential)?;
    Ok(SurfaceBoundaryDifferential {
        point: frame.point,
        boundary_tangent,
        normal,
        cross_boundary_curvature: curvature,
    })
}

fn pcurve_tangent(
    pcurve: &BRepPCurve,
    parameter: f32,
    range: (f32, f32),
    options: ExactSurfaceBoundaryTraceOptions,
) -> Result<[f32; 2], ExactSurfaceBoundaryTraceError> {
    let direction = (range.1 - range.0).signum();
    let step = (range.1 - range.0).abs() * options.tangent_step_fraction;
    let minimum = range.0.min(range.1);
    let maximum = range.0.max(range.1);
    let before_parameter = (parameter - direction * step).clamp(minimum, maximum);
    let after_parameter = (parameter + direction * step).clamp(minimum, maximum);
    if (after_parameter - before_parameter).abs() <= f32::EPSILON {
        return Err(ExactSurfaceBoundaryTraceError::InvalidOptions);
    }
    let before = pcurve
        .curve
        .evaluate(before_parameter)
        .map_err(ExactSurfaceBoundaryTraceError::PCurve)?;
    let after = pcurve
        .curve
        .evaluate(after_parameter)
        .map_err(ExactSurfaceBoundaryTraceError::PCurve)?;
    let denominator = (after_parameter - before_parameter) * direction;
    Ok([
        (after[0] - before[0]) / denominator,
        (after[1] - before[1]) / denominator,
    ])
}

fn validate_options(
    options: ExactSurfaceBoundaryTraceOptions,
) -> Result<(), ExactSurfaceBoundaryTraceError> {
    if options.sample_count < 2
        || !options.tangent_step_fraction.is_finite()
        || options.tangent_step_fraction <= 0.0
        || options.tangent_step_fraction >= 0.5
        || !options.embedding_tolerance.is_finite()
        || options.embedding_tolerance <= 0.0
    {
        Err(ExactSurfaceBoundaryTraceError::InvalidOptions)
    } else {
        Ok(())
    }
}
