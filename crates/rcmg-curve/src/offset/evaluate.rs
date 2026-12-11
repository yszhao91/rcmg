//! 偏移方向公式的唯一状态求值；范数复用Core。
use super::{OffsetDirection, OffsetError};
use crate::{operations::Curve, scalar::is_finite};
use rcmg_core::{FloatScalar, XYZ};

pub(super) fn finite_point<T: FloatScalar>(p: XYZ<T>) -> bool {
    [p.x, p.y, p.z].into_iter().all(is_finite)
}
pub(super) fn unit<T: FloatScalar>(v: XYZ<T>) -> Result<XYZ<T>, OffsetError> {
    v.try_normalize().ok_or(OffsetError::InvalidDirection)
}
pub(super) fn sample<T: FloatScalar>(
    curve: &(impl Curve<T> + ?Sized),
    distance: &mut impl FnMut(T) -> T,
    direction: OffsetDirection<T>,
    parameter: T,
) -> Result<XYZ<T>, OffsetError> {
    let point = curve.evaluate(parameter);
    let distance = distance(parameter);
    if !finite_point(point) || !is_finite(distance) {
        return Err(OffsetError::InvalidSample);
    }
    // 零位移不需要法向，平行参考方向不会凭空制造NaN。
    if distance == T::ZERO {
        return Ok(point);
    }
    let tangent = curve.tangent(parameter);
    if !finite_point(tangent) {
        return Err(OffsetError::InvalidSample);
    }
    let tangent = unit(tangent).map_err(|_| OffsetError::InvalidSample)?;
    let normal = normal_from_unit_tangent(direction, tangent)?;
    let result = point + normal * distance;
    if !finite_point(result) {
        return Err(OffsetError::NumericRange);
    }
    if result == point {
        return Err(OffsetError::NumericResolution);
    }
    Ok(result)
}

// 保留原生域端点与方向，差值溢出时才改用等价加权形式。
pub(super) fn interpolate<T: FloatScalar>(a: T, b: T, ratio: T) -> T {
    if ratio == T::ZERO {
        return a;
    }
    if ratio == T::ONE {
        return b;
    }
    let span = b - a;
    if is_finite(span) {
        a + span * ratio
    } else {
        a * (T::ONE - ratio) + b * ratio
    }
}
pub(super) fn midpoint<T: FloatScalar>(a: T, b: T) -> Result<T, OffsetError> {
    let m = interpolate(a, b, T::from_f64(0.5));
    if !is_finite(m) || m <= a.min(b) || m >= a.max(b) {
        Err(OffsetError::NumericResolution)
    } else {
        Ok(m)
    }
}

/// 内部已检查的参考方向；数据仍用原枚举，不另造一套方向DTO。
pub(super) fn prepare_direction<T: FloatScalar>(
    direction: OffsetDirection<T>,
) -> Result<OffsetDirection<T>, OffsetError> {
    match direction {
        OffsetDirection::CrossTangent(v) => Ok(OffsetDirection::CrossTangent(unit(v)?)),
        OffsetDirection::ProjectedReference(v) => Ok(OffsetDirection::ProjectedReference(unit(v)?)),
    }
}
/// 两个偏移消费者共用同一法向公式；参数已在各自边界检查并单位化。
pub(super) fn normal_from_unit_tangent<T: FloatScalar>(
    direction: OffsetDirection<T>,
    tangent: XYZ<T>,
) -> Result<XYZ<T>, OffsetError> {
    match direction {
        OffsetDirection::CrossTangent(reference) => unit(reference.cross(tangent)),
        OffsetDirection::ProjectedReference(reference) => {
            unit(tangent.cross(reference).cross(tangent))
        }
    }
}
