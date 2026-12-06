//! 原生参数曲线的精确分段操作；m与native参数保持。
use super::super::ParametricCurve;
use super::CurveEditError;
use super::spline::{
    Homogeneous, rational_bspline, split_bezier, split_bspline, split_homogeneous,
};

impl ParametricCurve {
    /// 在参数域内部精确打断一条开放曲线。
    pub fn split_at(&self, parameter: f32) -> Result<(Self, Self), CurveEditError> {
        if !self.is_valid() {
            return Err(CurveEditError::DegenerateCurve);
        }
        let (domain_start, domain_end) = self.domain();
        let span = domain_end - domain_start;
        if !parameter.is_finite() || span.abs() <= 1.0e-8 {
            return Err(CurveEditError::DegenerateCurve);
        }
        let ratio = (parameter - domain_start) / span;
        if !(1.0e-5..=1.0 - 1.0e-5).contains(&ratio) {
            return Err(CurveEditError::ParameterOutside);
        }
        match self {
            Self::Line { start, end } => {
                let split = *start * (1.0 - ratio) + *end * ratio;
                Ok((
                    Self::Line {
                        start: *start,
                        end: split,
                    },
                    Self::Line {
                        start: split,
                        end: *end,
                    },
                ))
            }
            Self::CircularArc {
                center,
                start,
                end,
                normal,
                clockwise,
            } => {
                let split = self.point_at(parameter);
                Ok((
                    Self::CircularArc {
                        center: *center,
                        start: *start,
                        end: split,
                        normal: *normal,
                        clockwise: *clockwise,
                    },
                    Self::CircularArc {
                        center: *center,
                        start: split,
                        end: *end,
                        normal: *normal,
                        clockwise: *clockwise,
                    },
                ))
            }
            Self::Parabola {
                vertex,
                axis,
                lateral,
                min_parameter,
                max_parameter,
            } => Ok((
                Self::Parabola {
                    vertex: *vertex,
                    axis: *axis,
                    lateral: *lateral,
                    min_parameter: *min_parameter,
                    max_parameter: parameter,
                },
                Self::Parabola {
                    vertex: *vertex,
                    axis: *axis,
                    lateral: *lateral,
                    min_parameter: parameter,
                    max_parameter: *max_parameter,
                },
            )),
            Self::Hyperbola {
                center,
                major,
                minor,
                branch,
                min_parameter,
                max_parameter,
            } => Ok((
                Self::Hyperbola {
                    center: *center,
                    major: *major,
                    minor: *minor,
                    branch: *branch,
                    min_parameter: *min_parameter,
                    max_parameter: parameter,
                },
                Self::Hyperbola {
                    center: *center,
                    major: *major,
                    minor: *minor,
                    branch: *branch,
                    min_parameter: parameter,
                    max_parameter: *max_parameter,
                },
            )),
            Self::EllipticArc {
                center,
                major,
                minor,
                start_angle,
                end_angle,
                clockwise,
            } => {
                let directed = if *clockwise {
                    -((*start_angle - *end_angle).rem_euclid(core::f32::consts::TAU))
                } else {
                    (*end_angle - *start_angle).rem_euclid(core::f32::consts::TAU)
                };
                let split = *start_angle + directed * ratio;
                Ok((
                    Self::EllipticArc {
                        center: *center,
                        major: *major,
                        minor: *minor,
                        start_angle: *start_angle,
                        end_angle: split,
                        clockwise: *clockwise,
                    },
                    Self::EllipticArc {
                        center: *center,
                        major: *major,
                        minor: *minor,
                        start_angle: split,
                        end_angle: *end_angle,
                        clockwise: *clockwise,
                    },
                ))
            }
            Self::Bezier { control_points } => {
                let (left, right) = split_bezier(control_points, ratio);
                Ok((
                    Self::Bezier {
                        control_points: left,
                    },
                    Self::Bezier {
                        control_points: right,
                    },
                ))
            }
            Self::RationalQuadratic {
                start,
                control,
                end,
                weight,
            } => {
                if *weight < 0.0 {
                    return Err(CurveEditError::UnsupportedSignedWeights);
                }
                let homogeneous = [
                    Homogeneous::new(*start, 1.0),
                    Homogeneous::new(*control, *weight),
                    Homogeneous::new(*end, 1.0),
                ];
                let (left, right) = split_homogeneous(&homogeneous, ratio);
                Ok((rational_bspline(left), rational_bspline(right)))
            }
            Self::BSpline {
                degree,
                control_points,
                knots,
                weights,
                closed,
            } => {
                if *closed {
                    return Err(CurveEditError::UnsupportedClosedSpline);
                }
                split_bspline(*degree, control_points, knots, weights, parameter)
            }
            Self::Circle { .. } | Self::Ellipse { .. } => {
                Err(CurveEditError::ClosedCurveRequiresTwoParameters)
            }
        }
    }
}
