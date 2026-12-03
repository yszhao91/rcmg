//! 任意可微 B-Rep 面的裁剪域约束逆参数求解。

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, FaceId, PCurveDomainOptions, ParameterFaceLocation,
};

use crate::exact_surface_differential::{
    ExactSurfaceDifferentialOptions, evaluate_surface_differential,
};

/// 数值逆参数求解参数。
#[derive(Debug, Clone, Copy)]
pub struct ExactSurfaceInverseOptions {
    /// 三维空间收敛容差。
    pub spatial_tolerance: f32,
    /// 参数空间收敛容差。
    pub parameter_tolerance: f32,
    /// 求解允许的最大迭代次数。
    pub maximum_iterations: u32,
    /// 参数域初始种子网格边长。
    pub seed_grid_size: u8,
}

impl Default for ExactSurfaceInverseOptions {
    fn default() -> Self {
        Self {
            spatial_tolerance: 1.0e-5,
            parameter_tolerance: 1.0e-7,
            maximum_iterations: 32,
            seed_grid_size: 5,
        }
    }
}

/// 逆参数求解结果。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSurfaceInverseResult {
    /// 求得的曲面参数坐标。
    pub uv: [f32; 2],
    /// 曲面上对应的三维点。
    pub point: XYZ<f32>,
    /// 求得的空间距离。
    pub distance: f32,
    /// 实际执行的迭代次数。
    pub iterations: u32,
}

/// 逆参数求解失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceInverseError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 引用的面不存在。
    MissingFace,
    /// 曲面参数域无效。
    InvalidParameterDomain,
    /// 参数反求的线性系统奇异。
    SingularSystem,
    /// 没有参数反求候选收敛。
    NoConvergedCandidate,
}

impl core::fmt::Display for ExactSurfaceInverseError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "曲面逆参数输入无效",
            Self::MissingFace => "曲面逆参数目标面不存在",
            Self::InvalidParameterDomain => "曲面逆参数目标裁剪域无效",
            Self::SingularSystem => "曲面逆参数法方程奇异",
            Self::NoConvergedCandidate => "全部逆参数种子均未收敛到目标裁剪域",
        })
    }
}

/// 在裁剪面域内寻找距离给定三维点最近的参数点。
pub fn project_point_to_face(
    topology: &BRepTopology,
    face_id: FaceId,
    target: XYZ<f32>,
    preferred_seed: Option<[f32; 2]>,
    options: ExactSurfaceInverseOptions,
) -> Result<ExactSurfaceInverseResult, ExactSurfaceInverseError> {
    if topology.validate().is_err() || !finite(target) || !valid_options(options) {
        return Err(ExactSurfaceInverseError::InvalidInput);
    }
    let face = topology
        .get_face(face_id)
        .ok_or(ExactSurfaceInverseError::MissingFace)?;
    let domain = crate::exact_face_preparation::prepare_tessellated_face_domain(
        topology,
        face_id,
        PCurveDomainOptions {
            tolerance: options.parameter_tolerance.max(1.0e-7),
            max_depth: 16,
        },
    )
        .map_err(|_| ExactSurfaceInverseError::InvalidParameterDomain)?;
    let mut seeds = Vec::new();
    if let Some(seed) = preferred_seed.filter(|value| finite_uv(*value)) {
        seeds.push(seed);
    }
    if let Some(seed) = domain.interior_point() {
        push_unique(&mut seeds, seed);
    }
    let boundary = domain.boundary_samples().collect::<Vec<_>>();
    let stride = (boundary.len() / 16).max(1);
    for seed in boundary.into_iter().step_by(stride) {
        push_unique(&mut seeds, seed);
    }
    append_grid_seeds(&domain, options.seed_grid_size, &mut seeds);

    let mut best = None::<ExactSurfaceInverseResult>;
    let mut singular = true;
    for seed in seeds {
        match solve(&face.surface, target, seed, options) {
            Ok(candidate) => {
                singular = false;
                if domain.classify(candidate.uv) != ParameterFaceLocation::Outside
                    && best.is_none_or(|current| candidate.distance < current.distance)
                {
                    best = Some(candidate);
                }
            }
            Err(ExactSurfaceInverseError::SingularSystem) => {}
            Err(_) => {
                singular = false;
            }
        }
    }
    best.ok_or(if singular {
        ExactSurfaceInverseError::SingularSystem
    } else {
        ExactSurfaceInverseError::NoConvergedCandidate
    })
}

