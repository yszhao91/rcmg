//! 原生参数曲线的精确分段操作；m与native参数保持。
use super::super::ParametricCurve;
use super::{ClosedCurveSegment, CurveEditError};
use crate::scalar::is_finite;
use rcmg_core::FloatScalar;

impl<T: FloatScalar> ParametricCurve<T> {
    /// 使用两个不同参数精确拆分圆或椭圆等闭合解析曲线。
    pub fn split_closed_at(
        &self,
        first_parameter: T,
        second_parameter: T,
    ) -> Result<(Self, Self), CurveEditError> {
        if !self.is_valid() {
            return Err(CurveEditError::DegenerateCurve);
        }
        if !is_finite(first_parameter) || !is_finite(second_parameter) {
            return Err(CurveEditError::ParameterOutside);
        }
        let tau = T::TAU;
        let first = first_parameter.rem_euclid(tau);
        let second = second_parameter.rem_euclid(tau);
        let span = (second - first).rem_euclid(tau);
        if !is_finite(span) || span <= T::ZERO || span >= tau {
            return Err(CurveEditError::DegenerateCurve);
        }
        let result = match self {
            Self::Circle { center, normal, .. } => {
                let first_point = self.point_at(first);
                let second_point = self.point_at(second);
                if first_point == second_point {
                    return Err(CurveEditError::NumericRange);
                }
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
        }?;
        super::checked_pair(result)
    }

    /// 从闭合解析曲线中显式选择两个参数之间的一条有向分支。
    pub fn closed_segment_between(
        &self,
        first_parameter: T,
        second_parameter: T,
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
