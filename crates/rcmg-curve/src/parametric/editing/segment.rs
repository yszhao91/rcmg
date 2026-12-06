//! 原生参数曲线的精确分段操作；m与native参数保持。
use super::super::ParametricCurve;
use super::CurveEditError;
use super::spline::{Homogeneous, rational_bspline, split_bezier, split_homogeneous};

impl ParametricCurve {
    /// 精确保留两个参数之间的子曲线。
    pub fn segment_between(&self, first: f32, second: f32) -> Result<Self, CurveEditError> {
        if !self.is_valid() {
            return Err(CurveEditError::DegenerateCurve);
        }
        if !first.is_finite() || !second.is_finite() {
            return Err(CurveEditError::ParameterOutside);
        }
        let (domain_start, domain_end) = self.domain();
        let (start, end) = if first <= second {
            (first, second)
        } else {
            (second, first)
        };
        let span = domain_end - domain_start;
        if start < domain_start - 1.0e-6
            || end > domain_end + 1.0e-6
            || end - start <= span.abs() * 1.0e-5
        {
            return Err(CurveEditError::ParameterOutside);
        }
        let start_ratio = (start - domain_start) / span;
        let end_ratio = (end - domain_start) / span;
        match self {
            Self::Line { start: a, end: b } => Ok(Self::Line {
                start: *a * (1.0 - start_ratio) + *b * start_ratio,
                end: *a * (1.0 - end_ratio) + *b * end_ratio,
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
                    -((*start_angle - *end_angle).rem_euclid(core::f32::consts::TAU))
                } else {
                    (*end_angle - *start_angle).rem_euclid(core::f32::consts::TAU)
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
                let (_, middle) = split_bezier(&before_end, start_ratio / end_ratio.max(1.0e-12));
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
                if *weight < 0.0 {
                    return Err(CurveEditError::UnsupportedSignedWeights);
                }
                let points = [
                    Homogeneous::new(*a, 1.0),
                    Homogeneous::new(*control, *weight),
                    Homogeneous::new(*b, 1.0),
                ];
                let (before_end, _) = split_homogeneous(&points, end_ratio);
                let (_, middle) =
                    split_homogeneous(&before_end, start_ratio / end_ratio.max(1.0e-12));
                Ok(rational_bspline(middle))
            }
            Self::BSpline { closed: true, .. } => Err(CurveEditError::UnsupportedClosedSpline),
            Self::BSpline { .. } => {
                if (start - domain_start).abs() <= 1.0e-6 && (end - domain_end).abs() <= 1.0e-6 {
                    return Ok(self.clone());
                }
                let before_end = if (end - domain_end).abs() <= 1.0e-6 {
                    self.clone()
                } else {
                    self.split_at(end)?.0
                };
                if (start - domain_start).abs() <= 1.0e-6 {
                    Ok(before_end)
                } else {
                    Ok(before_end.split_at(start)?.1)
                }
            }
        }
    }
}
