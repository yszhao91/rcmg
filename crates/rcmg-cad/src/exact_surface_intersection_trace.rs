//! 两张解析修剪曲面的预测-校正交线追踪。

extern crate alloc;

#[path = "exact_surface_intersection_trace/geometry.rs"]
mod geometry;
#[path = "exact_surface_intersection_trace/march.rs"]
mod march;
#[path = "exact_surface_intersection_trace/spline.rs"]
mod spline;
use geometry::{correct, inside, tangent};
use march::march;
use spline::spline;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::TessellatedParameterFace;

use crate::{
    ExactAnalyticSurface, ExactIntersectionSpline3, ExactIntersectionSplineError,
    ExactSurfaceImplicitError,
};

/// 曲面交线追踪选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSurfaceIntersectionTraceOptions {
    /// 曲面校正与曲线采样逼近的几何误差（m）；不是连续曲面偏差证书。
    pub geometric_tolerance: f32,
    /// 初始和允许的最大弧长步长（m）。
    pub maximum_step: f32,
    /// 步长回退下限（m）。
    pub minimum_step: f32,
    /// 闭环首尾合并距离（m）。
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
    /// 允许的步长不能满足误差，或不能产生可表示的坐标推进。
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
