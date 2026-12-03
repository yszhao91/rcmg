//! 两张解析修剪曲面的预测-校正交线追踪。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{ParameterFaceLocation, TessellatedParameterFace};

use crate::{
    ExactAnalyticSurface, ExactIntersectionSpline3, ExactIntersectionSplineError,
    ExactSurfaceImplicitError, sample_analytic_surface_implicit,
};

/// 曲面交线追踪选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSurfaceIntersectionTraceOptions {
    /// 曲面校正与曲线逼近最大几何误差。
    pub geometric_tolerance: f32,
    /// 初始和允许的最大弧长步长。
    pub maximum_step: f32,
    /// 步长回退下限。
    pub minimum_step: f32,
    /// 闭环首尾合并距离。
    pub closure_tolerance: f32,
    /// 梯度和切向叉积奇点阈值。
    pub singular_tolerance: f32,
    /// 每步 Newton 校正迭代上限。
    pub correction_iterations: u8,
    /// 单方向最大追踪步数。
    pub maximum_steps: usize,
}

impl Default for ExactSurfaceIntersectionTraceOptions {
    fn default() -> Self {
        Self {
            geometric_tolerance: 1.0e-6,
            maximum_step: 0.05,
            minimum_step: 1.0e-6,
            closure_tolerance: 1.0e-5,
            singular_tolerance: 1.0e-8,
            correction_iterations: 16,
            maximum_steps: 16_384,
        }
    }
}

/// 曲面交线追踪错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceIntersectionTraceError {
    /// 选项或种子点无效。
    InvalidInput,
    /// 曲面隐式值、梯度或切向发生奇异。
    Singular(ExactSurfaceImplicitError),
    /// Newton 校正没有在迭代预算内收敛。
    CorrectionNotConverged,
    /// 自适应步长已降至下限仍无法满足误差。
    StepSizeExhausted,
    /// 未到达修剪边界或闭环便耗尽追踪步数。
    TraversalLimit,
    /// 结果样条构造失败。
    Spline(ExactIntersectionSplineError),
}

impl fmt::Display for ExactSurfaceIntersectionTraceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("曲面交线追踪输入无效"),
            Self::Singular(error) => write!(formatter, "曲面交线追踪遇到奇异点: {error}"),
            Self::CorrectionNotConverged => formatter.write_str("曲面交线 Newton 校正未收敛"),
            Self::StepSizeExhausted => formatter.write_str("曲面交线追踪步长已耗尽"),
            Self::TraversalLimit => formatter.write_str("曲面交线追踪超过最大步数"),
            Self::Spline(error) => write!(formatter, "曲面交线样条构造失败: {error}"),
        }
    }
}

