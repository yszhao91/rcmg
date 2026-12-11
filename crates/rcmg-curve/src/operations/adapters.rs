//! 具体曲线的公共能力适配；只转发原求值、导数与保守界，不复制算法。
use super::Curve;
use crate::{CubicBezier, NurbsCurve, ParametricCurve, QuadraticBezier};
use rcmg_core::{FloatScalar, XYZ};
use rcmg_traits::DifferentiableScalar;

impl<T: DifferentiableScalar> Curve<T> for ParametricCurve<T> {
    fn evaluate(&self, parameter: T) -> XYZ<T> {
        self.point_at(parameter)
    }

    fn tangent(&self, parameter: T) -> XYZ<T> {
        let first = self.jet(parameter).first;
        // 与其它Curve实现一样要求该参数处正则；f64不平方微小/巨大导数。
        let length = rcmg_core::reduction::norm(
            [first.x.clone(), first.y.clone(), first.z.clone()].into_iter(),
        );
        first / length
    }

    fn derivative(&self, parameter: T) -> XYZ<T> {
        // 保原生参数导数；不能把单位切向或第二套差分当作导数。
        self.jet(parameter).first
    }

    fn parameter_range(&self) -> (T, T) {
        self.domain()
    }

    fn conservative_bounds(&self, range: (T, T)) -> Option<(XYZ<f64>, XYZ<f64>)>
    where
        T: FloatScalar,
    {
        match self {
            Self::Line { start, end } => {
                crate::bezier::interval_control_bounds(&[*start, *end], range)
            }
            Self::Bezier { control_points } => {
                crate::bezier::interval_control_bounds(control_points, range)
            }
            // 原BSpline含小分母回退，不能直接冒用另一求值器的NURBS证书。
            _ => None,
        }
    }
}

impl Curve<f32> for QuadraticBezier {
    fn evaluate(&self, t: f32) -> XYZ<f32> {
        self.evaluate(t)
    }
    fn tangent(&self, t: f32) -> XYZ<f32> {
        self.derivative(t).normalize()
    }
    fn derivative(&self, t: f32) -> XYZ<f32> {
        self.derivative(t)
    }
    fn parameter_range(&self) -> (f32, f32) {
        (0., 1.)
    }
    fn conservative_bounds(&self, range: (f32, f32)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        crate::bezier::interval_control_bounds(&[self.p0, self.p1, self.p2], range)
    }
}

impl Curve<f32> for CubicBezier {
    fn evaluate(&self, t: f32) -> XYZ<f32> {
        self.evaluate(t)
    }
    fn tangent(&self, t: f32) -> XYZ<f32> {
        self.derivative(t).normalize()
    }
    fn derivative(&self, t: f32) -> XYZ<f32> {
        self.derivative(t)
    }
    fn parameter_range(&self) -> (f32, f32) {
        (0., 1.)
    }
    fn conservative_bounds(&self, range: (f32, f32)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        crate::bezier::interval_control_bounds(&[self.p0, self.p1, self.p2, self.p3], range)
    }
}

impl<T: FloatScalar + Into<f64>> Curve<T> for NurbsCurve<T> {
    fn evaluate(&self, t: T) -> XYZ<T> {
        self.evaluate(t)
    }
    fn tangent(&self, t: T) -> XYZ<T> {
        self.tangent(t)
    }
    fn derivative(&self, t: T) -> XYZ<T> {
        self.derivative(t, 1)
    }
    fn parameter_range(&self) -> (T, T) {
        self.parameter_range()
    }
    fn conservative_bounds(&self, range: (T, T)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        crate::nurbs::interval_evaluation_bounds(
            self.control_points(),
            self.weights(),
            self.knots(),
            self.degree(),
            range,
        )
    }
}
