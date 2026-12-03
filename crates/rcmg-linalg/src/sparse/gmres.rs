//! 一般线性算子的重启 GMRES 求解器。

use super::iterative::{checked_norm, target_norm};
use alloc::vec::Vec;

use super::{
    IterativeAlgorithm, IterativeSolveOptions, IterativeSolveReport, IterativeTermination,
    LinearOperator, Preconditioner,
};
use crate::{DenseVector, LinearAlgebraError};

/// 使用左预条件重启 GMRES 求解一般方阵系统。
pub fn solve_gmres<A: LinearOperator, P: Preconditioner + ?Sized>(
    operator: &A,
    right_hand_side: &DenseVector,
    initial_guess: Option<&DenseVector>,
    preconditioner: &P,
    restart_length: usize,
    options: IterativeSolveOptions,
) -> Result<IterativeSolveReport, LinearAlgebraError> {
    validate(
        operator,
        right_hand_side,
        initial_guess,
        restart_length,
        options,
    )?;
    let mut solution = initial_guess
        .cloned()
        .unwrap_or(DenseVector::new(alloc::vec![0.0; operator.columns()])?);
    let initial_residual = residual(operator, right_hand_side, &solution)?;
    let initial_norm = checked_norm(&initial_residual)?;
    let target = target_norm(right_hand_side, options)?;
    if initial_norm <= target {
        return report(
            solution,
            0,
            initial_norm,
            initial_norm,
            IterativeTermination::Converged,
        );
    }
    let mut iterations = 0;
    loop {
        let true_residual = residual(operator, right_hand_side, &solution)?;
        let conditioned = preconditioner.apply(&true_residual)?;
        let beta = checked_norm(&conditioned)?;
        if beta <= options.breakdown_tolerance {
            return report(
                solution,
                iterations,
                initial_norm,
                true_residual.norm(),
                IterativeTermination::Breakdown,
            );
        }
        let cycle = restart_length.min(options.maximum_iterations - iterations);
        let mut basis = Vec::with_capacity(cycle + 1);
        basis.push(scale(&conditioned, 1.0 / beta)?);
        let mut hessenberg = alloc::vec![alloc::vec![0.0; cycle]; cycle + 1];
        let mut cosines = alloc::vec![0.0; cycle];
        let mut sines = alloc::vec![0.0; cycle];
        let mut projected = alloc::vec![0.0; cycle + 1];
        projected[0] = beta;
        let mut used = 0;
        let mut arnoldi_breakdown = false;
        for column in 0..cycle {
            let applied = operator.apply(&basis[column])?;
            let mut candidate = preconditioner.apply(&applied)?;
            for row in 0..=column {
                hessenberg[row][column] = dot(&basis[row], &candidate);
                axpy(&mut candidate, -hessenberg[row][column], &basis[row]);
            }
            hessenberg[column + 1][column] = checked_norm(&candidate)?;
            if hessenberg[column + 1][column] > options.breakdown_tolerance {
                basis.push(scale(&candidate, 1.0 / hessenberg[column + 1][column])?);
            } else {
                arnoldi_breakdown = true;
            }
            for row in 0..column {
                let first = hessenberg[row][column];
                let second = hessenberg[row + 1][column];
                hessenberg[row][column] = cosines[row] * first + sines[row] * second;
                hessenberg[row + 1][column] = -sines[row] * first + cosines[row] * second;
            }
            let (cosine, sine) = givens(hessenberg[column][column], hessenberg[column + 1][column]);
            cosines[column] = cosine;
            sines[column] = sine;
            hessenberg[column][column] =
                cosine * hessenberg[column][column] + sine * hessenberg[column + 1][column];
            hessenberg[column + 1][column] = 0.0;
            projected[column + 1] = -sine * projected[column];
            projected[column] *= cosine;
            iterations += 1;
            used = column + 1;
            if projected[column + 1].abs() <= target
                || iterations >= options.maximum_iterations
                || arnoldi_breakdown
            {
                break;
            }
        }
        update_solution(
            &mut solution,
            &basis,
            &hessenberg,
            &projected,
            used,
            options.breakdown_tolerance,
        )?;
        let current_norm = checked_norm(&residual(operator, right_hand_side, &solution)?)?;
        if current_norm <= target {
            return report(
                solution,
                iterations,
                initial_norm,
                current_norm,
                IterativeTermination::Converged,
            );
        }
        if iterations >= options.maximum_iterations {
            return report(
                solution,
                iterations,
                initial_norm,
                current_norm,
                IterativeTermination::MaximumIterations,
            );
        }
        if arnoldi_breakdown {
            return report(
                solution,
                iterations,
                initial_norm,
                current_norm,
                IterativeTermination::Breakdown,
            );
        }
    }
}