/// 从一个位于双面域内部的种子点追踪完整开放链或闭环。
pub fn trace_analytic_face_intersection(
    first: ExactAnalyticSurface,
    first_domain: &TessellatedParameterFace,
    second: ExactAnalyticSurface,
    second_domain: &TessellatedParameterFace,
    seed: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<ExactIntersectionSpline3, ExactSurfaceIntersectionTraceError> {
    validate(seed, options)?;
    let mut options = options;
    // f32 在远离原点时无法兑现固定的绝对误差。追踪误差预算必须至少覆盖当前
    // 坐标量级的舍入下限，否则继续缩短弧长也不会降低投影残差，只会耗尽步长。
    let coordinate_scale = seed.x.abs().max(seed.y.abs()).max(seed.z.abs()).max(1.0);
    let numerical_floor = f32::EPSILON * coordinate_scale * 32.0;
    options.geometric_tolerance = options.geometric_tolerance.max(numerical_floor);
    options.closure_tolerance = options
        .closure_tolerance
        .max(options.geometric_tolerance * 4.0);
    let seed = correct(first, second, seed, XYZ::new(1.0, 0.0, 0.0), options, false)?;
    if !inside(first, first_domain, seed, options)?
        || !inside(second, second_domain, seed, options)?
    {
        return Err(ExactSurfaceIntersectionTraceError::InvalidInput);
    }
    let initial = tangent(first, second, seed, options)?;
    let forward = march(
        first,
        first_domain,
        second,
        second_domain,
        seed,
        initial,
        options,
    )?;
    let (points, closed) = if forward.closed {
        (forward.points, true)
    } else {
        let backward = march(
            first,
            first_domain,
            second,
            second_domain,
            seed,
            -initial,
            options,
        )?;
        let mut points = backward.points.into_iter().rev().collect::<Vec<_>>();
        points.pop();
        points.extend(forward.points);
        (points, false)
    };
    spline(first, second, points, closed, options)
}

/// 把一个近似种子点校正到两张解析曲面的横截交线上。
pub fn refine_analytic_surface_intersection_seed(
    first: ExactAnalyticSurface,
    second: ExactAnalyticSurface,
    seed: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<XYZ<f32>, ExactSurfaceIntersectionTraceError> {
    validate(seed, options)?;
    correct(first, second, seed, XYZ::new(1.0, 0.0, 0.0), options, false)
}

struct MarchResult {
    points: Vec<XYZ<f32>>,
    closed: bool,
}

fn march(
    first: ExactAnalyticSurface,
    first_domain: &TessellatedParameterFace,
    second: ExactAnalyticSurface,
    second_domain: &TessellatedParameterFace,
    seed: XYZ<f32>,
    initial: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<MarchResult, ExactSurfaceIntersectionTraceError> {
    let mut points = alloc::vec![seed];
    let mut direction = initial;
    let mut step = options.maximum_step;
    for _ in 0..options.maximum_steps {
        let current = *points
            .last()
            .ok_or(ExactSurfaceIntersectionTraceError::InvalidInput)?;
        let mut accepted = None;
        while step >= options.minimum_step {
            let predictor = current + direction * step;
            let candidate = match correct(first, second, predictor, direction, options, true) {
                Ok(candidate) => candidate,
                Err(ExactSurfaceIntersectionTraceError::CorrectionNotConverged) => {
                    step *= 0.5;
                    continue;
                }
                Err(error) => return Err(error),
            };
            let next_tangent = aligned(tangent(first, second, candidate, options)?, direction);
            if segment_error(
                first,
                second,
                current,
                candidate,
                direction,
                next_tangent,
                options,
            )? <= options.geometric_tolerance
            {
                accepted = Some((candidate, next_tangent));
                break;
            }
            step *= 0.5;
        }
        let (candidate, next_tangent) =
            accepted.ok_or(ExactSurfaceIntersectionTraceError::StepSizeExhausted)?;
        points.push(candidate);
        if points.len() > 4 && (candidate - seed).length() <= options.closure_tolerance {
            *points
                .last_mut()
                .ok_or(ExactSurfaceIntersectionTraceError::InvalidInput)? = seed;
            return Ok(MarchResult {
                points,
                closed: true,
            });
        }
        if !inside(first, first_domain, candidate, options)?
            || !inside(second, second_domain, candidate, options)?
        {
            return Ok(MarchResult {
                points,
                closed: false,
            });
        }
        direction = next_tangent;
        step = (step * 1.5).min(options.maximum_step);
    }
    Err(ExactSurfaceIntersectionTraceError::TraversalLimit)
}

fn correct(
    first: ExactAnalyticSurface,
    second: ExactAnalyticSurface,
    predictor: XYZ<f32>,
    plane_normal: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
    constrain_plane: bool,
) -> Result<XYZ<f32>, ExactSurfaceIntersectionTraceError> {
    let mut point = predictor;
    for _ in 0..options.correction_iterations {
        let a = implicit(first, point, options)?;
        let b = implicit(second, point, options)?;
        let plane = if constrain_plane {
            (point - predictor).dot(plane_normal)
        } else {
            0.0
        };
        if a.value.abs() / a.gradient.length() <= options.geometric_tolerance
            && b.value.abs() / b.gradient.length() <= options.geometric_tolerance
            && plane.abs() <= options.geometric_tolerance
        {
            return Ok(point);
        }
        let normal = if constrain_plane {
            plane_normal
        } else {
            let crossing = a.gradient.cross(b.gradient);
            if crossing.length() <= options.singular_tolerance {
                return Err(ExactSurfaceIntersectionTraceError::Singular(
                    ExactSurfaceImplicitError::SingularGradient,
                ));
            }
            crossing.normalize()
        };
        let determinant = a.gradient.dot(b.gradient.cross(normal));
        if determinant.abs() <= options.singular_tolerance {
            return Err(ExactSurfaceIntersectionTraceError::Singular(
                ExactSurfaceImplicitError::SingularGradient,
            ));
        }
        point += (b.gradient.cross(normal) * -a.value
            + normal.cross(a.gradient) * -b.value
            + a.gradient.cross(b.gradient) * -plane)
            / determinant;
    }
    Err(ExactSurfaceIntersectionTraceError::CorrectionNotConverged)
}

fn tangent(
    first: ExactAnalyticSurface,
    second: ExactAnalyticSurface,
    point: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<XYZ<f32>, ExactSurfaceIntersectionTraceError> {
    let value = implicit(first, point, options)?
        .gradient
        .cross(implicit(second, point, options)?.gradient);
    if value.length() <= options.singular_tolerance {
        Err(ExactSurfaceIntersectionTraceError::Singular(
            ExactSurfaceImplicitError::SingularGradient,
        ))
    } else {
        Ok(value.normalize())
    }
}

fn implicit(
    surface: ExactAnalyticSurface,
    point: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<crate::ExactSurfaceImplicitSample, ExactSurfaceIntersectionTraceError> {
    sample_analytic_surface_implicit(surface, point, options.singular_tolerance)
        .map_err(ExactSurfaceIntersectionTraceError::Singular)
}

fn inside(
    surface: ExactAnalyticSurface,
    domain: &TessellatedParameterFace,
    point: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<bool, ExactSurfaceIntersectionTraceError> {
    let uv = surface
        .project(point, options.singular_tolerance)
        .map_err(|_| ExactSurfaceIntersectionTraceError::InvalidInput)?;
    Ok(domain.classify_periodic(uv, surface.u_period()) != ParameterFaceLocation::Outside)
}

fn segment_error(
    first: ExactAnalyticSurface,
    second: ExactAnalyticSurface,
    start: XYZ<f32>,
    end: XYZ<f32>,
    start_tangent: XYZ<f32>,
    end_tangent: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<f32, ExactSurfaceIntersectionTraceError> {
    let length = (end - start).length() / 3.0;
    let controls = [
        start,
        start + start_tangent * length,
        end - end_tangent * length,
        end,
    ];
    let mut maximum: f32 = 0.0;
    for parameter in [0.25_f32, 0.5, 0.75] {
        let point = bezier(controls, parameter);
        for surface in [first, second] {
            let uv = surface
                .project(point, options.singular_tolerance)
                .map_err(|_| ExactSurfaceIntersectionTraceError::InvalidInput)?;
            maximum = maximum.max((surface.evaluate(uv) - point).length());
        }
    }
    Ok(maximum)
}

fn spline(
    first: ExactAnalyticSurface,
    second: ExactAnalyticSurface,
    points: Vec<XYZ<f32>>,
    closed: bool,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<ExactIntersectionSpline3, ExactSurfaceIntersectionTraceError> {
    if points.len() < 2 {
        return Err(ExactSurfaceIntersectionTraceError::InvalidInput);
    }
    let mut tangents = Vec::with_capacity(points.len());
    for index in 0..points.len() {
        let chord = if index + 1 < points.len() {
            points[index + 1] - points[index]
        } else {
            points[index] - points[index - 1]
        };
        tangents.push(aligned(
            tangent(first, second, points[index], options)?,
            chord,
        ));
    }
    let segments = points
        .windows(2)
        .enumerate()
        .map(|(index, pair)| {
            let length = (pair[1] - pair[0]).length() / 3.0;
            [
                pair[0],
                pair[0] + tangents[index] * length,
                pair[1] - tangents[index + 1] * length,
                pair[1],
            ]
        })
        .collect();
    ExactIntersectionSpline3::new(segments, closed, options.geometric_tolerance)
        .map_err(ExactSurfaceIntersectionTraceError::Spline)
}

fn bezier(points: [XYZ<f32>; 4], parameter: f32) -> XYZ<f32> {
    let inverse = 1.0 - parameter;
    points[0] * inverse.powi(3)
        + points[1] * (3.0 * inverse * inverse * parameter)
        + points[2] * (3.0 * inverse * parameter * parameter)
        + points[3] * parameter.powi(3)
}

fn aligned(value: XYZ<f32>, reference: XYZ<f32>) -> XYZ<f32> {
    if value.dot(reference) < 0.0 {
        -value
    } else {
        value
    }
}

fn validate(
    seed: XYZ<f32>,
    options: ExactSurfaceIntersectionTraceOptions,
) -> Result<(), ExactSurfaceIntersectionTraceError> {
    if !seed.x.is_finite()
        || !seed.y.is_finite()
        || !seed.z.is_finite()
        || !options.geometric_tolerance.is_finite()
        || options.geometric_tolerance <= 0.0
        || !options.maximum_step.is_finite()
        || options.maximum_step <= 0.0
        || !options.minimum_step.is_finite()
        || options.minimum_step <= 0.0
        || options.minimum_step > options.maximum_step
        || !options.closure_tolerance.is_finite()
        || options.closure_tolerance < options.geometric_tolerance
        || !options.singular_tolerance.is_finite()
        || options.singular_tolerance <= 0.0
        || options.correction_iterations == 0
        || options.maximum_steps == 0
    {
        Err(ExactSurfaceIntersectionTraceError::InvalidInput)
    } else {
        Ok(())
    }
}
