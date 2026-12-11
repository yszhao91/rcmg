//! 开放点列的恒半径圆角；组合原切圆与采样Owner，不构造实体滚边。
use super::{FilletError, constant_fillet, fit_tangent_distance};
use crate::scalar::is_finite;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 圆整开放折线的内部转角，返回包含原首尾端点的采样点列。
///
/// 坐标、`radius`与`chord_tolerance`使用相同长度单位（Xor中为m）。
/// 原点片仅借用，失败不修改原数据，也不将失败转换为空输出。
/// `max_output_points`计所有输出点；不是分配器总字节或运行时间上限。
/// 每个圆弧还受原`ConstantFillet`的采样硬上限约束。
///
/// 不隐式闭合或裁剪自交；首尾位置即使重合也保留两个端口，不圆整首尾连接。
/// 空点列在参数合法时返回合法空结果；不足三点只保留原点。
///
/// ```
/// # fn main() -> Result<(), Box<dyn std::error::Error>> {
/// use rcmg_core::XYZ;
/// use rcmg_curve::fillet_polyline;
/// let source=[XYZ::new(-1.0,0.0,0.0),XYZ::ZERO,XYZ::Y];
/// let rounded=fillet_polyline(&source,0.2,0.001,128)?;
/// assert_eq!(rounded.first(),source.first());
/// assert_eq!(rounded.last(),source.last());
/// # Ok(()) }
/// ```
pub fn fillet_polyline<T: FloatScalar>(
    points: &[XYZ<T>],
    radius: T,
    chord_tolerance: T,
    max_output_points: usize,
) -> Result<Vec<XYZ<T>>, FilletError> {
    if !is_finite(radius) || radius <= T::ZERO {
        return Err(FilletError::InvalidRadius);
    }
    if !is_finite(chord_tolerance) || chord_tolerance <= T::ZERO {
        return Err(FilletError::InvalidSampling);
    }
    if points.len() > max_output_points {
        return Err(FilletError::SampleBudget);
    }
    if points
        .iter()
        .any(|p| ![p.x, p.y, p.z].into_iter().all(is_finite))
    {
        return Err(FilletError::InvalidGeometry);
    }
    let mut result = Vec::new();
    result
        .try_reserve_exact(points.len())
        .map_err(|_| FilletError::Allocation)?;
    if points.len() < 3 {
        result.extend_from_slice(points);
        return Ok(result);
    }
    result.push(points[0]);
    let mut previous_distance = T::ZERO;
    for corner in points.windows(3) {
        if let Some(fillet) = constant_fillet(corner[0], corner[1], corner[2], radius)? {
            fit_tangent_distance(
                previous_distance + fillet.tangent_distance,
                (corner[1] - corner[0]).length(),
            )?;
            // 每弧包含两个切点，且必须预留整个点列的原末端点。
            let available = max_output_points
                .saturating_sub(result.len())
                .saturating_sub(1);
            if available < 2 {
                return Err(FilletError::SampleBudget);
            }
            let samples = fillet.sample_with_tolerance(chord_tolerance, available - 1)?;
            result
                .try_reserve_exact(samples.len())
                .map_err(|_| FilletError::Allocation)?;
            result.extend(samples);
            previous_distance = fillet.tangent_distance;
        } else {
            if result.len() >= max_output_points - 1 {
                return Err(FilletError::SampleBudget);
            }
            result
                .try_reserve_exact(1)
                .map_err(|_| FilletError::Allocation)?;
            result.push(corner[1]);
            previous_distance = T::ZERO;
        }
    }
    result
        .try_reserve_exact(1)
        .map_err(|_| FilletError::Allocation)?;
    result.push(points[points.len() - 1]);
    Ok(result)
}
