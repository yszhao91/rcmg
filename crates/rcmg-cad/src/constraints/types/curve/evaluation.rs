//! 参数曲线解析求值、导数、弧长与最近点投影。

use core::f32::consts::TAU;
use rcmg_core::XYZ;

use super::spline::{
    bezier_jet, de_casteljau, numerical_jet, rational_bspline, rational_quadratic,
};
use super::{CurveJet, ParametricCurve};
use crate::constraints::types::CurveControl;

impl ParametricCurve {
    pub fn point_at(&self, parameter: f32) -> XYZ<f32> {
        let t = self.normalized_parameter(parameter);
        match self {
            Self::Line { start, end } => *start * (1.0 - t) + *end * t,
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
            } => *center + *major * (f32::from(*branch) * t.cosh()) + *minor * t.sinh(),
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

    pub fn jet(&self, parameter: f32) -> CurveJet {
        let t = self.normalized_parameter(parameter);
        match self {
            Self::Line { start, end } => CurveJet {
                point: *start * (1.0 - t) + *end * t,
                first: *end - *start,
                second: XYZ::new(0.0, 0.0, 0.0),
            },
            Self::Circle {
                center,
                rim,
                normal,
            } => circular_jet(*center, *rim, *normal, t, 1.0),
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
                first: *axis * (2.0 * t) + *lateral,
                second: *axis * 2.0,
            },
            Self::Hyperbola {
                center,
                major,
                minor,
                branch,
                ..
            } => {
                let side = f32::from(*branch);
                CurveJet {
                    point: *center + *major * (side * t.cosh()) + *minor * t.sinh(),
                    first: *major * (side * t.sinh()) + *minor * t.cosh(),
                    second: *major * (side * t.cosh()) + *minor * t.sinh(),
                }
            }
            Self::RationalQuadratic { .. } | Self::BSpline { .. } => numerical_jet(self, t),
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

    pub fn length(&self) -> f32 {
        let (start, end) = self.domain();
        let steps = 64;
        let h = (end - start) / steps as f32;
        (0..=steps)
            .map(|index| {
                let weight = if index == 0 || index == steps {
                    1.0
                } else if index % 2 == 0 {
                    2.0
                } else {
                    4.0
                };
                weight * self.jet(start + index as f32 * h).first.length()
            })
            .sum::<f32>()
            * h.abs()
            / 3.0
    }

    pub fn control_point(&self, control: CurveControl) -> Option<XYZ<f32>> {
        match (self, control) {
            (Self::Line { start, .. }, CurveControl::Start)
            | (Self::CircularArc { start, .. }, CurveControl::Start)
            | (Self::RationalQuadratic { start, .. }, CurveControl::Start) => Some(*start),
            (Self::Line { end, .. }, CurveControl::End)
            | (Self::CircularArc { end, .. }, CurveControl::End)
            | (Self::RationalQuadratic { end, .. }, CurveControl::End) => Some(*end),
            (
                Self::Circle { center, .. }
                | Self::CircularArc { center, .. }
                | Self::Ellipse { center, .. }
                | Self::EllipticArc { center, .. }
                | Self::Hyperbola { center, .. },
                CurveControl::Center,
            ) => Some(*center),
            (Self::Parabola { vertex, .. }, CurveControl::Center) => Some(*vertex),
            (Self::Circle { rim, .. }, CurveControl::Rim) => Some(*rim),
            (
                Self::Ellipse { center, major, .. }
                | Self::EllipticArc { center, major, .. }
                | Self::Hyperbola { center, major, .. },
                CurveControl::Major,
            ) => Some(*center + *major),
            (Self::Parabola { vertex, axis, .. }, CurveControl::Major) => Some(*vertex + *axis),
            (
                Self::Ellipse { center, minor, .. }
                | Self::EllipticArc { center, minor, .. }
                | Self::Hyperbola { center, minor, .. },
                CurveControl::Minor,
            ) => Some(*center + *minor),
            (
                Self::Parabola {
                    vertex, lateral, ..
                },
                CurveControl::Minor,
            ) => Some(*vertex + *lateral),
            (
                Self::EllipticArc {
                    center,
                    major,
                    minor,
                    start_angle,
                    ..
                },
                CurveControl::Start,
            ) => Some(*center + *major * start_angle.cos() + *minor * start_angle.sin()),
            (
                Self::EllipticArc {
                    center,
                    major,
                    minor,
                    end_angle,
                    ..
                },
                CurveControl::End,
            ) => Some(*center + *major * end_angle.cos() + *minor * end_angle.sin()),
            (
                Self::Parabola { min_parameter, .. } | Self::Hyperbola { min_parameter, .. },
                CurveControl::Start,
            ) => Some(self.point_at(*min_parameter)),
            (
                Self::Parabola { max_parameter, .. } | Self::Hyperbola { max_parameter, .. },
                CurveControl::End,
            ) => Some(self.point_at(*max_parameter)),
            (Self::RationalQuadratic { control, .. }, CurveControl::Control(1)) => Some(*control),
            (
                Self::Bezier { control_points } | Self::BSpline { control_points, .. },
                CurveControl::Control(index),
            ) => control_points.get(index).copied(),
            _ => None,
        }
    }

    pub fn nearest_parameter(&self, target: XYZ<f32>) -> f32 {
        let (start, end) = self.domain();
        let mut best = start;
        let mut best_distance = f32::INFINITY;
        for index in 0..=64 {
            let parameter = start + (end - start) * index as f32 / 64.0;
            let delta = self.point_at(parameter) - target;
            let distance = delta.dot(delta);
            if distance < best_distance {
                best = parameter;
                best_distance = distance;
            }
        }
        for _ in 0..12 {
            let jet = self.jet(best);
            let delta = jet.point - target;
            let denominator = jet.first.dot(jet.first) + delta.dot(jet.second);
            if denominator.abs() <= 1.0e-9 {
                break;
            }
            let next = self.normalized_parameter(best - delta.dot(jet.first) / denominator);
            if (next - best).abs() <= 1.0e-6 {
                best = next;
                break;
            }
            best = next;
        }
        best
    }

    fn normalized_parameter(&self, value: f32) -> f32 {
        let (start, end) = self.domain();
        match self {
            Self::Circle { .. } | Self::Ellipse { .. } | Self::BSpline { closed: true, .. } => {
                let span = end - start;
                if span.abs() <= 1.0e-8 {
                    start
                } else {
                    start + (value - start).rem_euclid(span)
                }
            }
            _ => value.clamp(start.min(end), start.max(end)),
        }
    }
}

fn circular_axes(center: XYZ<f32>, rim: XYZ<f32>, normal: XYZ<f32>) -> (XYZ<f32>, XYZ<f32>) {
    let radial = rim - center;
    let unit_normal = normal / normal.length().max(1.0e-8);
    let perpendicular = unit_normal.cross(radial);
    (
        radial,
        perpendicular / perpendicular.length().max(1.0e-8) * radial.length(),
    )
}
fn circular_point(center: XYZ<f32>, rim: XYZ<f32>, normal: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let (u, v) = circular_axes(center, rim, normal);
    center + u * angle.cos() + v * angle.sin()
}
fn circular_jet(
    center: XYZ<f32>,
    rim: XYZ<f32>,
    normal: XYZ<f32>,
    angle: f32,
    scale: f32,
) -> CurveJet {
    let (u, v) = circular_axes(center, rim, normal);
    CurveJet {
        point: center + u * angle.cos() + v * angle.sin(),
        first: (-u * angle.sin() + v * angle.cos()) * scale,
        second: (-u * angle.cos() - v * angle.sin()) * scale * scale,
    }
}
fn circular_arc_span(
    center: XYZ<f32>,
    start: XYZ<f32>,
    end: XYZ<f32>,
    normal: XYZ<f32>,
    clockwise: bool,
) -> f32 {
    let (u, v) = circular_axes(center, start, normal);
    let relative = end - center;
    let radius_squared = u.dot(u).max(1.0e-8);
    let mut angle = (relative.dot(v) / radius_squared).atan2(relative.dot(u) / radius_squared);
    if clockwise {
        if angle > 0.0 {
            angle -= TAU;
        }
    } else if angle < 0.0 {
        angle += TAU;
    }
    angle
}
fn directed_span(start: f32, end: f32, clockwise: bool) -> f32 {
    if clockwise {
        -((start - end).rem_euclid(TAU))
    } else {
        (end - start).rem_euclid(TAU)
    }
}
