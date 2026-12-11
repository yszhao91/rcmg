//! 保原表示的XY左侧解析偏移；与采样偏移共用原法向/错误及Core缩放范数。
use super::ParametricCurve;
use crate::{
    OffsetDirection, OffsetError,
    offset::{finite_point, normal_from_unit_tangent},
    scalar::is_finite,
};
use rcmg_core::{FloatScalar, XYZ};

impl<T: FloatScalar> ParametricCurve<T> {
    /// 保Line/Circle/CircularArc类型的XY左侧偏移，正距离为Z×原切向，单位m。
    /// Line允许斜空间段（Z不变），圆/弧须处于平行XY的平面；其它表示明确不支持。
    /// 不建立材料域、不裁去自交。圆半径消失/越界、方向退化或不可表示的位移报错。
    /// 零距离返回同一合法表示的副本；保原normal/clockwise及参数域，不改作者。
    pub fn offset_analytic_2d(&self, distance: T) -> Result<Self, OffsetError> {
        self.check_offset_source(distance)?;
        if distance == T::ZERO {
            return match self {
                Self::Line { .. } | Self::Circle { .. } | Self::CircularArc { .. } => {
                    Ok(self.clone())
                }
                _ => Err(OffsetError::UnsupportedRepresentation),
            };
        }
        let result = match self {
            Self::Line { start, end } => {
                let normal = left(*end - *start)?;
                let shift = normal * distance;
                Self::Line {
                    start: *start + shift,
                    end: *end + shift,
                }
            }
            Self::Circle {
                center,
                rim,
                normal,
            } => {
                let sign = circular_sign(*center, *rim, *normal, false)?;
                Self::Circle {
                    center: *center,
                    rim: radial(*center, *rim, -sign * distance)?,
                    normal: *normal,
                }
            }
            Self::CircularArc {
                center,
                start,
                end,
                normal,
                clockwise,
            } => {
                let sign = arc_sign(*center, *start, *end, *normal, *clockwise)?;
                Self::CircularArc {
                    center: *center,
                    start: radial(*center, *start, -sign * distance)?,
                    end: radial(*center, *end, -sign * distance)?,
                    normal: *normal,
                    clockwise: *clockwise,
                }
            }
            _ => return Err(OffsetError::UnsupportedRepresentation),
        };
        if !result.is_valid() {
            return Err(OffsetError::NumericRange);
        }
        // 世界位移可表示也不能把原有线段的形状舍入掉；常量来源与数值塌缩不同。
        if let (Self::Line { start: a, end: b }, Self::Line { start: c, end: d }) = (self, &result)
            && a != b
            && c == d
        {
            return Err(OffsetError::NumericResolution);
        }
        if distance != T::ZERO && result == *self {
            return Err(OffsetError::NumericResolution);
        }
        Ok(result)
    }

