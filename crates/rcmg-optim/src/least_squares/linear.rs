//! 非线性最小二乘使用的轻量稠密线性代数。

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use rcmg_linalg::{
    DenseMatrix, DenseRankOptions, DenseVector, LinearSolveOptions, analyze_dense_rank,
    solve_linear_system,
};

pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(lhs, rhs)| lhs * rhs).sum()
}

pub(crate) fn norm(values: &[f64]) -> f64 {
    dot(values, values).sqrt()
}

pub(crate) fn gradient(jacobian: &[Vec<f64>], residual: &[f64]) -> Vec<f64> {
    let columns = jacobian.first().map_or(0, Vec::len);
    let mut result = vec![0.0; columns];
    for (row, value) in jacobian.iter().zip(residual) {
        for (column, coefficient) in row.iter().enumerate() {
            result[column] += coefficient * value;
        }
    }
    result
}

pub(crate) fn normal_matrix(jacobian: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let columns = jacobian.first().map_or(0, Vec::len);
    let mut result = vec![vec![0.0; columns]; columns];
    for row in jacobian {
        for i in 0..columns {
            for j in i..columns {
                result[i][j] += row[i] * row[j];
            }
        }
    }
    let mut i = 0;
    while i < columns {
        let mut j = 0;
        while j < i {
            result[i][j] = result[j][i];
            j += 1;
        }
        i += 1;
    }
    result
}

pub(crate) fn matrix_vector(matrix: &[Vec<f64>], vector: &[f64]) -> Vec<f64> {
    matrix.iter().map(|row| dot(row, vector)).collect()
}

pub(crate) fn solve(matrix: Vec<Vec<f64>>, rhs: Vec<f64>) -> Option<Vec<f64>> {
    let matrix = DenseMatrix::from_rows(&matrix).ok()?;
    let right_hand_side = DenseVector::new(rhs).ok()?;
    solve_linear_system(&matrix, &right_hand_side, LinearSolveOptions::default())
        .ok()
        .map(|report| report.solution.into_values())
}

pub(crate) fn regularize(matrix: &mut [Vec<f64>], amount: f64) {
    for (index, row) in matrix.iter_mut().enumerate() {
        row[index] += amount.max(0.0);
    }
}

pub(crate) fn clamp_norm(mut step: Vec<f64>, limit: f64) -> Vec<f64> {
    let length = norm(&step);
    if limit > 0.0 && length > limit {
        let scale = limit / length;
        for value in &mut step {
            *value *= scale;
        }
    }
    step
}

/// 兼容入口：数值秩算法及容差解释唯一归属 `rcmg-linalg`。
pub fn numerical_rank(matrix: &[Vec<f64>], relative_tolerance: f64) -> usize {
    analyze_dense_rank(
        matrix,
        DenseRankOptions {
            relative_tolerance: relative_tolerance.max(f64::EPSILON),
        },
    )
    .map_or(0, |report| report.rank)
}
