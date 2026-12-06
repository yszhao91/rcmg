//! 原生参数曲线的精确分段操作；m与native参数保持。
use super::super::ParametricCurve;
use super::{ClosedCurveSegment, CurveEditError};

impl ParametricCurve {
    /// 使用两个不同参数精确拆分圆或椭圆等闭合解析曲线。
    pub fn split_closed_at(
        &self,
        first_parameter: f32,
        second_parameter: f32,
    ) -> Result<(Self, Self), CurveEditError> {
        if !self.is_valid() {
            return Err(CurveEditError::DegenerateCurve);
        }
        if !first_parameter.is_finite() || !second_parameter.is_finite() {
            return Err(CurveEditError::ParameterOutside);
        }
        let tau = core::f32::consts::TAU;
        let first = first_parameter.rem_euclid(tau);
        let second = second_parameter.rem_euclid(tau);
        let span = (second - first).rem_euclid(tau);
        if span <= 1.0e-5 || tau - span <= 1.0e-5 {
            return Err(CurveEditError::DegenerateCurve);
        }
        match self {
            Self::Circle { center, normal, .. } => {
                let first_point = self.point_at(first);
                let second_point = self.point_at(second);
                Ok((
                    Self::CircularArc {
                        center: *center,
                        start: first_point,
                        end: second_point,
                        normal: *normal,
                        clockwise: false,
                    },
                    Self::CircularArc {
                        center: *center,
                        start: second_point,
                        end: first_point,
                        normal: *normal,
                        clockwise: false,
                    },
                ))
            }
            Self::Ellipse {
                center,
                major,
                minor,
            } => Ok((
                Self::EllipticArc {
                    center: *center,
                    major: *major,
                    minor: *minor,
                    start_angle: first,
                    end_angle: second,
                    clockwise: false,
                },
                Self::EllipticArc {
                    center: *center,
                    major: *major,
                    minor: *minor,
                    start_angle: second,
                    end_angle: first,
                    clockwise: false,
                },
            )),
            Self::BSpline { closed: true, .. } => Err(CurveEditError::UnsupportedClosedSpline),
            _ => Err(CurveEditError::ClosedCurveRequiresTwoParameters),
        }
    }

    /// 从闭合解析曲线中显式选择两个参数之间的一条有向分支。
    pub fn closed_segment_between(
        &self,
        first_parameter: f32,
        second_parameter: f32,
        segment: ClosedCurveSegment,
    ) -> Result<Self, CurveEditError> {
        let (first_to_second, second_to_first) =
            self.split_closed_at(first_parameter, second_parameter)?;
        Ok(match segment {
            ClosedCurveSegment::FirstToSecond => first_to_second,
            ClosedCurveSegment::SecondToFirst => second_to_first,
        })
    }
}
