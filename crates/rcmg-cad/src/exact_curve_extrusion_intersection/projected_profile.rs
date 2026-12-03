//! 原母线沿公共拉伸轴的投影适配；求值仍消费Topo作者。
use rcmg_core::XYZ;
use rcmg_curve::Curve;
use rcmg_topo::{CurveGeometry, evaluate_curve};
pub(super) struct ProjectedProfile<'a> {
    pub(super) profile: &'a CurveGeometry,
    pub(super) axis: XYZ<f32>,
    pub(super) range: (f32, f32),
}

impl<'a> ProjectedProfile<'a> {
    pub(super) fn new(profile: &'a CurveGeometry, axis: XYZ<f32>) -> Option<Self> {
        Some(Self {
            profile,
            axis,
            range: crate::exact_curve_extrusion_parameter::parameter_range(profile)?,
        })
    }

    pub(super) fn source(&self, parameter: f32) -> XYZ<f32> {
        evaluate_curve(self.profile, parameter)
    }
}

impl Curve<f32> for ProjectedProfile<'_> {
    fn evaluate(&self, parameter: f32) -> XYZ<f32> {
        let point = self.source(parameter);
        point - self.axis * point.dot(self.axis)
    }

    fn tangent(&self, parameter: f32) -> XYZ<f32> {
        let derivative = self.derivative(parameter);
        let length = derivative.length();
        if length > f32::EPSILON {
            derivative / length
        } else {
            XYZ::ZERO
        }
    }

    fn derivative(&self, parameter: f32) -> XYZ<f32> {
        let span = (self.range.1 - self.range.0).abs();
        let h = (span * 1.0e-4).max(1.0e-6);
        let lower = (parameter - h).max(self.range.0.min(self.range.1));
        let upper = (parameter + h).min(self.range.0.max(self.range.1));
        if upper - lower <= f32::EPSILON {
            return XYZ::ZERO;
        }
        (self.evaluate(upper) - self.evaluate(lower)) / (upper - lower)
    }

    fn parameter_range(&self) -> (f32, f32) {
        self.range
    }

    fn conservative_bounds(&self, range: (f32, f32)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        super::profile_bounds::projected(self.profile, self.axis, range)
    }
}
