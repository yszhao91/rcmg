//! 偏移方向公式的唯一状态求值；范数复用Core。
use super::{OffsetDirection, OffsetError};
use crate::{operations::Curve, scalar::is_finite};
use rcmg_core::{FloatScalar, XYZ, reduction::norm};

pub(super) fn finite_point<T: FloatScalar>(p: XYZ<T>) -> bool {
    [p.x, p.y, p.z].into_iter().all(is_finite)
}
pub(super) fn unit<T: FloatScalar>(v: XYZ<T>) -> Result<XYZ<T>, OffsetError> {
    if !finite_point(v) {
        return Err(OffsetError::InvalidDirection);
    }
    // 方向只关心比例；先消除输入尺度，避免真实范数超过T::MAX而误拒绝有限方向。
    let scale = v.x.abs().max(v.y.abs()).max(v.z.abs());
    if scale == T::ZERO {
        return Err(OffsetError::InvalidDirection);
    }
    let v = v / scale;
    Ok(v / norm([v.x, v.y, v.z].into_iter()))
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
    let normal = match direction {
        OffsetDirection::CrossTangent(normal) => unit(normal.cross(tangent))?,
        OffsetDirection::ProjectedReference(reference) => {
            unit(tangent.cross(reference).cross(tangent))?
        }
    };
    let result = point + normal * distance;
    if !finite_point(result) {
        return Err(OffsetError::NumericRange);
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
