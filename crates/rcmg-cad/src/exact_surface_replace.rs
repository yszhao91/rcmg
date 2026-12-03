//! 保持三维边界与目标拓扑不变的支撑曲面替换。

use alloc::{
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId, ParametricCurve2D, tessellation::evaluate_curve};

use crate::{
    exact_surface_inverse::{ExactSurfaceInverseOptions, project_point_to_face},
    exact_surface_parameter::ExactAnalyticSurface,
};

/// 替换面求值参数。
#[derive(Debug, Clone, Copy)]
pub struct ExactSurfaceReplaceOptions {
    /// 边界离散与匹配容差。
    pub boundary_tolerance: f32,
    /// 参数曲线重建容差。
    pub pcurve_tolerance: f32,
    /// 自适应算法允许的最大递归深度。
    pub maximum_depth: u8,
    /// 参数反求允许的最大迭代次数。
    pub inverse_iterations: u32,
    /// 是否采用替换曲面的参数方向。
    pub adopt_replacement_orientation: bool,
}

/// 替换面稳定来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSurfaceReplaceProvenance {
    /// 来源输入的稳定名称。
    pub source_name: String,
    /// 元素在操作结果中的语义角色。
    pub role: String,
    /// 相关面的标识符。
    pub face: FaceId,
}

/// 替换面结果。
#[derive(Debug, Clone)]
pub struct ExactSurfaceReplaceResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 结果拓扑的稳定来源记录。
    pub provenance: Vec<ExactSurfaceReplaceProvenance>,
    /// 完成替换后的面标识符。
    pub replaced_face: FaceId,
}

/// 替换面失败类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceReplaceError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 目标拓扑中不存在指定面。
    MissingTargetFace,
    /// 替换拓扑中不存在指定面。
    MissingReplacementFace,
    /// 操作缺少所需拓扑。
    MissingTopology,
    /// 边界向目标曲面投影失败。
    ProjectionFailed,
    /// 边界几何无法在容差内匹配。
    BoundaryMismatch,
    /// 参数曲线重建误差超过容差。
    PCurveToleranceNotMet,
    /// 生成的结果拓扑未通过校验。
    InvalidResult,
}

impl core::fmt::Display for ExactSurfaceReplaceError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "替换面输入无效",
            Self::MissingTargetFace => "替换面目标面不存在",
            Self::MissingReplacementFace => "替换支撑面不存在",
            Self::MissingTopology => "目标面的边界拓扑不完整",
            Self::ProjectionFailed => "目标三维边界无法逆参数到替换面",
            Self::BoundaryMismatch => "替换面未在几何容差内通过目标三维边界",
            Self::PCurveToleranceNotMet => "替换面 pcurve 在递归预算内未达到容差",
            Self::InvalidResult => "替换面结果 B-Rep 无效",
        })
    }
}

/// 替换目标面的支撑曲面，同时保留目标拓扑、三维边和相邻面。
pub fn replace_face_support(
    target_name: &str,
    target: &BRepTopology,
    target_face_id: FaceId,
    replacement_name: &str,
    replacement: &BRepTopology,
    replacement_face_id: FaceId,
    options: ExactSurfaceReplaceOptions,
) -> Result<ExactSurfaceReplaceResult, ExactSurfaceReplaceError> {
    if target.validate().is_err()
        || replacement.validate().is_err()
        || target_name.trim().is_empty()
        || replacement_name.trim().is_empty()
        || !options.boundary_tolerance.is_finite()
        || options.boundary_tolerance <= 0.0
        || !options.pcurve_tolerance.is_finite()
        || options.pcurve_tolerance <= 0.0
        || options.pcurve_tolerance > options.boundary_tolerance
        || options.inverse_iterations == 0
        || options.maximum_depth == 0
    {
        return Err(ExactSurfaceReplaceError::InvalidInput);
    }
    let target_face = target
        .get_face(target_face_id)
        .cloned()
        .ok_or(ExactSurfaceReplaceError::MissingTargetFace)?;
    let replacement_face = replacement
        .get_face(replacement_face_id)
        .cloned()
        .ok_or(ExactSurfaceReplaceError::MissingReplacementFace)?;
    let projector = Projector {
        topology: replacement,
        face_id: replacement_face_id,
        analytic: ExactAnalyticSurface::from_geometry(&replacement_face.surface),
        options,
    };
    let mut rebuilt = Vec::new();
    for loop_id in core::iter::once(&target_face.outer_loop).chain(target_face.inner_loops.iter()) {
        let loop_item = target
            .get_loop(*loop_id)
            .ok_or(ExactSurfaceReplaceError::MissingTopology)?;
        for (edge_index, oriented) in loop_item.edges.iter().enumerate() {
            let edge = target
                .get_edge(oriented.edge_id)
                .ok_or(ExactSurfaceReplaceError::MissingTopology)?;
            let sampled = project_edge(edge, &projector)?;
            rebuilt.push((
                target_face_id,
                *loop_id,
                edge_index,
                oriented.edge_id,
                sampled,
            ));
        }
    }
    let mut topology = target.clone();
    topology.faces[target_face_id.0].surface = replacement_face.surface;
    if options.adopt_replacement_orientation {
        topology.faces[target_face_id.0].orientation = replacement_face.orientation;
    }
    for (face, loop_id, edge_index, edge_id, sampled) in rebuilt {
        let pcurve = topology
            .pcurves
            .iter_mut()
            .find(|value| {
                value.face_id == face && value.loop_id == loop_id && value.edge_index == edge_index
            })
            .ok_or(ExactSurfaceReplaceError::MissingTopology)?;
        pcurve.edge_id = edge_id;
        pcurve.curve = ParametricCurve2D::AdaptivePolyline {
            parameters: sampled.iter().map(|item| item.0).collect(),
            points: sampled.iter().map(|item| item.1).collect(),
            max_deviation: options.pcurve_tolerance,
        };
    }
    topology
        .validate()
        .map_err(|_| ExactSurfaceReplaceError::InvalidResult)?;
    Ok(ExactSurfaceReplaceResult {
        topology,
        provenance: vec![ExactSurfaceReplaceProvenance {
            source_name: format!(
                "{target_name}/face/{}<-{replacement_name}/face/{}",
                target_face_id.0, replacement_face_id.0,
            ),
            role: "replaced_face_support".to_string(),
            face: target_face_id,
        }],
        replaced_face: target_face_id,
    })
}