fn solve(
    surface: &rcmg_topo::SurfaceGeometry,
    target: XYZ<f32>,
    seed: [f32; 2],
    options: ExactSurfaceInverseOptions,
) -> Result<ExactSurfaceInverseResult, ExactSurfaceInverseError> {
    let mut uv = seed;
    let differential = ExactSurfaceDifferentialOptions::default();
    for iteration in 0..options.maximum_iterations {
        let frame = evaluate_surface_differential(surface, uv, differential)
            .map_err(|_| ExactSurfaceInverseError::SingularSystem)?;
        let residual = frame.point - target;
        let current = residual.length();
        let a = frame.derivative_u.dot(frame.derivative_u);
        let b = frame.derivative_u.dot(frame.derivative_v);
        let c = frame.derivative_v.dot(frame.derivative_v);
        let determinant = a * c - b * b;
        let scale = (a * c).sqrt().max(1.0);
        if !determinant.is_finite() || determinant.abs() <= 1.0e-12 * scale {
            return Err(ExactSurfaceInverseError::SingularSystem);
        }
        let gradient = [
            frame.derivative_u.dot(residual),
            frame.derivative_v.dot(residual),
        ];
        let step = [
            (-c * gradient[0] + b * gradient[1]) / determinant,
            (b * gradient[0] - a * gradient[1]) / determinant,
        ];
        if current <= options.spatial_tolerance
            || (step[0] * step[0] + step[1] * step[1]).sqrt() <= options.parameter_tolerance
        {
            return Ok(ExactSurfaceInverseResult {
                uv,
                point: frame.point,
                distance: current,
                iterations: iteration,
            });
        }
        let mut accepted = None;
        let mut damping = 1.0;
        for _ in 0..12 {
            let candidate_uv = [uv[0] + step[0] * damping, uv[1] + step[1] * damping];
            if let Ok(candidate) =
                evaluate_surface_differential(surface, candidate_uv, differential)
            {
                let distance = (candidate.point - target).length();
                if distance.is_finite() && distance < current {
                    accepted = Some((candidate_uv, candidate.point, distance));
                    break;
                }
            }
            damping *= 0.5;
        }
        let Some((next_uv, next_point, distance)) = accepted else {
            let gradient_size = (gradient[0] * gradient[0] + gradient[1] * gradient[1]).sqrt();
            if gradient_size <= options.spatial_tolerance * scale.sqrt() {
                return Ok(ExactSurfaceInverseResult {
                    uv,
                    point: frame.point,
                    distance: current,
                    iterations: iteration,
                });
            }
            return Err(ExactSurfaceInverseError::NoConvergedCandidate);
        };
        uv = next_uv;
        if distance <= options.spatial_tolerance {
            return Ok(ExactSurfaceInverseResult {
                uv,
                point: next_point,
                distance,
                iterations: iteration + 1,
            });
        }
    }
    Err(ExactSurfaceInverseError::NoConvergedCandidate)
}

fn append_grid_seeds(
    domain: &rcmg_topo::TessellatedParameterFace,
    size: u8,
    seeds: &mut Vec<[f32; 2]>,
) {
    let points = domain.boundary_samples().collect::<Vec<_>>();
    if points.is_empty() {
        return;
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
    let denominator = size.saturating_sub(1).max(1) as f32;
    for u in 0..size {
        for v in 0..size {
            let seed = [
                bounds[0] + (bounds[1] - bounds[0]) * u as f32 / denominator,
                bounds[2] + (bounds[3] - bounds[2]) * v as f32 / denominator,
            ];
            if domain.classify(seed) != ParameterFaceLocation::Outside {
                push_unique(seeds, seed);
            }
        }
    }
}

fn push_unique(seeds: &mut Vec<[f32; 2]>, seed: [f32; 2]) {
    if seeds
        .iter()
        .all(|value| (value[0] - seed[0]).abs() > 1.0e-7 || (value[1] - seed[1]).abs() > 1.0e-7)
    {
        seeds.push(seed);
    }
}

fn valid_options(options: ExactSurfaceInverseOptions) -> bool {
    options.spatial_tolerance.is_finite()
        && options.spatial_tolerance > 0.0
        && options.parameter_tolerance.is_finite()
        && options.parameter_tolerance > 0.0
        && options.maximum_iterations > 0
        && options.seed_grid_size >= 2
}
fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
fn finite_uv(value: [f32; 2]) -> bool {
    value[0].is_finite() && value[1].is_finite()
}

#[cfg(test)]
mod tests;
