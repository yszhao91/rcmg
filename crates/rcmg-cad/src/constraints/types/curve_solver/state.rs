//! CAD求解状态适配；曲线几何由Curve唯一Owner实现。
use super::{CurveSolverState, admission, parameters};
use alloc::vec::Vec;
use rcmg_curve::ParametricCurve;

impl CurveSolverState for ParametricCurve {
    fn is_solver_valid(&self) -> bool {
        admission::accepts(self)
    }
    fn dof_count(&self) -> usize {
        match self {
            Self::Line { .. } | Self::Circle { .. } => 6,
            Self::CircularArc { .. } | Self::Ellipse { .. } | Self::RationalQuadratic { .. } => 9,
            Self::Parabola { .. } | Self::Hyperbola { .. } | Self::EllipticArc { .. } => 11,
            Self::Bezier { control_points } | Self::BSpline { control_points, .. } => {
                control_points.len() * 3
            }
        }
    }
    fn to_params(&self) -> Vec<f32> {
        parameters::to_params(self)
    }
    fn apply_solver_params(&mut self, values: &[f32]) {
        parameters::from_params(self, values);
    }
}
