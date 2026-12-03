//! 面向线性算子的 Krylov 迭代求解器。

use alloc::vec::Vec;

use super::{CsrMatrix, LinearOperator};
use crate::{DenseMatrix, DenseVector, LinearAlgebraError};

/// 迭代求解算法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IterativeAlgorithm {
    /// 对称正定系统的共轭梯度法。
    ConjugateGradient,
    /// 一般非对称系统的稳定双共轭梯度法。
    BiCgStab,
    /// 一般系统的重启广义最小残差法。
    Gmres,
}

/// 迭代终止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IterativeTermination {
    /// 残差达到误差预算。
    Converged,
    /// 达到最大迭代次数。
    MaximumIterations,
    /// Krylov 递推分母退化。
    Breakdown,
}

/// 迭代线性求解参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct IterativeSolveOptions {
    /// 绝对残差阈值。
    pub absolute_tolerance: f64,
    /// 相对于右端向量范数的残差阈值。
    pub relative_tolerance: f64,
    /// 递推分母的退化阈值。
    pub breakdown_tolerance: f64,
    /// 最大迭代次数。
    pub maximum_iterations: usize,
}

impl Default for IterativeSolveOptions {
    fn default() -> Self {
        Self {
            absolute_tolerance: 1.0e-12,
            relative_tolerance: 1.0e-8,
            breakdown_tolerance: 1.0e-30,
            maximum_iterations: 1_000,
        }
    }
}

/// 迭代线性求解报告。
#[derive(Debug, Clone, PartialEq)]
pub struct IterativeSolveReport {
    /// 解向量。
    pub solution: DenseVector,
    /// 执行迭代次数。
    pub iterations: usize,
    /// 初始残差范数。
    pub initial_residual_norm: f64,
    /// 最终残差范数。
    pub final_residual_norm: f64,
    /// 使用的算法。
    pub algorithm: IterativeAlgorithm,
    /// 终止原因。
    pub termination: IterativeTermination,
}

/// 迭代求解预条件器。
pub trait Preconditioner {
    /// 计算近似逆作用 `z = M^-1 r`。
    fn apply(&self, residual: &DenseVector) -> Result<DenseVector, LinearAlgebraError>;
}

/// 恒等预条件器。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IdentityPreconditioner;

impl Preconditioner for IdentityPreconditioner {
    fn apply(&self, residual: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        Ok(residual.clone())
    }
}

/// 对角 Jacobi 预条件器。
#[derive(Debug, Clone, PartialEq)]
pub struct JacobiPreconditioner {
    inverse_diagonal: DenseVector,
}

impl JacobiPreconditioner {
    /// 从稠密方阵建立 Jacobi 预条件器。
    pub fn from_dense(matrix: &DenseMatrix, tolerance: f64) -> Result<Self, LinearAlgebraError> {
        if matrix.rows() != matrix.columns() {
            return Err(LinearAlgebraError::NonSquareMatrix);
        }
        Self::from_diagonal(
            (0..matrix.rows())
                .map(|index| matrix[(index, index)])
                .collect(),
            tolerance,
        )
    }

    /// 从 CSR 方阵建立 Jacobi 预条件器。
    pub fn from_csr(matrix: &CsrMatrix, tolerance: f64) -> Result<Self, LinearAlgebraError> {
        if matrix.rows() != matrix.columns() {
            return Err(LinearAlgebraError::NonSquareMatrix);
        }
        let diagonal = (0..matrix.rows())
            .map(|index| matrix.diagonal(index).unwrap_or(0.0))
            .collect();
        Self::from_diagonal(diagonal, tolerance)
    }

    fn from_diagonal(diagonal: Vec<f64>, tolerance: f64) -> Result<Self, LinearAlgebraError> {
        if !tolerance.is_finite() || tolerance <= 0.0 {
            return Err(LinearAlgebraError::InvalidOptions);
        }
        if let Some(rank) = diagonal.iter().position(|value| value.abs() <= tolerance) {
            return Err(LinearAlgebraError::Singular { rank });
        }
        Ok(Self {
            inverse_diagonal: DenseVector::new(
                diagonal.into_iter().map(|value| 1.0 / value).collect(),
            )?,
        })
    }
}

