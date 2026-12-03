use super::OffsetCurve;
use crate::{
    fillet::{FilletError, constant_fillet, fit_tangent_distance},
    scalar::is_finite,
};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 旧离散入口；非法半径、超界、邻角重叠或不足采样预算返回空点集。
/// 需要明确失败原因时使用 `fillet_offset_checked`。
pub fn fillet_offset<T: FloatScalar>(
    curve: &OffsetCurve<T>,
    radius: T,
    tolerance: T,
) -> Vec<XYZ<T>> {
    fillet_offset_checked(curve, radius, tolerance).unwrap_or_default()
}

/// 对开放折线的每个转角添加真实切圆弧；长度容差与坐标同单位。
///
/// 相邻圆角不得在同一条边上重叠。单角上限65,536段；不执行全局
/// 自交裁剪，也不把偏移点列当作闭合材料域。首尾端点保持不变。
pub fn fillet_offset_checked<T: FloatScalar>(
    curve: &OffsetCurve<T>,
    radius: T,
    tolerance: T,
) -> Result<Vec<XYZ<T>>, FilletError> {
    if !is_finite(radius) || radius <= T::zero() {
        return Err(FilletError::InvalidRadius);
    }
    if !is_finite(tolerance) || tolerance <= T::zero() {
        return Err(FilletError::InvalidSampling);
    }
    let points = &curve.points;
    if points
        .iter()
        .any(|p| ![p.x, p.y, p.z].into_iter().all(is_finite))
    {
        return Err(FilletError::InvalidGeometry);
    }
    let mut result = Vec::new();
    result
        .try_reserve(points.len())
        .map_err(|_| FilletError::Allocation)?;
    if points.len() < 3 {
        result.extend_from_slice(points);
        return Ok(result);
    }
    result.push(points[0]);
    let mut previous_distance = T::zero();
    for corner in points.windows(3) {
        if let Some(fillet) = constant_fillet(corner[0], corner[1], corner[2], radius)? {
            fit_tangent_distance(
                previous_distance + fillet.tangent_distance,
                (corner[1] - corner[0]).length(),
            )?;
            let samples = fillet.sample_with_tolerance(tolerance, 65_536)?;
            result
                .try_reserve(samples.len() + 1)
                .map_err(|_| FilletError::Allocation)?;
            result.extend(samples);
            previous_distance = fillet.tangent_distance;
        } else {
            result.try_reserve(2).map_err(|_| FilletError::Allocation)?;
            result.push(corner[1]);
            previous_distance = T::zero();
        }
    }
    result.push(points[points.len() - 1]);
    Ok(result)
}
