//! 参数曲线的精确编辑运算。

extern crate alloc;

use core::fmt;

/// 曲线编辑失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveEditError {
    ParameterOutside,
    ClosedCurveRequiresTwoParameters,
    DegenerateCurve,
    UnsupportedClosedSpline,
    /// 当前正权样条分段输出不能表示含负中间权的有理二次。
    UnsupportedSignedWeights,
}

/// 闭合曲线由两个参数切分后要保留的有向分支。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosedCurveSegment {
    /// 保留从第一个参数沿正参数方向到第二个参数的曲线段。
    FirstToSecond,
    /// 保留从第二个参数沿正参数方向返回第一个参数的互补曲线段。
    SecondToFirst,
}

impl fmt::Display for CurveEditError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ParameterOutside => "切分参数必须严格位于曲线参数域内部",
            Self::ClosedCurveRequiresTwoParameters => "闭合曲线需要两个不同切分参数",
            Self::DegenerateCurve => "曲线或切分参数发生退化",
            Self::UnsupportedClosedSpline => "闭合 B-Spline 需要先解除周期闭合后再切分",
            Self::UnsupportedSignedWeights => "含负权曲线的精确编辑需要支持有符号权的输出合同",
        })
    }
}

mod closed;
mod segment;
mod spline;
mod split;
#[cfg(test)]
mod tests {
    use super::super::ParametricCurve;
    use super::*;
    use rcmg_core::XYZ;

    fn midpoint_x(curve: &ParametricCurve) -> f32 {
        let (start, end) = curve.domain();
        curve.point_at((start + end) * 0.5).x
    }

    #[test]
    fn closed_circle_segments_are_complementary_and_directional() {
        let circle = ParametricCurve::Circle {
            center: XYZ::new(0.0, 0.0, 0.0),
            rim: XYZ::new(1.0, 0.0, 0.0),
            normal: XYZ::new(0.0, 0.0, 1.0),
        };
        let first = circle
            .closed_segment_between(
                core::f32::consts::FRAC_PI_2,
                core::f32::consts::PI * 1.5,
                ClosedCurveSegment::FirstToSecond,
            )
            .expect("正向半圆必须可提取");
        let complement = circle
            .closed_segment_between(
                core::f32::consts::FRAC_PI_2,
                core::f32::consts::PI * 1.5,
                ClosedCurveSegment::SecondToFirst,
            )
            .expect("互补半圆必须可提取");

        assert!(midpoint_x(&first) < -0.999);
        assert!(midpoint_x(&complement) > 0.999);
    }
}
