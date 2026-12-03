//! ICP 局部更新及终止报告；所有返回残差都对公开返回矩阵重新测量。
extern crate alloc;
use super::super::{PointCloudError, numerics};
use super::{ICPReport, ICPResult, ICPTermination, fit, pairing, transform};
use alloc::vec::Vec;
use rcmg_core::{Mat4, XYZ};

/// 局部点到点 ICP，保留原结果结构；先对齐质心，再迭代最近对应。
///
/// 不保证大旋转、非重叠或任意初值的全局收敛。`error` 对应返回矩阵。
/// # Panics
/// 非有限、点数不足、欠约束或数值分解失败时明确失败；可恢复调用请用
/// [`try_icp`]，其报告还能区分收敛与更新额度耗尽。
pub fn icp(
    source: &[XYZ<f32>],
    target: &[XYZ<f32>],
    max_iterations: usize,
    tolerance: f32,
) -> ICPResult {
    try_icp(source, target, max_iterations, tolerance)
        .expect("点云 ICP 配准失败；可失败输入请使用 try_icp")
        .result
}

/// 带明确错误与终止原因的局部 ICP。容差为 RMS 及相邻 RMS 变化的空间单位。
pub fn try_icp(
    source: &[XYZ<f32>],
    target: &[XYZ<f32>],
    max_iterations: usize,
    tolerance: f32,
) -> Result<ICPReport, PointCloudError> {
    if max_iterations == 0 || !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(PointCloudError::InvalidOptions);
    }
    let source: Vec<_> = source.iter().copied().map(numerics::promote).collect();
    let target: Vec<_> = target.iter().copied().map(numerics::promote).collect();
    let (source_center, _) = numerics::frame(&source)?;
    let (target_center, _) = numerics::frame(&target)?;
    let mut current = Mat4::from_translation(target_center - source_center);
    let mut previous = residual(&source, &target, current);
    for iteration in 1..=max_iterations {
        let moved: Vec<_> = source
            .iter()
            .map(|&p| transform::transform_point(&current, p))
            .collect();
        let pairs = pairing::find_correspondences(&moved, &target);
        let delta = fit::compute_transform(&pairs)?;
        current = delta * current;
        let public_transform = transform::narrow(current)?;
        // 公开合同是 f32 矩阵，因此不能拿尚未量化的内部矩阵误差冒充返回误差。
        current = transform::promote(public_transform);
        let error = residual(&source, &target, current);
        if !error.is_finite() || !(error as f32).is_finite() {
            return Err(PointCloudError::NumericalFailure);
        }
        let converged =
            error <= f64::from(tolerance) || (previous - error).abs() <= f64::from(tolerance);
        if converged || iteration == max_iterations {
            return Ok(ICPReport {
                result: ICPResult {
                    transform: public_transform,
                    error: error as f32,
                    iterations: iteration,
                },
                termination: if converged {
                    ICPTermination::Converged
                } else {
                    ICPTermination::IterationLimit
                },
            });
        }
        previous = error;
    }
    unreachable!("零迭代额度已拒绝")
}

fn residual(source: &[XYZ<f64>], target: &[XYZ<f64>], transform: Mat4<f64>) -> f64 {
    let moved: Vec<_> = source
        .iter()
        .map(|&p| transform::transform_point(&transform, p))
        .collect();
    pairing::compute_error(&pairing::find_correspondences(&moved, target))
}
