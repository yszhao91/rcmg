//! 矩阵自由阻尼 LSQR 最小二乘求解器。

use super::TransposeLinearOperator;
use crate::{DenseVector, LinearAlgebraError};

/// LSQR 终止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LsqrTermination {
    /// 正规残差达到误差预算。
    Converged,
    /// 达到最大迭代次数。
    MaximumIterations,
    /// Golub-Kahan 双对角化发生数值退化。
    Breakdown,
}

/// 阻尼 LSQR 参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LsqrOptions {
    /// 正规残差绝对阈值。
    pub absolute_tolerance: f64,
    /// 相对 `||Aᵀb||` 的正规残差阈值。
    pub relative_tolerance: f64,
    /// 双对角化退化阈值。
    pub breakdown_tolerance: f64,
    /// 最大迭代次数。
    pub maximum_iterations: usize,
    /// Tikhonov 阻尼系数 `d`，目标项为 `d²||x||²`。
    pub damping: f64,
}

impl Default for LsqrOptions {
    fn default() -> Self {
        Self {
            absolute_tolerance: 1.0e-12,
            relative_tolerance: 1.0e-8,
            breakdown_tolerance: 1.0e-30,
            maximum_iterations: 1_000,
            damping: 0.0,
        }
    }
}

/// 与存储格式无关的 LSQR 求解报告。
#[derive(Debug, Clone, PartialEq)]
pub struct LsqrReport {
    /// 最小二乘解。
    pub solution: DenseVector,
    /// 已执行迭代次数。
    pub iterations: usize,
    /// 初始原始残差范数。
    pub initial_residual_norm: f64,
    /// 最终阻尼目标残差范数。
    pub final_residual_norm: f64,
    /// 最终正规残差 `||Aᵀ(b-Ax)-d²x||`。
    pub normal_residual_norm: f64,
    /// 解向量范数。
    pub solution_norm: f64,
    /// 终止原因。
    pub termination: LsqrTermination,
}

/// 使用 Golub-Kahan 双对角化求解 `min ||Ax-b||² + d²||x||²`。
pub fn solve_lsqr<A: TransposeLinearOperator>(
    operator: &A,
    right_hand_side: &DenseVector,
    initial_guess: Option<&DenseVector>,
    options: LsqrOptions,
) -> Result<LsqrReport, LinearAlgebraError> {
    validate(operator, right_hand_side, initial_guess, options)?;
    let mut solution = initial_guess
        .cloned()
        .unwrap_or(DenseVector::new(alloc::vec![0.0; operator.columns()])?);
    let mut residual = subtract(right_hand_side, &operator.apply(&solution)?)?;
    let initial_residual_norm = residual.norm();
    let normal_scale = operator.apply_transpose(right_hand_side)?.norm();
    let target = options.absolute_tolerance + options.relative_tolerance * normal_scale;
    let initial_normal = normal_residual(operator, &residual, &solution, options.damping)?;
    if initial_normal <= target {
        return Ok(report(
            solution,
            0,
            initial_residual_norm,
            initial_residual_norm,
            initial_normal,
            LsqrTermination::Converged,
        ));
    }
    let mut beta = residual.norm();
    if beta <= options.breakdown_tolerance {
        return Ok(report(
            solution,
            0,
            initial_residual_norm,
            beta,
            initial_normal,
            LsqrTermination::Breakdown,
        ));
    }
    scale(&mut residual, 1.0 / beta);
    let mut right = operator.apply_transpose(&residual)?;
    let mut alpha = right.norm();
    if alpha <= options.breakdown_tolerance {
        return Ok(report(
            solution,
            0,
            initial_residual_norm,
            beta,
            initial_normal,
            LsqrTermination::Breakdown,
        ));
    }
    scale(&mut right, 1.0 / alpha);
    let mut direction = right.clone();
    let mut rho_bar = alpha;
    let mut phi_bar = beta;
    let mut damping_residual_squared = 0.0;
    for iteration in 1..=options.maximum_iterations {
        let mut next_left = operator.apply(&right)?;
        axpy(&mut next_left, -alpha, &residual);
        beta = next_left.norm();
        if beta > options.breakdown_tolerance {
            scale(&mut next_left, 1.0 / beta);
        }
        let mut next_right = operator.apply_transpose(&next_left)?;
        axpy(&mut next_right, -beta, &right);
        alpha = next_right.norm();
        if alpha > options.breakdown_tolerance {
            scale(&mut next_right, 1.0 / alpha);
        }

        let damped_rho = rho_bar.hypot(options.damping);
        if damped_rho <= options.breakdown_tolerance {
            let final_norm =
                augmented_residual(operator, right_hand_side, &solution, options.damping)?;
            let true_residual = subtract(right_hand_side, &operator.apply(&solution)?)?;
            let normal = normal_residual(operator, &true_residual, &solution, options.damping)?;
            return Ok(report(
                solution,
                iteration - 1,
                initial_residual_norm,
                final_norm,
                normal,
                LsqrTermination::Breakdown,
            ));
        }
        let damping_sine = options.damping / damped_rho;
        damping_residual_squared += (damping_sine * phi_bar).powi(2);
        phi_bar *= rho_bar / damped_rho;
        let rho = damped_rho.hypot(beta);
        if rho <= options.breakdown_tolerance {
            return Ok(report(
                solution,
                iteration - 1,
                initial_residual_norm,
                phi_bar.hypot(damping_residual_squared.sqrt()),
                initial_normal,
                LsqrTermination::Breakdown,
            ));
        }
        let cosine = damped_rho / rho;
        let sine = beta / rho;
        let theta = sine * alpha;
        rho_bar = -cosine * alpha;
        let phi = cosine * phi_bar;
        phi_bar *= sine;
        axpy(&mut solution, phi / rho, &direction);
        for index in 0..direction.len() {
            direction[index] = next_right[index] - (theta / rho) * direction[index];
        }
        residual = next_left;
        right = next_right;
        let true_residual = subtract(right_hand_side, &operator.apply(&solution)?)?;
        let normal = normal_residual(operator, &true_residual, &solution, options.damping)?;
        let objective = true_residual
            .norm()
            .hypot(options.damping * solution.norm());
        if normal <= target {
            return Ok(report(
                solution,
                iteration,
                initial_residual_norm,
                objective,
                normal,
                LsqrTermination::Converged,
            ));
        }
        if alpha <= options.breakdown_tolerance && beta <= options.breakdown_tolerance {
            return Ok(report(
                solution,
                iteration,
                initial_residual_norm,
                objective,
                normal,
                LsqrTermination::Breakdown,
            ));
        }
    }
    let true_residual = subtract(right_hand_side, &operator.apply(&solution)?)?;
    let normal = normal_residual(operator, &true_residual, &solution, options.damping)?;
    let objective = true_residual
        .norm()
        .hypot(options.damping * solution.norm());
    Ok(report(
        solution,
        options.maximum_iterations,
        initial_residual_norm,
        objective,
        normal,
        LsqrTermination::MaximumIterations,
    ))
}

