//! 只装配局部几何方程；消元唯一复用 Linalg 带主元求解器。
use super::IntersectionError as Error;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

pub(super) fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::one() / T::zero()
}
pub(super) fn vector<T: FloatScalar>(v: XYZ<T>) -> bool {
    finite(v.x) && finite(v.y) && finite(v.z)
}
pub(super) fn valid_range<T: FloatScalar>((a, b): (T, T)) -> bool {
    finite(a) && finite(b) && finite(b - a) && a < b
}
pub(super) fn inside<T: FloatScalar>(x: T, (a, b): (T, T)) -> bool {
    finite(x) && x >= a && x <= b
}
pub(super) fn tolerance<T: FloatScalar>(value: T, iterations: usize) -> Result<(), Error> {
    if finite(value) && value > T::zero() && iterations > 0 {
        Ok(())
    } else {
        Err(Error::InvalidInput)
    }
}
pub(super) fn norm<T: FloatScalar>(v: XYZ<T>) -> Result<T, Error> {
    let scale = v.x.abs().max(v.y.abs()).max(v.z.abs());
    if !vector(v) {
        return Err(Error::NonFinite);
    }
    if scale == T::zero() {
        return Ok(scale);
    }
    let length = (v / scale).length() * scale;
    if finite(length) {
        Ok(length)
    } else {
        Err(Error::NonFinite)
    }
}

/// 每列按导数尺度归一化，防止参数换单位改变 LU 的绝对主元准入。
pub(super) fn solve<T: FloatScalar>(mut rows: Vec<Vec<T>>, rhs: &[T]) -> Result<Vec<T>, Error> {
    let n = rhs.len();
    let mut scales = Vec::with_capacity(n);
    for col in 0..n {
        let scale = rows.iter().fold(T::zero(), |a, r| a.max(r[col].abs()));
        if !finite(scale) {
            return Err(Error::NonFinite);
        }
        if scale == T::zero() {
            return Err(Error::SingularJacobian);
        }
        for row in &mut rows {
            row[col] = row[col] / scale;
        }
        scales.push(scale);
    }
    let report = rcmg_linalg::solve_generic_linear_system(&rows, rhs, T::from_f32(1.0e-10))
        .map_err(|e| match e {
            rcmg_linalg::GenericLinearSolveError::NonFiniteInput => Error::NonFinite,
            _ => Error::SingularJacobian,
        })?;
    let result: Vec<_> = report
        .solution
        .into_iter()
        .zip(scales)
        .map(|(x, s)| x / s)
        .collect();
    if result.iter().all(|x| finite(*x)) {
        Ok(result)
    } else {
        Err(Error::NonFinite)
    }
}
pub(super) fn columns<T: FloatScalar>(values: &[XYZ<T>]) -> Vec<Vec<T>> {
    (0..3)
        .map(|i| values.iter().map(|p| p[i]).collect())
        .collect()
}

/// 默认差分先选局部窗口；原生大偏移使窗口不可表示时有限扩张，始终留在域内。
/// 这不构成导数截断误差证书；已有解析微分的适配应继续覆盖默认实现。
pub(super) fn difference_interval<T: FloatScalar>(value: T, range: (T, T)) -> (T, T) {
    let width = range.1 - range.0;
    let mut h = width * T::from_f32(1e-3);
    if h == T::zero() {
        h = width;
    }
    for _ in 0..12 {
        let a = (value - h).max(range.0);
        let b = (value + h).min(range.1);
        if a < b {
            return (a, b);
        }
        h = (h * T::from_f32(2.0)).min(width);
    }
    range
}
