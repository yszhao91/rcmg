//! 原生参数域；数据合法性不包含CAD求解器的尺度门槛。
use super::ParametricCurve;
use rcmg_traits::DifferentiableScalar;

impl<T: DifferentiableScalar> ParametricCurve<T> {
    /// 返回原生参数范围；须先确认is_valid，畸形B-Spline不能直接索引。
    pub fn domain(&self) -> (T, T) {
        match self {
            Self::Line { .. }
            | Self::CircularArc { .. }
            | Self::EllipticArc { .. }
            | Self::RationalQuadratic { .. } => (T::constant(0.0), T::constant(1.0)),
            Self::Circle { .. } | Self::Ellipse { .. } => {
                (T::constant(0.0), T::constant(core::f64::consts::TAU))
            }
            Self::Parabola {
                min_parameter,
                max_parameter,
                ..
            }
            | Self::Hyperbola {
                min_parameter,
                max_parameter,
                ..
            } => (min_parameter.clone(), max_parameter.clone()),
            Self::Bezier { .. } => (T::constant(0.0), T::constant(1.0)),
            Self::BSpline {
                degree,
                control_points,
                knots,
                ..
            } => (knots[*degree].clone(), knots[control_points.len()].clone()),
        }
    }

    /// 同一原生域的夹域/回绕。变量端点及周期的梯度保留；接缝只取当前商分支。
    pub(super) fn normalized_parameter(&self, value: T) -> T {
        parameter_in_domain(
            self.domain(),
            matches!(
                self,
                Self::Circle { .. } | Self::Ellipse { .. } | Self::BSpline { closed: true, .. }
            ),
            value,
        )
    }
}

/// 同一原生参数映射，供原曲线与冻结系数投影共用；调用前域须合法。
pub(crate) fn parameter_in_domain<T: DifferentiableScalar>(
    (start, end): (T, T),
    periodic: bool,
    value: T,
) -> T {
    if periodic {
        // 已在半开原生域内无需回绕；大跨度的value-start会丢低位，甚至在终点前别名到start。
        // 原值直接返回也保AD的恒等映射；domain end仍沿原商分支回绕及微分政策。
        if value.value() >= start.value() && value.value() < end.value() {
            return value;
        }
        let span = end - start.clone();
        if span.value() == 0.0 {
            start
        } else {
            start.clone() + (value - start).rem_euclid(span)
        }
    } else {
        let (lower, upper) = if start.value() <= end.value() {
            (start, end)
        } else {
            (end, start)
        };
        if value.value() < lower.value() {
            lower
        } else if value.value() > upper.value() {
            upper
        } else {
            value
        }
    }
}
