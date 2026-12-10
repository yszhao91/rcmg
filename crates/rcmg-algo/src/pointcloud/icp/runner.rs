//! 唯一点到点ICP执行体：准备索引复用、原SVD更新和公开精度RMS复核。
use super::super::{PointCloudError, numerics};
use super::{ICPOptions, ICPReport, ICPResult, ICPTermination, IcpTarget, fit, pairing, transform};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, Mat4, XYZ};

/// 在已准备目标上执行局部点到点ICP；T支持原生f32/f64，不先缩成f32。
///
/// 目标可跨调用复用，所有来源点保持只读。None初值对齐质心，Some严格使用提供矩阵；
/// 对应过滤后的RMS必须与matched_points/source_points一起解释。不是全局配准认证。
pub fn icp<T: FloatScalar + Into<f64>>(
    source: &[XYZ<T>],
    target: &IcpTarget,
    options: ICPOptions<T>,
) -> Result<ICPReport<T>, PointCloudError> {
    let tolerance = options.tolerance_m.into();
    let gate = options.maximum_correspondence_distance_m.map(Into::into);
    if options.maximum_iterations == 0
        || !tolerance.is_finite()
        || tolerance <= 0.
        || gate.is_some_and(|x: f64| !x.is_finite() || x < 0.)
    {
        return Err(PointCloudError::InvalidOptions);
    }
    if source.len() > options.maximum_points || target.point_count() > options.maximum_points {
        return Err(PointCloudError::CapacityExceeded);
    }
    if source.len() < 3 {
        return Err(PointCloudError::InsufficientPoints);
    }
    if source
        .iter()
        .copied()
        .map(numerics::promote)
        .any(|p| !numerics::finite(p))
    {
        return Err(PointCloudError::NonFiniteInput);
    }
    let source: Vec<_> = source.iter().copied().map(numerics::promote).collect();
    let (center, _) = numerics::frame(&source)?;
    let initial = if let Some(initial) = options.initial_transform {
        let matrix = transform::promote(initial);
        transform::validate_rigid(&matrix, T::EPSILON.into())?;
        matrix
    } else {
        Mat4::from_translation(target.center - center)
    };
    let mut public = transform::cast_output::<T>(initial)?;
    let mut current = transform::promote(public);
    let mut pairs = pairing::find_correspondences(&source, target, &current, gate)?;
    pairing::ensure_fit(&pairs)?;
    let mut previous = pairing::compute_error(&pairs)?;
    for iteration in 1..=options.maximum_iterations {
        let delta = fit::compute_transform(&pairs)?;
        // 先通过秩检查，再确认已满足阈值；避免精确初值被无必要的舍入更新破坏。
        if previous <= tolerance {
            return finish(
                public,
                previous,
                iteration,
                pairs.len(),
                source.len(),
                ICPTermination::Converged,
            );
        }
        let proposed = transform::cast_output::<T>(delta * current)?;
        let working = transform::promote(proposed);
        let next_pairs = pairing::find_correspondences(&source, target, &working, gate)?;
        pairing::ensure_fit(&next_pairs)?;
        let error = pairing::compute_error(&next_pairs)?;
        // f32量化可能逆转下降；保留已测量的最佳候选，不能将停滞称为收敛。
        if error > previous {
            return finish(
                public,
                previous,
                iteration,
                pairs.len(),
                source.len(),
                ICPTermination::Stationary,
            );
        }
        current = working;
        public = proposed;
        let termination = if error <= tolerance {
            Some(ICPTermination::Converged)
        } else if iteration == options.maximum_iterations {
            Some(ICPTermination::IterationLimit)
        } else if previous - error <= tolerance {
            Some(ICPTermination::Stationary)
        } else {
            None
        };
        if let Some(termination) = termination {
            return finish(
                public,
                error,
                iteration,
                next_pairs.len(),
                source.len(),
                termination,
            );
        }
        pairs = next_pairs;
        previous = error;
    }
    unreachable!("正更新额度已经校验且末轮必然返回")
}

fn finish<T: FloatScalar + Into<f64>>(
    matrix: Mat4<T>,
    error: f64,
    iterations: usize,
    matched: usize,
    source: usize,
    termination: ICPTermination,
) -> Result<ICPReport<T>, PointCloudError> {
    let public_error = T::from_f64(error);
    if !Into::<f64>::into(public_error).is_finite() {
        return Err(PointCloudError::NumericalFailure);
    }
    Ok(ICPReport {
        result: ICPResult {
            transform: matrix,
            error: public_error,
            iterations,
        },
        termination,
        matched_points: matched,
        source_points: source,
    })
}