    /// 点击点到原曲线的带符号XY偏移距离（m），正号仍为XY左侧。
    /// Line使用无限支持线，不钳到端点；圆/弧使用完整支持圆，不钳到角域。
    /// 其它表示在既有nearest_parameter候选处投影左法向，不声称全局最近距离。
    /// 不改变源数据；非法点/方向/数值范围明确失败，零结果是合法的源上点击。
    pub fn offset_distance_2d(&self, point: XYZ<T>) -> Result<T, OffsetError> {
        self.check_offset_source(T::ZERO)?;
        if !finite_point(point) {
            return Err(OffsetError::InvalidSample);
        }
        let result = match self {
            Self::Line { start, end } => (*start, left(*end - *start)?, None),
            Self::Circle {
                center,
                rim,
                normal,
            } => {
                let sign = circular_sign(*center, *rim, *normal, false)?;
                (
                    *center,
                    XYZ::ZERO,
                    Some((super::numeric::length(*rim - *center), sign)),
                )
            }
            Self::CircularArc {
                center,
                start,
                end,
                normal,
                clockwise,
            } => {
                let sign = arc_sign(*center, *start, *end, *normal, *clockwise)?;
                (
                    *center,
                    XYZ::ZERO,
                    Some((super::numeric::length(*start - *center), sign)),
                )
            }
            _ => {
                let parameter = self.nearest_parameter(point);
                if !is_finite(parameter) {
                    return Err(OffsetError::NumericRange);
                }
                let jet = self.jet(parameter);
                if !finite_point(jet.point) {
                    return Err(OffsetError::InvalidSample);
                }
                (jet.point, left(jet.first)?, None)
            }
        };
        let mut delta = point - result.0;
        delta.z = T::ZERO;
        if !finite_point(delta) {
            return Err(OffsetError::NumericRange);
        }
        let distance = if let Some((radius, sign)) = result.2 {
            -sign * (super::numeric::length(delta) - radius)
        } else {
            delta.dot(result.1)
        };
        if !is_finite(distance) {
            return Err(OffsetError::NumericRange);
        }
        Ok(distance)
    }
    fn check_offset_source(&self, distance: T) -> Result<(), OffsetError> {
        if !self.is_valid() {
            return Err(OffsetError::InvalidDomain);
        }
        if !is_finite(distance) {
            return Err(OffsetError::InvalidOptions);
        }
        Ok(())
    }
}

fn left<T: FloatScalar>(mut tangent: XYZ<T>) -> Result<XYZ<T>, OffsetError> {
    tangent.z = T::ZERO;
    if !finite_point(tangent) {
        return Err(OffsetError::NumericRange);
    }
    let tangent = tangent
        .try_normalize()
        .ok_or(OffsetError::InvalidDirection)?;
    normal_from_unit_tangent(OffsetDirection::CrossTangent(XYZ::Z), tangent)
}
fn arc_sign<T: FloatScalar>(
    center: XYZ<T>,
    start: XYZ<T>,
    end: XYZ<T>,
    normal: XYZ<T>,
    clockwise: bool,
) -> Result<T, OffsetError> {
    let sign = circular_sign(center, start, normal, clockwise)?;
    circular_sign(center, end, normal, clockwise)?;
    let ratio = super::numeric::length(end - center) / super::numeric::length(start - center);
    if !is_finite(ratio) || (ratio - T::ONE).abs() > T::from_f64(64.) * T::EPSILON {
        return Err(OffsetError::InvalidDomain);
    }
    Ok(sign)
}
fn circular_sign<T: FloatScalar>(
    center: XYZ<T>,
    rim: XYZ<T>,
    normal: XYZ<T>,
    clockwise: bool,
) -> Result<T, OffsetError> {
    if center.z != rim.z || normal.x != T::ZERO || normal.y != T::ZERO || normal.z == T::ZERO {
        return Err(OffsetError::UnsupportedRepresentation);
    }
    let radius = super::numeric::length(rim - center);
    if !is_finite(radius) || radius <= T::ZERO {
        return Err(OffsetError::NumericRange);
    }
    let sign = if normal.z > T::ZERO { T::ONE } else { -T::ONE };
    Ok(if clockwise { -sign } else { sign })
}
fn radial<T: FloatScalar>(center: XYZ<T>, rim: XYZ<T>, distance: T) -> Result<XYZ<T>, OffsetError> {
    let vector = rim - center;
    let radius = super::numeric::length(vector);
    let next = radius + distance;
    if !is_finite(next) {
        return Err(OffsetError::NumericRange);
    }
    if next <= T::ZERO {
        return Err(OffsetError::InvalidDomain);
    }
    if distance == T::ZERO {
        return Ok(rim);
    }
    if next == radius {
        return Err(OffsetError::NumericResolution);
    }
    let unit = vector
        .try_normalize()
        .ok_or(OffsetError::InvalidDirection)?;
    let point = center + unit * next;
    if !finite_point(point) {
        return Err(OffsetError::NumericRange);
    }
    if point == center {
        return Err(OffsetError::NumericResolution);
    }
    Ok(point)
}
