//! 精确曲线长度测量，解析曲线使用闭式结果，其余曲线自适应积分。

use core::fmt;

use rcmg_topo::{CurveGeometry, evaluate_curve};

#[derive(Debug, Clone, Copy)]
/// 精确曲线长度计算配置。
pub struct ExactCurveLengthOptions {
    /// 几何计算容差。
    pub tolerance: f32,
    /// 自适应算法允许的最大递归深度。
    pub maximum_depth: u8,
}

impl Default for ExactCurveLengthOptions {
    fn default() -> Self {
        Self {
            tolerance: 1.0e-6,
            maximum_depth: 20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[doc = "精确曲线长度计算错误。"]
pub enum ExactCurveLengthError {
    #[doc = "输入数据或参数无效。"]
    InvalidInput,
    #[doc = "曲线求值产生非有限数。"]
    NonFiniteEvaluation,
    #[doc = "达到最大细分深度仍未满足误差要求。"]
    MaximumDepth,
}

impl fmt::Display for ExactCurveLengthError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "曲线长度输入无效",
            Self::NonFiniteEvaluation => "曲线长度求值产生非有限点",
            Self::MaximumDepth => "曲线长度自适应积分未在深度预算内收敛",
        })
    }
}

/// 测量给定原生参数区间上的曲线长度。
pub fn measure_curve_length(
    curve: &CurveGeometry,
    range: (f32, f32),
    options: ExactCurveLengthOptions,
) -> Result<f32, ExactCurveLengthError> {
    if !range.0.is_finite()
        || !range.1.is_finite()
        || range.0 == range.1
        || !options.tolerance.is_finite()
        || options.tolerance <= 0.0
        || options.maximum_depth == 0
    {
        return Err(ExactCurveLengthError::InvalidInput);
    }
    match curve {
        CurveGeometry::Arc { radius, .. } | CurveGeometry::CircularArc { radius, .. }
            if radius.is_finite() && *radius > 0.0 =>
        {
            Ok(radius * (range.1 - range.0).abs())
        }
        _ => {
            let first = evaluate_curve(curve, range.0);
            let last = evaluate_curve(curve, range.1);
            ensure(first)?;
            ensure(last)?;
            adaptive(
                curve,
                AdaptiveInterval {
                    start: range.0,
                    end: range.1,
                    start_point: first,
                    end_point: last,
                    tolerance: options.tolerance,
                    depth: 0,
                },
                options.maximum_depth,
            )
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct AdaptiveInterval {
    start: f32,
    end: f32,
    start_point: rcmg_core::XYZ<f32>,
    end_point: rcmg_core::XYZ<f32>,
    tolerance: f32,
    depth: u8,
}

fn adaptive(
    curve: &CurveGeometry,
    interval: AdaptiveInterval,
    maximum_depth: u8,
) -> Result<f32, ExactCurveLengthError> {
    let AdaptiveInterval {
        start,
        end,
        start_point,
        end_point,
        tolerance,
        depth,
    } = interval;
    let mid = (start + end) * 0.5;
    let pm = evaluate_curve(curve, mid);
    ensure(pm)?;
    let chord = (end_point - start_point).length();
    let split = (pm - start_point).length() + (end_point - pm).length();
    if split - chord <= tolerance {
        return Ok((split + chord) * 0.5);
    }
    if depth >= maximum_depth {
        return Err(ExactCurveLengthError::MaximumDepth);
    }
    Ok(adaptive(
        curve,
        AdaptiveInterval {
            start,
            end: mid,
            start_point,
            end_point: pm,
            tolerance: tolerance * 0.5,
            depth: depth + 1,
        },
        maximum_depth,
    )? + adaptive(
        curve,
        AdaptiveInterval {
            start: mid,
            end,
            start_point: pm,
            end_point,
            tolerance: tolerance * 0.5,
            depth: depth + 1,
        },
        maximum_depth,
    )?)
}

fn ensure(point: rcmg_core::XYZ<f32>) -> Result<(), ExactCurveLengthError> {
    if point.x.is_finite() && point.y.is_finite() && point.z.is_finite() {
        Ok(())
    } else {
        Err(ExactCurveLengthError::NonFiniteEvaluation)
    }
}
