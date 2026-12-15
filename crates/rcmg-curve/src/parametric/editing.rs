//! 参数曲线的精确编辑运算。

extern crate alloc;

use core::fmt;

/// 曲线编辑失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurveEditError {
    /// 参数非有限、超域或不满足切分/截取的有序域。
    ParameterOutside,
    /// 该闭合表示需要两个切点，或所选表示不是可用闭合解析曲线。
    ClosedCurveRequiresTwoParameters,
    /// 来源布局非法、参数域不可表示或切分发生退化。
    DegenerateCurve,
    /// 当前未定义周期B样条的解周期编辑。
    UnsupportedClosedSpline,
    /// 当前正权样条分段输出不能表示含负中间权的有理二次。
    UnsupportedSignedWeights,
    /// 有限输入在当前标量范围内无法生成合法编辑结果。
    NumericRange,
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
            Self::NumericRange => "曲线编辑超出当前标量的有限表示范围",
            Self::ParameterOutside => "切分参数必须严格位于曲线参数域内部",
            Self::ClosedCurveRequiresTwoParameters => "闭合曲线需要两个不同切分参数",
            Self::DegenerateCurve => "曲线或切分参数发生退化",
            Self::UnsupportedClosedSpline => "闭合 B-Spline 需要先解除周期闭合后再切分",
            Self::UnsupportedSignedWeights => "含负权曲线的精确编辑需要支持有符号权的输出合同",
        })
    }
}

/// 求解器迭代中允许临时不等半径，精确编辑必须在提交前确认原弧确实存在。
fn validate_arc<T: rcmg_core::FloatScalar>(
    curve: &super::ParametricCurve<T>,
) -> Result<(), CurveEditError> {
    if let super::ParametricCurve::CircularArc { start, .. } = curve {
        curve.project_circular_arc(*start).map_err(|e| match e {
            super::ArcProjectionError::NumericRange => CurveEditError::NumericRange,
            _ => CurveEditError::DegenerateCurve,
        })?;
    }
    Ok(())
}

/// 编辑不改变作者；不能将非有限或非法新控制数据发布为成功。
fn checked<T: rcmg_core::FloatScalar>(
    curve: super::ParametricCurve<T>,
) -> Result<super::ParametricCurve<T>, CurveEditError> {
    validate_arc(&curve).map_err(|_| CurveEditError::NumericRange)?;
    if curve.is_valid() {
        Ok(curve)
    } else {
        Err(CurveEditError::NumericRange)
    }
}
fn checked_pair<T: rcmg_core::FloatScalar>(
    (left, right): (super::ParametricCurve<T>, super::ParametricCurve<T>),
) -> Result<(super::ParametricCurve<T>, super::ParametricCurve<T>), CurveEditError> {
    Ok((checked(left)?, checked(right)?))
}

impl core::error::Error for CurveEditError {}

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
