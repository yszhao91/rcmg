//! 约束优化 KKT 和 BFGS 线性代数适配。

use alloc::vec::Vec;
use rcmg_linalg::{
    DenseMatrix, DenseVector, LinearSolveOptions, LinearSolveReport, SaddlePointOptions,
    solve_linear_system, solve_saddle_point_system,
};

pub(super) struct LinearizedConstraint {
    pub(super) value: f64,
    pub(super) gradient: Vec<f64>,
}

pub(super) fn identity(size: usize) -> DenseMatrix {
    let mut matrix = DenseMatrix::zeros(size, size);
    for index in 0..size {
        matrix[(index, index)] = 1.0;
    }
    matrix
}

pub(super) fn solve_kkt(
    hessian: &DenseMatrix,
    gradient: &[f64],
    constraints: &[LinearizedConstraint],
    regularization: f64,
) -> Result<LinearSolveReport, ()> {
    let variables = gradient.len();
    let jacobian = if constraints.is_empty() {
        DenseMatrix::zeros(0, variables)
    } else {
        DenseMatrix::from_rows(
            &constraints
                .iter()
                .map(|constraint| constraint.gradient.clone())
                .collect::<Vec<_>>(),
        )
        .map_err(|_| ())?
    };
    let primal_rhs = gradient.iter().map(|value| -*value).collect::<Vec<_>>();
    let constraint_rhs = constraints
        .iter()
        .map(|constraint| -constraint.value)
        .collect::<Vec<_>>();
    solve_saddle_point_system(
        hessian,
        &jacobian,
        &primal_rhs,
        &constraint_rhs,
        SaddlePointOptions {
            primal_regularization: regularization,
            constraint_regularization: regularization,
            pivot_tolerance: regularization.max(1.0e-14),
        },
    )
    .map_err(|_| ())
}

pub(super) fn solve_hessian(
    hessian: &DenseMatrix,
    gradient: &[f64],
    regularization: f64,
) -> Result<LinearSolveReport, ()> {
    let mut matrix = hessian.clone();
    for index in 0..gradient.len() {
        matrix[(index, index)] += regularization;
    }
    let rhs = DenseVector::new(gradient.iter().map(|value| -*value).collect()).map_err(|_| ())?;
    solve_linear_system(
        &matrix,
        &rhs,
        LinearSolveOptions {
            pivot_tolerance: regularization.max(1.0e-14),
            diagonal_regularization: 0.0,
        },
    )
    .map_err(|_| ())
}

pub(super) fn bfgs_update(
    hessian: &mut DenseMatrix,
    step: &[f64],
    gradient_change: &[f64],
    regularization: f64,
) {
    let hessian_step = (0..step.len())
        .map(|row| {
            (0..step.len())
                .map(|column| hessian[(row, column)] * step[column])
                .sum::<f64>()
        })
        .collect::<Vec<_>>();
    let mut corrected_gradient_change = gradient_change.to_vec();
    let mut curvature = dot(step, &corrected_gradient_change);
    let model_curvature = dot(step, &hessian_step);
    if model_curvature <= regularization {
        for index in 0..step.len() {
            hessian[(index, index)] += regularization.max(1.0e-8);
        }
        return;
    }
    // Powell 阻尼保证割线曲率至少为当前模型曲率的 20%，避免很小的正曲率
    // 在 `y y^T / s^T y` 中放大舍入误差，同时保持标准 BFGS 的确定性。
    if curvature < 0.2 * model_curvature {
        let theta = 0.8 * model_curvature / (model_curvature - curvature);
        for (corrected, model_component) in corrected_gradient_change.iter_mut().zip(&hessian_step)
        {
            *corrected = theta * *corrected + (1.0 - theta) * model_component;
        }
        curvature = dot(step, &corrected_gradient_change);
    }
    if curvature <= regularization * norm(step).powi(2) {
        for index in 0..step.len() {
            hessian[(index, index)] += regularization.max(1.0e-8);
        }
        return;
    }
    for row in 0..step.len() {
        for column in 0..step.len() {
            hessian[(row, column)] +=
                corrected_gradient_change[row] * corrected_gradient_change[column] / curvature
                    - hessian_step[row] * hessian_step[column] / model_curvature;
        }
    }
}

pub(super) fn dot(first: &[f64], second: &[f64]) -> f64 {
    first.iter().zip(second).map(|(a, b)| a * b).sum()
}
pub(super) fn norm(values: &[f64]) -> f64 {
    dot(values, values).sqrt()
}
pub(super) fn infinity_norm(values: &[f64]) -> f64 {
    values.iter().map(|value| value.abs()).fold(0.0, f64::max)
}
