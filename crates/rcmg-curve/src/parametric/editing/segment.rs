//! 原生参数曲线的精确分段操作；m与native参数保持。
use super::super::ParametricCurve;
use super::CurveEditError;
use super::spline::{Homogeneous, rational_bspline, split_bezier, split_homogeneous};
use crate::scalar::is_finite;
use rcmg_core::{FloatScalar, XYZ};

impl<T: FloatScalar> ParametricCurve<T> {
    /// 精确保留两个参数之间的子曲线。
    pub fn segment_between(&self, first: T, second: T) -> Result<Self, CurveEditError> {
        super::validate_arc(self)?;
        if !self.is_valid() {
            return Err(CurveEditError::DegenerateCurve);
        }
        if !is_finite(first) || !is_finite(second) {
            return Err(CurveEditError::ParameterOutside);
        }
        let (domain_start, domain_end) = self.domain();
        let (start, end) = if first <= second {
            (first, second)
        } else {
            (second, first)
        };
        let span = domain_end - domain_start;
        if !is_finite(span)
            || span <= T::ZERO
            || start < domain_start
            || end > domain_end
            || start >= end
        {
            return Err(CurveEditError::ParameterOutside);
        }
        // 精确全域不重建闭合圆为零跨度弧，也不将相近节点当作相同端点。
        if start == domain_start && end == domain_end {
            return Ok(self.clone());
        }
        let start_ratio = (start - domain_start) / span;
        let end_ratio = (end - domain_start) / span;
        let result = match self {
            Self::Line { start: a, end: b } => Ok(Self::Line {
                start: *a * (T::ONE - start_ratio) + *b * start_ratio,
                end: *a * (T::ONE - end_ratio) + *b * end_ratio,
            }),
            Self::Circle {
                center,
                rim: _,
                normal,
            } => Ok(Self::CircularArc {
                center: *center,
                start: self.point_at(start),
                end: self.point_at(end),
                normal: *normal,
                clockwise: false,
            }),
            Self::CircularArc {
                center,
                normal,
                clockwise,
                ..
            } => Ok(Self::CircularArc {
                center: *center,
                start: self.point_at(start),
                end: self.point_at(end),
                normal: *normal,
                clockwise: *clockwise,
            }),
            Self::Ellipse {
                center,
                major,
                minor,
            } => Ok(Self::EllipticArc {
                center: *center,
                major: *major,
                minor: *minor,
                start_angle: start,
                end_angle: end,
                clockwise: false,
            }),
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
                Ok(Self::EllipticArc {
                    center: *center,
                    major: *major,
                    minor: *minor,
                    start_angle: *start_angle + directed * start_ratio,
                    end_angle: *start_angle + directed * end_ratio,
                    clockwise: *clockwise,
                })
            }
            Self::Parabola {
                vertex,
                axis,
                lateral,
                ..
            } => Ok(Self::Parabola {
                vertex: *vertex,
                axis: *axis,
                lateral: *lateral,
                min_parameter: start,
                max_parameter: end,
            }),
            Self::Hyperbola {
                center,
                major,
                minor,
                branch,
                ..
            } => Ok(Self::Hyperbola {
                center: *center,
                major: *major,
                minor: *minor,
                branch: *branch,
                min_parameter: start,
                max_parameter: end,
            }),
            Self::Bezier { control_points } => {
                let (before_end, _) = split_bezier(control_points, end_ratio);
                let (_, middle) = split_bezier(&before_end, start_ratio / end_ratio);
                Ok(Self::Bezier {
                    control_points: middle,
                })
            }
            Self::RationalQuadratic {
                start: a,
                control,
                end: b,
                weight,
            } => {
                if *weight < T::ZERO {
                    return Err(CurveEditError::UnsupportedSignedWeights);
                }
                let weight_scale = (*weight).max(T::ONE);
                let points = [
                    Homogeneous::new(XYZ::ZERO, T::ONE / weight_scale),
                    Homogeneous::new(*control - *a, *weight / weight_scale),
                    Homogeneous::new(*b - *a, T::ONE / weight_scale),
                ];
                let (before_end, _) = split_homogeneous(&points, end_ratio);
                let (_, middle) = split_homogeneous(&before_end, start_ratio / end_ratio);
                Ok(rational_bspline(middle, *a))
            }
            Self::BSpline { closed: true, .. } => Err(CurveEditError::UnsupportedClosedSpline),
            Self::BSpline { .. } => {
                let before_end = if end == domain_end {
                    self.clone()
                } else {
                    self.split_at(end)?.0
                };
                if start == domain_start {
                    Ok(before_end)
                } else {
                    Ok(before_end.split_at(start)?.1)
                }
            }
        }?;
        super::checked(result)
    }
}