fn validate<A: TransposeLinearOperator>(
    operator: &A,
    rhs: &DenseVector,
    initial: Option<&DenseVector>,
    options: LsqrOptions,
) -> Result<(), LinearAlgebraError> {
    if rhs.len() != operator.rows()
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
        || !options.damping.is_finite()
        || options.damping < 0.0
        || options.maximum_iterations == 0
    {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    Ok(())
}

fn normal_residual<A: TransposeLinearOperator>(
    operator: &A,
    residual: &DenseVector,
    solution: &DenseVector,
    damping: f64,
) -> Result<f64, LinearAlgebraError> {
    let mut normal = operator.apply_transpose(residual)?;
    axpy(&mut normal, -(damping * damping), solution);
    Ok(normal.norm())
}

fn augmented_residual<A: TransposeLinearOperator>(
    operator: &A,
    rhs: &DenseVector,
    solution: &DenseVector,
    damping: f64,
) -> Result<f64, LinearAlgebraError> {
    Ok(subtract(rhs, &operator.apply(solution)?)?
        .norm()
        .hypot(damping * solution.norm()))
}

fn report(
    solution: DenseVector,
    iterations: usize,
    initial: f64,
    final_norm: f64,
    normal: f64,
    termination: LsqrTermination,
) -> LsqrReport {
    let solution_norm = solution.norm();
    LsqrReport {
        solution,
        iterations,
        initial_residual_norm: initial,
        final_residual_norm: final_norm,
        normal_residual_norm: normal,
        solution_norm,
        termination,
    }
}

fn subtract(left: &DenseVector, right: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
    DenseVector::new(
        left.as_slice()
            .iter()
            .zip(right.as_slice())
            .map(|(first, second)| first - second)
            .collect(),
    )
}
fn scale(vector: &mut DenseVector, factor: f64) {
    for index in 0..vector.len() {
        vector[index] *= factor;
    }
}
fn axpy(target: &mut DenseVector, factor: f64, source: &DenseVector) {
    for index in 0..target.len() {
        target[index] += factor * source[index];
    }
}
