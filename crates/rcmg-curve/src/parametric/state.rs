//! 原生参数域；数据合法性不包含CAD求解器的尺度门槛。
use super::ParametricCurve;
use rcmg_core::FloatScalar;

impl<T: FloatScalar> ParametricCurve<T> {
    /// 返回原生参数范围；须先确认is_valid，畸形B-Spline不能直接索引。
    pub fn domain(&self) -> (T, T) {
        match self {
            Self::Line { .. }
            | Self::CircularArc { .. }
            | Self::EllipticArc { .. }
            | Self::RationalQuadratic { .. } => (T::ZERO, T::ONE),
            Self::Circle { .. } | Self::Ellipse { .. } => (T::ZERO, T::TAU),
            Self::Parabola {
                min_parameter,
                max_parameter,
                ..
            }
            | Self::Hyperbola {
                min_parameter,
                max_parameter,
                ..
            } => (*min_parameter, *max_parameter),
            Self::Bezier { .. } => (T::ZERO, T::ONE),
            Self::BSpline {
                degree,
                control_points,
                knots,
                ..
            } => (knots[*degree], knots[control_points.len()]),
        }
    }
}
