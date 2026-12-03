//! 稳定缩放、范数和 Jacobi 旋转，两类谱问题共用。
use super::SpectralError;
use crate::finite::is_finite;
use rcmg_core::FloatScalar;
pub(super) use rcmg_core::reduction::{norm, sum};

pub(super) fn prepare<T: FloatScalar>(
    a: &mut [T],
    sweeps: usize,
    tolerance: T,
) -> Result<(T, T, T), SpectralError> {
    if sweeps == 0 || !is_finite(tolerance) || tolerance <= T::zero() || tolerance >= T::one() {
        return Err(SpectralError::InvalidOptions);
    }
    if a.iter().any(|&v| !is_finite(v)) {
        return Err(SpectralError::NonFiniteInput);
    }
    let two = T::from_f32(2.0);
    let mut epsilon = T::one();
    for _ in 0..256 {
        let half = epsilon / two;
        if T::one() + half == T::one() {
            break;
        }
        epsilon = half;
    }
    let effective = tolerance.max(epsilon * T::from_f32(8.0));
    let scale = a.iter().fold(T::zero(), |m, &v| m.max(v.abs()));
    if scale > T::zero() {
        for value in a {
            let scaled = *value / scale;
            if *value != T::zero() && scaled == T::zero() {
                return Err(SpectralError::NumericalRange);
            }
            *value = scaled;
        }
    }
    Ok((scale, effective, epsilon))
}

pub(super) fn identity<T: FloatScalar>(v: &mut [T], size: usize) {
    v.fill(T::zero());
    for i in 0..size {
        v[i * size + i] = T::one();
    }
}

/// 输入已按两列/对称块最大尺度归一；避免tau平方及同对角特判错误。
pub(super) fn rotation<T: FloatScalar>(alpha: T, beta: T, gamma: T) -> (T, T) {
    let delta = (beta - alpha) / T::from_f32(2.0);
    let tangent = if delta == T::zero() {
        T::one()
    } else {
        let scale = delta.abs().max(gamma.abs());
        let x = delta / scale;
        let y = gamma / scale;
        let hypot = scale * (x * x + y * y).sqrt();
        let signed_hypot = if delta < T::zero() {
            T::zero() - hypot
        } else {
            hypot
        };
        gamma / (delta + signed_hypot)
    };
    let cosine = T::one() / (T::one() + tangent * tangent).sqrt();
    (cosine, cosine * tangent)
}

pub(super) fn rotate_columns<T: FloatScalar>(
    a: &mut [T],
    columns: usize,
    first: usize,
    second: usize,
    c: T,
    s: T,
) {
    for row in a.chunks_exact_mut(columns) {
        let left = row[first];
        let right = row[second];
        row[first] = c * left - s * right;
        row[second] = s * left + c * right;
    }
}
