//! 母线原数据到`Curve<f64>`的准备适配；热路径复用原泛型NURBS，不复制求值算法。
use crate::{ExactFacePairIntersectionError, exact_surface_parameter::widen};
use alloc::vec::Vec;
#[cfg(not(feature = "std"))]
use rcmg_core::FloatScalar;
use rcmg_core::XYZ;
use rcmg_curve::{Curve, NurbsCurve};
use rcmg_topo::{CurveGeometry, evaluate_curve};

pub(super) struct ProjectedProfile<'a> {
    pub(super) profile: &'a CurveGeometry,
    pub(super) axis: XYZ<f64>,
    pub(super) range: (f64, f64),
    pub(super) nurbs: Option<NurbsCurve<f64>>,
    pub(super) circle_axes: Option<[XYZ<f64>; 2]>,
}

impl<'a> ProjectedProfile<'a> {
    pub(super) fn new(
        profile: &'a CurveGeometry,
        axis: XYZ<f32>,
    ) -> Result<Option<Self>, ExactFacePairIntersectionError> {
        let Some(range) = crate::exact_curve_extrusion_parameter::parameter_range(profile) else {
            return Ok(None);
        };
        let nurbs = if let CurveGeometry::Nurbs(curve) = profile {
            Some(NurbsCurve::new(
                copy_as(curve.control_points(), widen)?,
                copy_as(curve.weights(), f64::from)?,
                copy_as(curve.knots(), f64::from)?,
                curve.degree(),
            ))
        } else {
            None
        };
        let circle_axes = if let CurveGeometry::CircularArc {
            normal,
            reference_direction,
            ..
        } = profile
        {
            let Some((x, y)) =
                rcmg_topo::tessellation::try_circular_arc_axes(*normal, *reference_direction)
            else {
                return Ok(None);
            };
            Some([widen(x), widen(y)])
        } else {
            None
        };
        Ok(Some(Self {
            profile,
            axis: widen(axis).normalize(),
            range: (f64::from(range.0), f64::from(range.1)),
            nurbs,
            circle_axes,
        }))
    }

    pub(super) fn source(&self, parameter: f64) -> XYZ<f64> {
        match self.profile {
            CurveGeometry::Line { start, end } => {
                widen(*start) + (widen(*end) - widen(*start)) * parameter
            }
            CurveGeometry::Nurbs(_) => self
                .nurbs
                .as_ref()
                .expect("准备后的NURBS持有同一规范宽类型")
                .evaluate(parameter),
            CurveGeometry::Arc { center, radius, .. } => {
                widen(*center)
                    + XYZ::new(parameter.cos(), parameter.sin(), 0.0) * f64::from(*radius)
            }
            CurveGeometry::CircularArc { center, radius, .. } => {
                let [x, y] = self.circle_axes.expect("圆弧准备已验证原参考轴");
                let angle = rcmg_topo::pcurve::periodic_parameter_f64(parameter);
                widen(*center)
                    + x * (f64::from(*radius) * angle.cos())
                    + y * (f64::from(*radius) * angle.sin())
            }
            // 原程序化Rail没有保守界，仍返回未覆盖报告，不冒称获得f64完整性。
            _ => widen(evaluate_curve(self.profile, parameter as f32)),
        }
    }
}

impl Curve<f64> for ProjectedProfile<'_> {
    fn evaluate(&self, parameter: f64) -> XYZ<f64> {
        let point = self.source(parameter);
        point - self.axis * point.dot(self.axis)
    }

    fn tangent(&self, parameter: f64) -> XYZ<f64> {
        let derivative = self.derivative(parameter);
        let length = derivative.length();
        if length > 0.0 {
            derivative / length
        } else {
            XYZ::ZERO
        }
    }

    fn derivative(&self, parameter: f64) -> XYZ<f64> {
        let derivative = match self.profile {
            CurveGeometry::Line { start, end } => widen(*end) - widen(*start),
            CurveGeometry::Nurbs(_) => self
                .nurbs
                .as_ref()
                .expect("原生NURBS已准备")
                .regular_tangent_derivative(parameter),
            CurveGeometry::Arc { radius, .. } => {
                XYZ::new(-parameter.sin(), parameter.cos(), 0.0) * f64::from(*radius)
            }
            CurveGeometry::CircularArc { radius, .. } => {
                let [x, y] = self.circle_axes.expect("原参考轴已准备");
                let angle = rcmg_topo::pcurve::periodic_parameter_f64(parameter);
                x * (-f64::from(*radius) * angle.sin()) + y * (f64::from(*radius) * angle.cos())
            }
            _ => {
                let h = ((self.range.1 - self.range.0).abs() * 1e-4).max(1e-6);
                let lower = (parameter - h).max(self.range.0.min(self.range.1));
                let upper = (parameter + h).min(self.range.0.max(self.range.1));
                if upper <= lower {
                    return XYZ::ZERO;
                }
                (self.source(upper) - self.source(lower)) / (upper - lower)
            }
        };
        derivative - self.axis * derivative.dot(self.axis)
    }

    fn parameter_range(&self) -> (f64, f64) {
        self.range
    }

    fn conservative_bounds(&self, range: (f64, f64)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        super::profile_bounds::projected(self, range)
    }
}

fn copy_as<T: Copy, U>(
    values: &[T],
    convert: impl Fn(T) -> U,
) -> Result<Vec<U>, ExactFacePairIntersectionError> {
    let mut output = Vec::new();
    output
        .try_reserve_exact(values.len())
        .map_err(|_| ExactFacePairIntersectionError::PreparationCapacity)?;
    output.extend(values.iter().copied().map(convert));
    Ok(output)
}
