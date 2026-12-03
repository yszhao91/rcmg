//! 指定次数的全局弦长插值。
use super::{FitError, FitResult, basis, common, solve};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 对有序点集作弦长参数插值，保持请求次数。
///
/// 要求至少两个有限点，1 <= degree < points.len()，弦长参数严格递增。
/// 当点数等于degree+1时返回Bezier表示，否则返回使用平均节点的B样条。
/// 返回前回算真实曲线残差；超过64*n个标量舍入单位的坐标尺度预算则明确失败。
/// 稠密存储O(n²)，求解O(n³)；不静默降阶、不抹掉欠秩错误。
pub fn fit_interpolation<T: FloatScalar>(
    points: &[XYZ<T>],
    degree: usize,
) -> Result<FitResult<T>, FitError<T>> {
    let samples = common::prepare(points, degree)?;
    common::check_size::<T>(points.len(), points.len(), degree)?;
    let knots = basis::interpolation_knots(&samples.parameters, degree);
    let matrix: Vec<_> = samples
        .parameters
        .iter()
        .map(|&t| basis::row(&knots, degree, points.len(), t))
        .collect();
    let controls = solve::vectors(&matrix, &samples.points)?;
    let stored_knots = (points.len() > degree + 1).then_some(knots);
    let result = common::finish(points, &samples, controls, degree, stored_knots, true)?;
    let scale = points.iter().fold(T::zero(), |scale, point| {
        scale
            .max(point.x.abs())
            .max(point.y.abs())
            .max(point.z.abs())
    });
    let relative_budget =
        common::roundoff::<T>() * T::from_f32(64.0) * T::from_f32(points.len() as f32);
    common::enforce_tolerance(result, scale * relative_budget)
}
