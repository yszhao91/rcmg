//! 拟合到已有线性求解器的最小数据适配，不维护第二套消元算法。
use super::{FitError, common::roundoff};
use crate::scalar::is_finite;
use alloc::{vec, vec::Vec};
use rcmg_core::{FloatScalar, XYZ, reduction::sum};
use rcmg_linalg::solve_generic_linear_system;

pub(super) fn vectors<T: FloatScalar>(
    matrix: &[Vec<T>],
    rhs: &[XYZ<T>],
) -> Result<Vec<XYZ<T>>, FitError<T>> {
    let scale = matrix
        .iter()
        .flatten()
        .fold(T::zero(), |a, &b| a.max(b.abs()));
    let tolerance = scale.max(T::one()) * roundoff::<T>() * T::from_f32(matrix.len() as f32);
    let solve = |axis: fn(&XYZ<T>) -> T| -> Result<Vec<T>, FitError<T>> {
        let values: Vec<_> = rhs.iter().map(axis).collect();
        let report = solve_generic_linear_system(matrix, &values, tolerance)
            .map_err(FitError::LinearSolve)?;
        if report.solution.iter().any(|&value| !is_finite(value)) {
            return Err(FitError::NumericalRange);
        }
        Ok(report.solution)
    };
    let x = solve(|point| point.x)?;
    let y = solve(|point| point.y)?;
    let z = solve(|point| point.z)?;
    Ok(x.into_iter()
        .zip(y)
        .zip(z)
        .map(|((x, y), z)| XYZ::new(x, y, z))
        .collect())
}

/// 固定设计矩阵只构造并求解一次正规方程；欠秩保留原求解错误。
pub(super) fn least_squares<T: FloatScalar>(
    rows: &[Vec<T>],
    values: &[XYZ<T>],
) -> Result<Vec<XYZ<T>>, FitError<T>> {
    let count = rows[0].len();
    let mut gram = vec![vec![T::zero(); count]; count];
    let mut rhs = vec![XYZ::new(T::zero(), T::zero(), T::zero()); count];
    for column in 0..count {
        for other in 0..=column {
            let coefficient = sum(rows.iter().map(|row| row[column] * row[other]));
            gram[column][other] = coefficient;
            gram[other][column] = coefficient;
        }
        rhs[column] = XYZ::new(
            sum(rows
                .iter()
                .zip(values)
                .map(|(row, point)| row[column] * point.x)),
            sum(rows
                .iter()
                .zip(values)
                .map(|(row, point)| row[column] * point.y)),
            sum(rows
                .iter()
                .zip(values)
                .map(|(row, point)| row[column] * point.z)),
        );
    }
    vectors(&gram, &rhs)
}