impl Preconditioner for JacobiPreconditioner {
    fn apply(&self, residual: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        if residual.len() != self.inverse_diagonal.len() {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        DenseVector::new(
            residual
                .as_slice()
                .iter()
                .zip(self.inverse_diagonal.as_slice())
                .map(|(value, inverse)| value * inverse)
                .collect(),
        )
    }
}

/// 使用预条件共轭梯度法求解对称正定系统。
pub fn solve_conjugate_gradient<A: LinearOperator, P: Preconditioner + ?Sized>(
    operator: &A,
    right_hand_side: &DenseVector,
    initial_guess: Option<&DenseVector>,
    preconditioner: &P,
    options: IterativeSolveOptions,
) -> Result<IterativeSolveReport, LinearAlgebraError> {
    validate(operator, right_hand_side, initial_guess, options)?;
    let mut solution = initial_guess
        .cloned()
        .unwrap_or(DenseVector::new(alloc::vec![0.0; operator.columns()])?);
    let mut residual = subtract(right_hand_side, &operator.apply(&solution)?)?;
    let initial_norm = checked_norm(&residual)?;
    let target = target_norm(right_hand_side, options)?;
    if initial_norm <= target {
        return report(
            solution,
            0,
            initial_norm,
            initial_norm,
            IterativeAlgorithm::ConjugateGradient,
            IterativeTermination::Converged,
        );
    }
    let mut conditioned = preconditioner.apply(&residual)?;
    let mut direction = conditioned.clone();
    let mut product = dot(&residual, &conditioned)?;
    for iteration in 1..=options.maximum_iterations {
        let applied = operator.apply(&direction)?;
        let denominator = dot(&direction, &applied)?;
        if denominator.abs() <= options.breakdown_tolerance {
            return report(
                solution,
                iteration - 1,
                initial_norm,
                residual.norm(),
                IterativeAlgorithm::ConjugateGradient,
                IterativeTermination::Breakdown,
            );
        }
        let alpha = product / denominator;
        axpy(&mut solution, alpha, &direction);
        axpy(&mut residual, -alpha, &applied);
        let current_norm = checked_norm(&residual)?;
        if current_norm <= target {
            return report(
                solution,
                iteration,
                initial_norm,
                current_norm,
                IterativeAlgorithm::ConjugateGradient,
                IterativeTermination::Converged,
            );
        }
        conditioned = preconditioner.apply(&residual)?;
        let next_product = dot(&residual, &conditioned)?;
        if product.abs() <= options.breakdown_tolerance {
            return report(
                solution,
                iteration,
                initial_norm,
                current_norm,
                IterativeAlgorithm::ConjugateGradient,
                IterativeTermination::Breakdown,
            );
        }
        let beta = next_product / product;
        combine(&mut direction, &conditioned, beta);
        product = next_product;
    }
    report(
        solution,
        options.maximum_iterations,
        initial_norm,
        residual.norm(),
        IterativeAlgorithm::ConjugateGradient,
        IterativeTermination::MaximumIterations,
    )
}

/// 使用预条件 BiCGSTAB 求解一般方阵系统。
pub fn solve_bicgstab<A: LinearOperator, P: Preconditioner + ?Sized>(
    operator: &A,
    right_hand_side: &DenseVector,
    initial_guess: Option<&DenseVector>,
    preconditioner: &P,
    options: IterativeSolveOptions,
) -> Result<IterativeSolveReport, LinearAlgebraError> {
    validate(operator, right_hand_side, initial_guess, options)?;
    let mut solution = initial_guess
        .cloned()
        .unwrap_or(DenseVector::new(alloc::vec![0.0; operator.columns()])?);
    let mut residual = subtract(right_hand_side, &operator.apply(&solution)?)?;
    let shadow = residual.clone();
    let initial_norm = checked_norm(&residual)?;
    let target = target_norm(right_hand_side, options)?;
    if initial_norm <= target {
        return report(
            solution,
            0,
            initial_norm,
            initial_norm,
            IterativeAlgorithm::BiCgStab,
            IterativeTermination::Converged,
        );
    }
    let mut direction = DenseVector::new(alloc::vec![0.0; operator.columns()])?;
    let mut previous = direction.clone();
    let (mut rho, mut alpha, mut omega) = (1.0, 1.0, 1.0);
    for iteration in 1..=options.maximum_iterations {
        let next_rho = dot(&shadow, &residual)?;
        if next_rho.abs() <= options.breakdown_tolerance {
            return report(
                solution,
                iteration - 1,
                initial_norm,
                residual.norm(),
                IterativeAlgorithm::BiCgStab,
                IterativeTermination::Breakdown,
            );
        }
        let beta = (next_rho / rho) * (alpha / omega);
        for index in 0..direction.len() {
            direction[index] =
                residual[index] + beta * (direction[index] - omega * previous[index]);
        }
        let conditioned_direction = preconditioner.apply(&direction)?;
        previous = operator.apply(&conditioned_direction)?;
        let denominator = dot(&shadow, &previous)?;
        if denominator.abs() <= options.breakdown_tolerance {
            return report(
                solution,
                iteration - 1,
                initial_norm,
                residual.norm(),
                IterativeAlgorithm::BiCgStab,
                IterativeTermination::Breakdown,
            );
        }
        alpha = next_rho / denominator;
        let mut intermediate = residual.clone();
        axpy(&mut intermediate, -alpha, &previous);
        if checked_norm(&intermediate)? <= target {
            axpy(&mut solution, alpha, &conditioned_direction);
            return report(
                solution,
                iteration,
                initial_norm,
                intermediate.norm(),
                IterativeAlgorithm::BiCgStab,
                IterativeTermination::Converged,
            );
        }
        let conditioned_intermediate = preconditioner.apply(&intermediate)?;
        let applied_intermediate = operator.apply(&conditioned_intermediate)?;
        let norm_squared = dot(&applied_intermediate, &applied_intermediate)?;
        if norm_squared <= options.breakdown_tolerance {
            return report(
                solution,
                iteration - 1,
                initial_norm,
                intermediate.norm(),
                IterativeAlgorithm::BiCgStab,
                IterativeTermination::Breakdown,
            );
        }
        omega = dot(&applied_intermediate, &intermediate)? / norm_squared;
        axpy(&mut solution, alpha, &conditioned_direction);
        axpy(&mut solution, omega, &conditioned_intermediate);
        residual = intermediate;
        axpy(&mut residual, -omega, &applied_intermediate);
        let current_norm = checked_norm(&residual)?;
        if current_norm <= target {
            return report(
                solution,
                iteration,
                initial_norm,
                current_norm,
                IterativeAlgorithm::BiCgStab,
                IterativeTermination::Converged,
            );
        }
        if omega.abs() <= options.breakdown_tolerance {
            return report(
                solution,
                iteration,
                initial_norm,
                current_norm,
                IterativeAlgorithm::BiCgStab,
                IterativeTermination::Breakdown,
            );
        }
        rho = next_rho;
    }
    report(
        solution,
        options.maximum_iterations,
        initial_norm,
        residual.norm(),
        IterativeAlgorithm::BiCgStab,
        IterativeTermination::MaximumIterations,
    )
}

fn validate<A: LinearOperator>(
    operator: &A,
    rhs: &DenseVector,
    initial: Option<&DenseVector>,
    options: IterativeSolveOptions,
) -> Result<(), LinearAlgebraError> {
    if operator.rows() != operator.columns()
        || rhs.len() != operator.rows()
        || initial.is_some_and(|value| value.len() != operator.columns())
    {
        return Err(LinearAlgebraError::DimensionMismatch);
    }
    if !options.absolute_tolerance.is_finite()
        || options.absolute_tolerance < 0.0
        || !options.relative_tolerance.is_finite()
        || options.relative_tolerance < 0.0
        || !options.breakdown_tolerance.is_finite()
        || options.breakdown_tolerance <= 0.0
        || options.maximum_iterations == 0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    Ok(())
}

/// 拒绝超出可表达范围的阈值，不能让 inf <= inf 冒充收敛。
pub(super) fn target_norm(
    rhs: &DenseVector,
    options: IterativeSolveOptions,
) -> Result<f64, LinearAlgebraError> {
    finite_value(options.absolute_tolerance + options.relative_tolerance * checked_norm(rhs)?)
}

pub(super) fn checked_norm(vector: &DenseVector) -> Result<f64, LinearAlgebraError> {
    finite_value(vector.norm())
}

fn finite_value(value: f64) -> Result<f64, LinearAlgebraError> {
    if value.is_finite() {
        Ok(value)
    } else {
        Err(LinearAlgebraError::NumericalRange)
    }
}
fn dot(left: &DenseVector, right: &DenseVector) -> Result<f64, LinearAlgebraError> {
    finite_value(
        left.as_slice()
            .iter()
            .zip(right.as_slice())
            .map(|(a, b)| a * b)
            .sum(),
    )
}
fn subtract(left: &DenseVector, right: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
    DenseVector::new(
        left.as_slice()
            .iter()
            .zip(right.as_slice())
            .map(|(a, b)| a - b)
            .collect(),
    )
}
fn axpy(target: &mut DenseVector, factor: f64, source: &DenseVector) {
    for index in 0..target.len() {
        target[index] += factor * source[index];
    }
}
fn combine(target: &mut DenseVector, source: &DenseVector, factor: f64) {
    for index in 0..target.len() {
        target[index] = source[index] + factor * target[index];
    }
}
pub(super) fn report(
    solution: DenseVector,
    iterations: usize,
    initial: f64,
    final_norm: f64,
    algorithm: IterativeAlgorithm,
    termination: IterativeTermination,
) -> Result<IterativeSolveReport, LinearAlgebraError> {
    // 递推残差可能已归零而解向量溢出；公开报告也必须保证数值有效。
    if solution.as_slice().iter().any(|value| !value.is_finite())
        || !initial.is_finite()
        || !final_norm.is_finite()
    {
        return Err(LinearAlgebraError::NumericalRange);
    }
    Ok(IterativeSolveReport {
        solution,
        iterations,
        initial_residual_norm: initial,
        final_residual_norm: final_norm,
        algorithm,
        termination,
    })
}