fn update_solution(
    solution: &mut DenseVector,
    basis: &[DenseVector],
    hessenberg: &[Vec<f64>],
    projected: &[f64],
    count: usize,
    tolerance: f64,
) -> Result<(), LinearAlgebraError> {
    let mut coefficients = alloc::vec![0.0; count];
    for row in (0..count).rev() {
        if hessenberg[row][row].abs() <= tolerance {
            return Err(LinearAlgebraError::Singular { rank: row });
        }
        let correction = (row + 1..count)
            .map(|column| hessenberg[row][column] * coefficients[column])
            .sum::<f64>();
        coefficients[row] = (projected[row] - correction) / hessenberg[row][row];
    }
    for index in 0..count {
        axpy(solution, coefficients[index], &basis[index]);
    }
    Ok(())
}

fn validate<A: LinearOperator>(
    operator: &A,
    rhs: &DenseVector,
    initial: Option<&DenseVector>,
    restart: usize,
    options: IterativeSolveOptions,
) -> Result<(), LinearAlgebraError> {
    if operator.rows() != operator.columns()
        || rhs.len() != operator.rows()
        || initial.is_some_and(|value| value.len() != operator.columns())
    {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    if restart == 0
        || options.maximum_iterations == 0
        || !options.absolute_tolerance.is_finite()
        || options.absolute_tolerance < 0.0
        || !options.relative_tolerance.is_finite()
        || options.relative_tolerance < 0.0
        || !options.breakdown_tolerance.is_finite()
        || options.breakdown_tolerance <= 0.0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    Ok(())
}

fn residual<A: LinearOperator>(
    operator: &A,
    rhs: &DenseVector,
    solution: &DenseVector,
) -> Result<DenseVector, LinearAlgebraError> {
    let applied = operator.apply(solution)?;
    DenseVector::new(
        rhs.as_slice()
            .iter()
            .zip(applied.as_slice())
            .map(|(left, right)| left - right)
            .collect(),
    )
}
fn givens(first: f64, second: f64) -> (f64, f64) {
    let norm = first.hypot(second);
    if norm == 0.0 {
        (1.0, 0.0)
    } else {
        (first / norm, second / norm)
    }
}
fn dot(left: &DenseVector, right: &DenseVector) -> f64 {
    left.as_slice()
        .iter()
        .zip(right.as_slice())
        .map(|(a, b)| a * b)
        .sum()
}
fn scale(vector: &DenseVector, factor: f64) -> Result<DenseVector, LinearAlgebraError> {
    DenseVector::new(
        vector
            .as_slice()
            .iter()
            .map(|value| value * factor)
            .collect(),
    )
}
fn axpy(target: &mut DenseVector, factor: f64, source: &DenseVector) {
    for index in 0..target.len() {
        target[index] += factor * source[index];
    }
}
fn report(
    solution: DenseVector,
    iterations: usize,
    initial: f64,
    final_norm: f64,
    termination: IterativeTermination,
) -> Result<IterativeSolveReport, LinearAlgebraError> {
    super::iterative::report(
        solution,
        iterations,
        initial,
        final_norm,
        IterativeAlgorithm::Gmres,
        termination,
    )
}
