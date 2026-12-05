//! 裁剪误差使用宽中间值；复用原交线系数与同一求值正文，不放大请求预算。
use super::{ExactIntersectionCurve3, circle_frame};
use crate::exact_surface_parameter::widen;
use rcmg_core::{FloatScalar, XYZ};

pub(super) fn evaluate_analytic<T: FloatScalar>(
    curve: &ExactIntersectionCurve3,
    parameter: T,
) -> XYZ<T> {
    let cast = |v: XYZ<f32>| XYZ::new(T::from_f32(v.x), T::from_f32(v.y), T::from_f32(v.z));
    match curve {
        ExactIntersectionCurve3::Line(line) => cast(line.origin) + cast(line.direction) * parameter,
        ExactIntersectionCurve3::Circle(circle) => {
            let (u, v) = circle_frame(*circle);
            cast(circle.center)
                + cast(u) * (T::from_f32(circle.radius) * parameter.cos())
                + cast(v) * (T::from_f32(circle.radius) * parameter.sin())
        }
        ExactIntersectionCurve3::Ellipse(ellipse) => {
            cast(ellipse.center)
                + cast(ellipse.axis_u) * parameter.cos()
                + cast(ellipse.axis_v) * parameter.sin()
        }
        ExactIntersectionCurve3::Spline(_) => unreachable!("样条不属于解析交线求值分支"),
    }
}

impl ExactIntersectionCurve3 {
    /// 原系数在f64中求值；样条继承原近似误差，不改写其对真实交线的误差证明。
    pub(super) fn evaluate_for_measurement(&self, parameter: f32) -> XYZ<f64> {
        match self {
            Self::Spline(spline) => {
                let upper = spline.segments().len() as f32;
                let value = parameter.clamp(0.0, upper);
                let index = if value >= upper {
                    spline.segments().len() - 1
                } else {
                    value.floor() as usize
                };
                let local = if value >= upper {
                    1.0
                } else {
                    value - index as f32
                };
                let [a, b, c, d] = spline.segments()[index].map(widen);
                rcmg_curve::interpolation::bezier_cubic(a, b, c, d, f64::from(local))
            }
            _ => evaluate_analytic(self, f64::from(parameter)),
        }
    }
}

/// 参数域分类仍由Topo现有f32模型拥有，仅在该边界降为其原生表示。
pub(super) fn native_uv(uv: [f64; 2]) -> [f32; 2] {
    uv.map(|value| value as f32)
}
