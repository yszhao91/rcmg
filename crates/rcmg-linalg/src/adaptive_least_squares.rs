//! 稠密增广 QR 与矩阵自由 LSQR 的统一选择策略。

use alloc::vec::Vec;
use core::fmt;

use crate::{
    DampedLeastSquaresError, DenseMatrix, DenseVector, LinearAlgebraError, LinearOperator,
    LinearSolveOptions, LsqrOptions, LsqrTermination, TransposeLinearOperator,
    solve_damped_least_squares, solve_lsqr,
};

/// 自适应阻尼最小二乘方法。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AdaptiveLeastSquaresMethod {
    /// 根据矩阵工作量自动选择。
    #[default]
    Automatic,
    /// 强制使用增广 Householder QR。
    AugmentedQr,
    /// 强制使用矩阵自由 LSQR。
    Lsqr,
}

/// 自动策略的选择原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptiveLeastSquaresReason {
    /// 调用方显式覆盖。
    ExplicitOverride,
    /// 矩阵规模适合一次增广 QR。
    SmallProblem,
    /// 增广矩阵预计超过交互式内存预算。
    LargeProblem,
}

/// 自适应阻尼最小二乘参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AdaptiveLeastSquaresOptions {
    /// 求解方法，业务层应保持自动。
    pub method: AdaptiveLeastSquaresMethod,
    /// 自动模式允许增广 QR 处理的最大矩阵元素数量。
    pub dense_entry_limit: usize,
    /// 增广 QR 参数。
    pub dense: LinearSolveOptions,
    /// LSQR 参数，调用时会由函数参数覆盖阻尼值。
    pub iterative: LsqrOptions,
}

impl Default for AdaptiveLeastSquaresOptions {
    fn default() -> Self {
        Self {
            method: AdaptiveLeastSquaresMethod::Automatic,
            dense_entry_limit: 262_144,
            dense: LinearSolveOptions::default(),
            iterative: LsqrOptions::default(),
        }
    }
}

/// 统一阻尼最小二乘报告。
#[derive(Debug, Clone, PartialEq)]
pub struct AdaptiveLeastSquaresReport {
    /// 解向量。
    pub solution: DenseVector,
    /// 实际使用的方法。
    pub method: AdaptiveLeastSquaresMethod,
    /// 方法选择原因。
    pub reason: AdaptiveLeastSquaresReason,
    /// 迭代次数，直接法为一。
    pub iterations: usize,
    /// 阻尼目标残差范数。
    pub residual_norm: f64,
    /// 正规残差范数。
    pub normal_residual_norm: f64,
    /// 直接分解可用时的数值秩。
    pub rank: Option<usize>,
    /// 直接分解可用时的条件估计。
    pub condition_estimate: Option<f64>,
    /// 迭代方法的终止原因。
    pub iterative_termination: Option<LsqrTermination>,
}

/// 自适应阻尼最小二乘错误。
#[derive(Debug)]
pub enum AdaptiveLeastSquaresError {
    /// 输入尺寸或策略参数非法。
    InvalidDefinition,
    /// 增广 QR 失败。
    Dense(DampedLeastSquaresError),
    /// LSQR 或残差诊断失败。
    Iterative(LinearAlgebraError),
}

impl fmt::Display for AdaptiveLeastSquaresError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDefinition => formatter.write_str("自适应最小二乘输入或策略参数非法"),
            Self::Dense(error) => write!(formatter, "自适应最小二乘增广 QR 失败：{error}"),
            Self::Iterative(error) => write!(formatter, "自适应最小二乘 LSQR 失败：{error}"),
        }
    }
}

impl std::error::Error for AdaptiveLeastSquaresError {}

/// 自动选择增广 QR 或 LSQR 求解阻尼最小二乘问题。
pub fn solve_adaptive_damped_least_squares(
    jacobian: &DenseMatrix,
    right_hand_side: &DenseVector,
    damping: f64,
    options: AdaptiveLeastSquaresOptions,
) -> Result<AdaptiveLeastSquaresReport, AdaptiveLeastSquaresError> {
    validate(jacobian, right_hand_side, damping, options)?;
    let augmented_entries = jacobian
        .rows()
        .checked_add(jacobian.columns())
        .and_then(|rows| rows.checked_mul(jacobian.columns()))
        .ok_or(AdaptiveLeastSquaresError::InvalidDefinition)?;
    let (method, reason) = match options.method {
        AdaptiveLeastSquaresMethod::Automatic if augmented_entries <= options.dense_entry_limit => {
            (
                AdaptiveLeastSquaresMethod::AugmentedQr,
                AdaptiveLeastSquaresReason::SmallProblem,
            )
        }
        AdaptiveLeastSquaresMethod::Automatic => (
            AdaptiveLeastSquaresMethod::Lsqr,
            AdaptiveLeastSquaresReason::LargeProblem,
        ),
        method => (method, AdaptiveLeastSquaresReason::ExplicitOverride),
    };
    match method {
        AdaptiveLeastSquaresMethod::AugmentedQr => {
            let report =
                solve_damped_least_squares(jacobian, right_hand_side, damping, options.dense)
                    .map_err(AdaptiveLeastSquaresError::Dense)?;
            let normal = normal_residual(jacobian, right_hand_side, &report.solution, damping)
                .map_err(AdaptiveLeastSquaresError::Iterative)?;
            Ok(AdaptiveLeastSquaresReport {
                solution: report.solution,
                method,
                reason,
                iterations: 1,
                residual_norm: report.residual_norm,
                normal_residual_norm: normal,
                rank: Some(report.rank),
                condition_estimate: Some(report.pivot_condition_estimate),
                iterative_termination: None,
            })
        }
        AdaptiveLeastSquaresMethod::Lsqr => {
            let mut iterative = options.iterative;
            iterative.damping = damping;
            let report = solve_lsqr(jacobian, right_hand_side, None, iterative)
                .map_err(AdaptiveLeastSquaresError::Iterative)?;
            Ok(AdaptiveLeastSquaresReport {
                solution: report.solution,
                method,
                reason,
                iterations: report.iterations,
                residual_norm: report.final_residual_norm,
                normal_residual_norm: report.normal_residual_norm,
                rank: None,
                condition_estimate: None,
                iterative_termination: Some(report.termination),
            })
        }
        AdaptiveLeastSquaresMethod::Automatic => unreachable!(),
    }
}

fn validate(
    jacobian: &DenseMatrix,
    right_hand_side: &DenseVector,
    damping: f64,
    options: AdaptiveLeastSquaresOptions,
) -> Result<(), AdaptiveLeastSquaresError> {
    if jacobian.rows() == 0
        || jacobian.columns() == 0
        || right_hand_side.len() != jacobian.rows()
        || !damping.is_finite()
        || damping < 0.0
        || options.dense_entry_limit == 0
    {
        return Err(AdaptiveLeastSquaresError::InvalidDefinition);
    }
    Ok(())
}

fn normal_residual(
    jacobian: &DenseMatrix,
    rhs: &DenseVector,
    solution: &DenseVector,
    damping: f64,
) -> Result<f64, LinearAlgebraError> {
    let applied = jacobian.apply(solution)?;
    let residual = DenseVector::new(
        rhs.as_slice()
            .iter()
            .zip(applied.as_slice())
            .map(|(left, right)| left - right)
            .collect::<Vec<_>>(),
    )?;
    let mut normal = jacobian.apply_transpose(&residual)?;
    for index in 0..normal.len() {
        normal[index] -= damping * damping * solution[index];
    }
    Ok(normal.norm())
}
