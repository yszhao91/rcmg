//! CAD求解状态适配；曲线几何由Curve唯一Owner实现。
use super::{CurveSolverState, admission, parameters};
use alloc::vec::Vec;
use rcmg_curve::ParametricCurve;
use rcmg_traits::DifferentiableScalar;

/// 一次求值批次的派生变量投影，不是可回写作者；沿原CAD变量顺序，固定元数据不入优化量。
/// 只用于需完整控制网的非NURBS表示；NURBS走冻结系数视图及活动控制点回调。
pub(crate) fn project_curve_state<S: DifferentiableScalar>(
    source: &ParametricCurve,
    values: &[S],
) -> ParametricCurve<S> {
    let mut result = source.map_scalar(|v| S::constant(f64::from(*v)));
    parameters::from_params(&mut result, values);
    result
}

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
