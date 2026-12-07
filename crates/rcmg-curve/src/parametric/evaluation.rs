//! 参数曲线解析求值、导数、弧长与最近点投影。

use rcmg_core::{FloatScalar, XYZ};

use super::ParametricCurve;
use super::circular::{circular_arc_span, circular_jet, circular_point, directed_span};
use super::spline::{
    bezier_jet, de_casteljau, native_rational_jet, numerical_jet, rational_bspline,
    rational_quadratic,
};
use crate::{CurveControl, CurveJet};

impl<T: FloatScalar> ParametricCurve<T> {
    /// 按原生参数求值；开放曲线夹域，闭合曲线回绕，显式圆弧端点保真。
    pub fn point_at(&self, parameter: T) -> XYZ<T> {
        let t = self.normalized_parameter(parameter);
        match self {
            Self::Line { start, end } => *start * (T::ONE - t) + *end * t,
            Self::Circle {
                center,
                rim,
                normal,
            } => circular_point(*center, *rim, *normal, t),
            Self::CircularArc {
                center,
                start,
                end,
                normal,
                clockwise,
            } => {
                // 圆弧的显式控制端点是草图约束、拓扑焊接和持久化共同依赖的契约。
                // 求解容差内两端半径可能存在微小差异，内部圆弧仍按起点半径评估，
                // 但参数域端点必须严格插值，不能返回重新投影后的近似端点。
                match super::endpoint::arc_endpoint(t) {
                    Some(CurveControl::Start) => *start,
                    Some(CurveControl::End) => *end,
                    _ => circular_point(
                        *center,
                        *start,
                        *normal,
                        circular_arc_span(*center, *start, *end, *normal, *clockwise) * t,
                    ),
                }
            }
            Self::Parabola {
                vertex,
                axis,
                lateral,
                ..
            } => *vertex + *axis * (t * t) + *lateral * t,
            Self::Hyperbola {
                center,
                major,
                minor,
                branch,
                ..
            } => {
                *center + *major * (T::from_f64(f64::from(*branch)) * t.cosh()) + *minor * t.sinh()
            }
            Self::RationalQuadratic {
                start,
                control,
                end,
                weight,
            } => rational_quadratic(*start, *control, *end, *weight, t),
            Self::Ellipse {
                center,
                major,
                minor,
            } => *center + *major * t.cos() + *minor * t.sin(),
            Self::EllipticArc {
                center,
                major,
                minor,
                start_angle,
                end_angle,
                clockwise,
            } => {
                let angle = *start_angle + directed_span(*start_angle, *end_angle, *clockwise) * t;
                *center + *major * angle.cos() + *minor * angle.sin()
            }
            Self::Bezier { control_points } => de_casteljau(control_points, t),
            Self::BSpline {
                degree,
                control_points,
                knots,
                weights,
                ..
            } => rational_bspline(*degree, control_points, knots, weights, t),
        }
    }

    /// 位置及原生参数一、二阶导数；f64有理曲线解析求导，f32保原作者差分策略。
    pub fn jet(&self, parameter: T) -> CurveJet<T> {
        let t = self.normalized_parameter(parameter);
        match self {
            Self::Line { start, end } => CurveJet {
                point: *start * (T::ONE - t) + *end * t,
                first: *end - *start,
                second: XYZ::new(T::ZERO, T::ZERO, T::ZERO),
            },
            Self::Circle {
                center,
                rim,
                normal,
            } => circular_jet(*center, *rim, *normal, t, T::ONE),
            Self::CircularArc {
                center,
                start,
                end,
                normal,
                clockwise,
            } => {
                let span = circular_arc_span(*center, *start, *end, *normal, *clockwise);
                circular_jet(*center, *start, *normal, span * t, span)
            }
            Self::Parabola {
                vertex,
                axis,
                lateral,
                ..
            } => CurveJet {
                point: *vertex + *axis * (t * t) + *lateral * t,
                first: *axis * (T::from_f64(2.0) * t) + *lateral,
                second: *axis * T::from_f64(2.0),
            },
            Self::Hyperbola {
                center,
                major,
                minor,
                branch,
                ..
            } => {
                let side = T::from_f64(f64::from(*branch));
                CurveJet {
                    point: *center + *major * (side * t.cosh()) + *minor * t.sinh(),
                    first: *major * (side * t.sinh()) + *minor * t.cosh(),
                    second: *major * (side * t.cosh()) + *minor * t.sinh(),
                }
            }
            Self::RationalQuadratic { .. } | Self::BSpline { .. } => {
                if T::MANTISSA_DIGITS == f32::MANTISSA_DIGITS {
                    numerical_jet(self, t)
                } else {
                    native_rational_jet(self, t)
                }
            }
            Self::Ellipse {
                center,
                major,
                minor,
            } => CurveJet {
                point: *center + *major * t.cos() + *minor * t.sin(),
                first: -*major * t.sin() + *minor * t.cos(),
                second: -*major * t.cos() - *minor * t.sin(),
            },
            Self::EllipticArc {
                center,
                major,
                minor,
                start_angle,
                end_angle,
                clockwise,
            } => {
                let scale = directed_span(*start_angle, *end_angle, *clockwise);
                let angle = *start_angle + scale * t;
                CurveJet {
                    point: *center + *major * angle.cos() + *minor * angle.sin(),
                    first: (-*major * angle.sin() + *minor * angle.cos()) * scale,
                    second: (-*major * angle.cos() - *minor * angle.sin()) * scale * scale,
                }
            }
            Self::Bezier { control_points } => bezier_jet(control_points, t),
        }
    }
}
