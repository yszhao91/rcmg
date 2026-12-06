//! 二维参数曲线的容差控制三次 Bezier 偏移逼近。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

use super::ParametricCurve;

/// 偏移曲线的分段三次Bezier及四分样点最大实测误差（m），不是连续误差证明。
#[derive(Debug, Clone)]
pub struct CurveOffsetApproximation {
    pub segments: Vec<ParametricCurve>,
    pub maximum_error: f32,
}

struct OffsetApproximationContext<'a> {
    curve: &'a ParametricCurve,
    distance: f32,
    tolerance: f32,
}

impl ParametricCurve {
    /// 在 XY 草图平面内按左法向生成容差控制的光滑偏移曲线。
    pub fn offset_2d(&self, distance: f32, tolerance: f32) -> Option<CurveOffsetApproximation> {
        if !self.is_valid()
            || !distance.is_finite()
            || distance.abs() <= 1.0e-8
            || !tolerance.is_finite()
            || tolerance <= 0.0
        {
            return None;
        }
        let (start, end) = self.domain();
        if end - start <= 1.0e-8 {
            return None;
        }
        let seed_count = match self {
            Self::Line { .. } => 1,
            Self::Bezier { control_points } | Self::BSpline { control_points, .. } => {
                control_points.len().clamp(2, 32)
            }
            Self::Circle { .. } | Self::Ellipse { .. } => 8,
            _ => 4,
        };
        let context = OffsetApproximationContext {
            curve: self,
            distance,
            tolerance,
        };
        let mut segments = Vec::new();
        let mut maximum_error: f32 = 0.0;
        for index in 0..seed_count {
            let first = start + (end - start) * index as f32 / seed_count as f32;
            let second = start + (end - start) * (index + 1) as f32 / seed_count as f32;
            approximate_interval(
                &context,
                first,
                second,
                0,
                &mut segments,
                &mut maximum_error,
            )?;
        }
        Some(CurveOffsetApproximation {
            segments,
            maximum_error,
        })
    }
}

fn approximate_interval(
    context: &OffsetApproximationContext<'_>,
    start: f32,
    end: f32,
    depth: u8,
    output: &mut Vec<ParametricCurve>,
    maximum_error: &mut f32,
) -> Option<()> {
    let (start_point, start_derivative) = offset_jet(context.curve, start, context.distance)?;
    let (end_point, end_derivative) = offset_jet(context.curve, end, context.distance)?;
    let interval = end - start;
    let controls = vec![
        start_point,
        start_point + start_derivative * (interval / 3.0),
        end_point - end_derivative * (interval / 3.0),
        end_point,
    ];
    let mut error: f32 = 0.0;
    for ratio in [0.25, 0.5, 0.75] {
        let parameter = start + interval * ratio;
        let actual = offset_jet(context.curve, parameter, context.distance)?.0;
        let estimated = cubic_point(&controls, ratio);
        let residual = (actual - estimated).length();
        if !residual.is_finite() {
            return None;
        }
        error = error.max(residual);
    }
    if !error.is_finite() {
        return None;
    }
    if error > context.tolerance {
        // 预算耗尽或参数已不能再二分时必须失败，不能以超差结果冒充成功。
        if depth >= 16 {
            return None;
        }
        let middle = (start + end) * 0.5;
        if middle <= start || middle >= end {
            return None;
        }
        approximate_interval(context, start, middle, depth + 1, output, maximum_error)?;
        approximate_interval(context, middle, end, depth + 1, output, maximum_error)?;
    } else {
        *maximum_error = maximum_error.max(error);
        output.push(ParametricCurve::Bezier {
            control_points: controls,
        });
    }
    Some(())
}

fn offset_jet(
    curve: &ParametricCurve,
    parameter: f32,
    distance: f32,
) -> Option<(XYZ<f32>, XYZ<f32>)> {
    let jet = curve.jet(parameter);
    let speed = jet.first.length();
    if speed <= 1.0e-9 {
        return None;
    }
    let tangent = jet.first / speed;
    let normal = XYZ::new(-tangent.y, tangent.x, 0.0);
    let tangent_derivative = (jet.second - tangent * tangent.dot(jet.second)) / speed;
    let normal_derivative = XYZ::new(-tangent_derivative.y, tangent_derivative.x, 0.0);
    Some((
        jet.point + normal * distance,
        jet.first + normal_derivative * distance,
    ))
}

fn cubic_point(points: &[XYZ<f32>], parameter: f32) -> XYZ<f32> {
    crate::interpolation::bezier_cubic(points[0], points[1], points[2], points[3], parameter)
}

#[cfg(test)]
#[path = "offset_tests.rs"]
mod tests;
