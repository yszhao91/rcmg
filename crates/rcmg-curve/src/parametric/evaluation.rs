//! 参数曲线解析求值、导数、弧长与最近点投影。

use rcmg_core::XYZ;
use rcmg_traits::DifferentiableScalar;

use super::ParametricCurve;
use super::circular::{circular_arc_span, circular_jet, circular_point, directed_span};
use super::spline::{bezier_jet, de_casteljau, native_rational_jet, rational_quadratic};
use crate::{CurveControl, CurveJet};

impl<T: DifferentiableScalar> ParametricCurve<T> {
    /// 按原生参数求值；开放曲线夹域，闭合曲线回绕，显式圆弧端点保真。
    pub fn point_at(&self, parameter: T) -> XYZ<T> {
        let t = self.normalized_parameter(parameter);
        match self {
            Self::Line { start, end } => {
                start.clone() * (T::constant(1.0) - t.clone()) + end.clone() * t.clone()
            }
            Self::Circle {
                center,
                rim,
                normal,
            } => circular_point(center.clone(), rim.clone(), normal.clone(), t),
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
                match super::endpoint::arc_endpoint(t.clone()) {
                    Some(CurveControl::Start) => start.clone(),
                    Some(CurveControl::End) => end.clone(),
                    _ => circular_point(
                        center.clone(),
                        start.clone(),
                        normal.clone(),
                        circular_arc_span(
                            center.clone(),
                            start.clone(),
                            end.clone(),
                            normal.clone(),
                            *clockwise,
                        ) * t.clone(),
                    ),
                }
            }
            Self::Parabola {
                vertex,
                axis,
                lateral,
                ..
            } => {
                vertex.clone()
                    + axis.clone() * (t.clone() * t.clone())
                    + lateral.clone() * t.clone()
            }
            Self::Hyperbola {
                center,
                major,
                minor,
                branch,
                ..
            } => {
                center.clone()
                    + major.clone() * (T::constant(f64::from(*branch)) * t.clone().cosh())
                    + minor.clone() * t.clone().sinh()
            }
            Self::RationalQuadratic {
                start,
                control,
                end,
                weight,
            } => rational_quadratic(
                start.clone(),
                control.clone(),
                end.clone(),
                weight.clone(),
                t,
            ),
            Self::Ellipse {
                center,
                major,
                minor,
            } => center.clone() + major.clone() * t.clone().cos() + minor.clone() * t.clone().sin(),
            Self::EllipticArc {
                center,
                major,
                minor,
                start_angle,
                end_angle,
                clockwise,
            } => {
                let angle = start_angle.clone()
                    + directed_span(start_angle.clone(), end_angle.clone(), *clockwise) * t;
                center.clone() + major.clone() * angle.clone().cos() + minor.clone() * angle.sin()
            }
            Self::Bezier { control_points } => de_casteljau(control_points, t),
            Self::BSpline {
                degree,
                control_points,
                knots,
                weights,
                ..
            } => crate::nurbs::evaluate_rational(control_points, weights, knots, *degree, t),
        }
    }

    /// 位置及原生参数一、二阶导数；有理曲线共用解析齐次导数，不作夹域差分。
    pub fn jet(&self, parameter: T) -> CurveJet<T> {
        let t = self.normalized_parameter(parameter);
        match self {
            Self::Line { start, end } => CurveJet {
                point: start.clone() * (T::constant(1.0) - t.clone()) + end.clone() * t.clone(),
                first: end.clone() - start.clone(),
                second: XYZ::new(T::constant(0.0), T::constant(0.0), T::constant(0.0)),
            },
            Self::Circle {
                center,
                rim,
                normal,
            } => circular_jet(
                center.clone(),
                rim.clone(),
                normal.clone(),
                t,
                T::constant(1.0),
            ),
            Self::CircularArc {
                center,
                start,
                end,
                normal,
                clockwise,
            } => {
                let span = circular_arc_span(
                    center.clone(),
                    start.clone(),
                    end.clone(),
                    normal.clone(),
                    *clockwise,
                );
                circular_jet(
                    center.clone(),
                    start.clone(),
                    normal.clone(),
                    span.clone() * t.clone(),
                    span,
                )
            }
            Self::Parabola {
                vertex,
                axis,
                lateral,
                ..
            } => CurveJet {
                point: vertex.clone()
                    + axis.clone() * (t.clone() * t.clone())
                    + lateral.clone() * t.clone(),
                first: axis.clone() * (T::constant(2.0) * t) + lateral.clone(),
                second: axis.clone() * T::constant(2.0),
            },
            Self::Hyperbola {
                center,
                major,
                minor,
                branch,
                ..
            } => {
                let side = T::constant(f64::from(*branch));
                CurveJet {
                    point: center.clone()
                        + major.clone() * (side.clone() * t.clone().cosh())
                        + minor.clone() * t.clone().sinh(),
                    first: major.clone() * (side.clone() * t.clone().sinh())
                        + minor.clone() * t.clone().cosh(),
                    second: major.clone() * (side.clone() * t.clone().cosh())
                        + minor.clone() * t.clone().sinh(),
                }
            }
            Self::RationalQuadratic { .. } | Self::BSpline { .. } => native_rational_jet(self, t),
            Self::Ellipse {
                center,
                major,
                minor,
            } => CurveJet {
                point: center.clone()
                    + major.clone() * t.clone().cos()
                    + minor.clone() * t.clone().sin(),
                first: -major.clone() * t.clone().sin() + minor.clone() * t.clone().cos(),
                second: -major.clone() * t.clone().cos() - minor.clone() * t.clone().sin(),
            },
            Self::EllipticArc {
                center,
                major,
                minor,
                start_angle,
                end_angle,
                clockwise,
            } => {
                let scale = directed_span(start_angle.clone(), end_angle.clone(), *clockwise);
                let angle = start_angle.clone() + scale.clone() * t;
                CurveJet {
                    point: center.clone()
                        + major.clone() * angle.clone().cos()
                        + minor.clone() * angle.clone().sin(),
                    first: (-major.clone() * angle.clone().sin()
                        + minor.clone() * angle.clone().cos())
                        * scale.clone(),
                    second: (-major.clone() * angle.clone().cos() - minor.clone() * angle.sin())
                        * scale.clone()
                        * scale,
                }
            }
            Self::Bezier { control_points } => bezier_jet(control_points, t),
        }
    }
}
