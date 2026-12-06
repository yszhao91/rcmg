//! 原生参数域；数据合法性不包含CAD求解器的尺度门槛。
use super::ParametricCurve;
use core::f32::consts::TAU;

impl ParametricCurve {
    /// 返回原生参数范围；须先确认is_valid，畸形B-Spline不能直接索引。
    pub fn domain(&self) -> (f32, f32) {
        match self {
            Self::Line { .. }
            | Self::CircularArc { .. }
            | Self::EllipticArc { .. }
            | Self::RationalQuadratic { .. } => (0.0, 1.0),
            Self::Circle { .. } | Self::Ellipse { .. } => (0.0, TAU),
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
            Self::Bezier { .. } => (0.0, 1.0),
            Self::BSpline {
                degree,
                control_points,
                knots,
                ..
            } => (knots[*degree], knots[control_points.len()]),
        }
    }
}
