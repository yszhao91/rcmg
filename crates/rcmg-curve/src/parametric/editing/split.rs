//! 原生参数曲线的精确分段操作；m与native参数保持。
use super::super::ParametricCurve;
use super::CurveEditError;
use super::spline::{
    Homogeneous, rational_bspline, split_bezier, split_bspline, split_homogeneous,
};
use crate::scalar::is_finite;
use rcmg_core::{FloatScalar, XYZ};

impl<T: FloatScalar> ParametricCurve<T> {
    /// 在参数域内部精确打断一条开放曲线。
    pub fn split_at(&self, parameter: T) -> Result<(Self, Self), CurveEditError> {
        super::validate_arc(self)?;
        if !self.is_valid() {
            return Err(CurveEditError::DegenerateCurve);
        }
        let (domain_start, domain_end) = self.domain();
        let span = domain_end - domain_start;
        if !is_finite(parameter) || !is_finite(span) || span <= T::ZERO {
            return Err(CurveEditError::DegenerateCurve);
        }
        let ratio = (parameter - domain_start) / span;
        if !is_finite(ratio) || ratio <= T::ZERO || ratio >= T::ONE {
            return Err(CurveEditError::ParameterOutside);
        }
        let result = match self {
            Self::Line { start, end } => {
                let split = *start * (T::ONE - ratio) + *end * ratio;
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
                if split == *start || split == *end {
                    return Err(CurveEditError::NumericRange);
                }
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
                    -((*start_angle - *end_angle).rem_euclid(T::TAU))
                } else {
                    (*end_angle - *start_angle).rem_euclid(T::TAU)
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
                if *weight < T::ZERO {
                    return Err(CurveEditError::UnsupportedSignedWeights);
                }
                let weight_scale = (*weight).max(T::ONE);
                let homogeneous = [
                    Homogeneous::new(XYZ::ZERO, T::ONE / weight_scale),
                    Homogeneous::new(*control - *start, *weight / weight_scale),
                    Homogeneous::new(*end - *start, T::ONE / weight_scale),
                ];
                let (left, right) = split_homogeneous(&homogeneous, ratio);
                Ok((
                    rational_bspline(left, *start),
                    rational_bspline(right, *start),
                ))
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
        }?;
        super::checked_pair(result)
    }
}