struct Projector<'a> {
    topology: &'a BRepTopology,
    face_id: FaceId,
    analytic: Option<ExactAnalyticSurface>,
    options: ExactSurfaceReplaceOptions,
}

impl Projector<'_> {
    fn project(
        &self,
        point: XYZ<f32>,
        preferred: Option<[f32; 2]>,
    ) -> Result<[f32; 2], ExactSurfaceReplaceError> {
        let (uv, projected) = if let Some(surface) = self.analytic {
            let mut uv = surface
                .project(point, self.options.boundary_tolerance)
                .map_err(|_| ExactSurfaceReplaceError::ProjectionFailed)?;
            if let Some(previous) = preferred {
                uv[0] = unwrap_near(uv[0], previous[0], surface.u_period());
            }
            (uv, surface.evaluate(uv))
        } else {
            let result = project_point_to_face(
                self.topology,
                self.face_id,
                point,
                preferred,
                ExactSurfaceInverseOptions {
                    spatial_tolerance: self.options.boundary_tolerance,
                    parameter_tolerance: self.options.pcurve_tolerance * 0.1,
                    maximum_iterations: self.options.inverse_iterations,
                    seed_grid_size: 5,
                },
            )
            .map_err(|_| ExactSurfaceReplaceError::ProjectionFailed)?;
            (result.uv, result.point)
        };
        if (projected - point).length() > self.options.boundary_tolerance {
            return Err(ExactSurfaceReplaceError::BoundaryMismatch);
        }
        if !uv[0].is_finite() || !uv[1].is_finite() {
            return Err(ExactSurfaceReplaceError::ProjectionFailed);
        }
        Ok(uv)
    }
}

fn project_edge(
    edge: &rcmg_topo::BRepEdge,
    projector: &Projector<'_>,
) -> Result<Vec<(f32, [f32; 2])>, ExactSurfaceReplaceError> {
    let range = edge.parameter_range;
    if !range.0.is_finite() || !range.1.is_finite() || (range.1 - range.0).abs() <= f32::EPSILON {
        return Err(ExactSurfaceReplaceError::InvalidInput);
    }
    let start = projector.project(evaluate_curve(&edge.curve, range.0), None)?;
    let end = projector.project(evaluate_curve(&edge.curve, range.1), Some(start))?;
    let mut output = vec![(range.0, start)];
    project_interval(
        ProjectIntervalContext { edge, projector },
        ProjectInterval {
            start_t: range.0,
            end_t: range.1,
            start_uv: start,
            end_uv: end,
            depth: 0,
        },
        &mut output,
    )?;
    Ok(output)
}

#[derive(Clone, Copy)]
struct ProjectIntervalContext<'a> {
    edge: &'a rcmg_topo::BRepEdge,
    projector: &'a Projector<'a>,
}

#[derive(Debug, Clone, Copy)]
struct ProjectInterval {
    start_t: f32,
    end_t: f32,
    start_uv: [f32; 2],
    end_uv: [f32; 2],
    depth: u8,
}

fn project_interval(
    context: ProjectIntervalContext<'_>,
    interval: ProjectInterval,
    output: &mut Vec<(f32, [f32; 2])>,
) -> Result<(), ExactSurfaceReplaceError> {
    let ProjectIntervalContext { edge, projector } = context;
    let ProjectInterval {
        start_t,
        end_t,
        start_uv,
        end_uv,
        depth,
    } = interval;
    let middle_t = (start_t + end_t) * 0.5;
    let preferred = [
        (start_uv[0] + end_uv[0]) * 0.5,
        (start_uv[1] + end_uv[1]) * 0.5,
    ];
    let middle_uv = projector.project(evaluate_curve(&edge.curve, middle_t), Some(preferred))?;
    let deviation = uv_distance(middle_uv, preferred);
    if deviation > projector.options.pcurve_tolerance {
        if depth >= projector.options.maximum_depth {
            return Err(ExactSurfaceReplaceError::PCurveToleranceNotMet);
        }
        project_interval(
            context,
            ProjectInterval {
                start_t,
                end_t: middle_t,
                start_uv,
                end_uv: middle_uv,
                depth: depth + 1,
            },
            output,
        )?;
        project_interval(
            context,
            ProjectInterval {
                start_t: middle_t,
                end_t,
                start_uv: middle_uv,
                end_uv,
                depth: depth + 1,
            },
            output,
        )?;
    } else {
        output.push((end_t, end_uv));
    }
    Ok(())
}

fn unwrap_near(value: f32, reference: f32, period: f32) -> f32 {
    if period <= 0.0 {
        value
    } else {
        value + ((reference - value) / period).round() * period
    }
}
fn uv_distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    ((first[0] - second[0]).powi(2) + (first[1] - second[1]).powi(2)).sqrt()
}
