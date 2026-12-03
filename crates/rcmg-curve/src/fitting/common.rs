//! 输入准入、尺度归一化与对真实曲线的残差验收。
use super::{FitError, FitResult, basis::uniform_knots};
use crate::{NurbsCurve, scalar::is_finite};
use alloc::{vec, vec::Vec};
use rcmg_core::{
    FloatScalar, XYZ,
    reduction::{norm, sum},
};

pub(super) struct Samples<T: FloatScalar> {
    pub points: Vec<XYZ<T>>,
    pub parameters: Vec<T>,
    origin: XYZ<T>,
    scale: T,
}

/// 当前FloatScalar的f32/f64精度；只用于拟合的主元和插值舍入预算。
pub(super) fn roundoff<T: FloatScalar>() -> T {
    let single = T::from_f32(f32::EPSILON);
    if T::one() + single / T::from_f32(2.0) == T::one() {
        single
    } else {
        T::from_f32(f64::EPSILON as f32)
    }
}

/// 稠密算法的尺寸检查；内存O(samples*controls+controls²)，求解O(controls³)。
pub(super) fn check_size<T: FloatScalar>(
    samples: usize,
    controls: usize,
    degree: usize,
) -> Result<(), FitError<T>> {
    let entries = samples
        .checked_mul(controls)
        .and_then(|size| {
            controls
                .checked_mul(controls)
                .and_then(|gram| size.checked_add(gram))
        })
        .and_then(|size| size.checked_mul(core::mem::size_of::<T>()));
    if entries.is_none_or(|bytes| bytes > isize::MAX as usize)
        || controls
            .checked_add(degree)
            .and_then(|n| n.checked_add(1))
            .is_none()
    {
        return Err(FitError::SizeOverflow);
    }
    Ok(())
}

fn finite_point<T: FloatScalar>(point: XYZ<T>) -> bool {
    is_finite(point.x) && is_finite(point.y) && is_finite(point.z)
}

pub(super) fn prepare<T: FloatScalar>(
    points: &[XYZ<T>],
    degree: usize,
) -> Result<Samples<T>, FitError<T>> {
    if points.len() < 2 {
        return Err(FitError::InsufficientPoints);
    }
    if degree == 0 || degree >= points.len() {
        return Err(FitError::InvalidDegree);
    }
    if points.iter().any(|&point| !finite_point(point)) {
        return Err(FitError::NonFiniteInput);
    }
    // 求解在局部无量纲坐标内进行，避免世界坐标/微小模型造成右端项溢出或下溢。
    let origin = points[0];
    let mut local: Vec<_> = points.iter().map(|&point| point - origin).collect();
    if local.iter().any(|&point| !finite_point(point)) {
        return Err(FitError::NumericalRange);
    }
    let scale = local.iter().fold(T::zero(), |scale, point| {
        scale
            .max(point.x.abs())
            .max(point.y.abs())
            .max(point.z.abs())
    });
    if scale == T::zero() {
        return Err(FitError::DegenerateParameterization);
    }
    for point in &mut local {
        *point /= scale;
    }
    let lengths: Vec<_> = local
        .windows(2)
        .map(|pair| {
            let difference = pair[1] - pair[0];
            norm([difference.x, difference.y, difference.z].into_iter())
        })
        .collect();
    let total = sum(lengths.iter().copied());
    if !is_finite(total) {
        return Err(FitError::NumericalRange);
    }
    let mut parameters = vec![T::zero(); points.len()];
    let mut accumulated = T::zero();
    for (index, &length) in lengths.iter().enumerate() {
        accumulated = accumulated + length / total;
        let parameter = if index + 2 == points.len() {
            T::one()
        } else {
            accumulated
        };
        if length == T::zero() || parameter <= parameters[index] || parameter > T::one() {
            return Err(FitError::DegenerateParameterization);
        }
        parameters[index + 1] = parameter;
    }
    Ok(Samples {
        points: local,
        parameters,
        origin,
        scale,
    })
}

pub(super) fn finish<T: FloatScalar>(
    input: &[XYZ<T>],
    samples: &Samples<T>,
    normalized_controls: Vec<XYZ<T>>,
    degree: usize,
    knots: Option<Vec<T>>,
    fixed_endpoints: bool,
) -> Result<FitResult<T>, FitError<T>> {
    let mut controls: Vec<_> = normalized_controls
        .into_iter()
        .map(|point| point * samples.scale + samples.origin)
        .collect();
    if fixed_endpoints {
        // 坐标还原可能发生消减（如1e20 + (-1e20)丢掉原端点1）。
        // 插值/固定端点拟合必须保留原值，再核验实际曲线；自由逼近不应用此约束。
        controls[0] = input[0];
        let last = controls.len() - 1;
        controls[last] = input[input.len() - 1];
    }
    if controls.iter().any(|&point| !finite_point(point)) {
        return Err(FitError::NumericalRange);
    }
    // 走消费者实际使用的曲线求值，不用线性系统的递推残差替代几何残差。
    let evaluation_knots = knots
        .clone()
        .unwrap_or_else(|| uniform_knots(controls.len(), degree));
    let curve = NurbsCurve::uniform(controls.clone(), evaluation_knots, degree);
    let mut residuals = Vec::with_capacity(input.len());
    let mut maximum = T::zero();
    for (&point, &parameter) in input.iter().zip(&samples.parameters) {
        let difference = curve.evaluate(parameter) - point;
        let residual = norm([difference.x, difference.y, difference.z].into_iter());
        if !is_finite(residual) {
            return Err(FitError::NumericalRange);
        }
        maximum = maximum.max(residual);
        residuals.push(residual);
    }
    // 先除sqrt(n)再取范数，避免可表示RMS的中间总范数溢出。
    let divisor = T::from_f32(input.len() as f32).sqrt();
    let rms = norm(residuals.iter().map(|&value| value / divisor));
    if !is_finite(rms) {
        return Err(FitError::NumericalRange);
    }
    Ok(FitResult {
        control_points: controls,
        knots,
        weights: None,
        error: rms,
        max_error: maximum,
    })
}

pub(super) fn enforce_tolerance<T: FloatScalar>(
    result: FitResult<T>,
    tolerance: T,
) -> Result<FitResult<T>, FitError<T>> {
    if result.max_error > tolerance {
        return Err(FitError::ToleranceNotMet {
            tolerance,
            rms_error: result.error,
            max_error: result.max_error,
        });
    }
    Ok(result)
}
