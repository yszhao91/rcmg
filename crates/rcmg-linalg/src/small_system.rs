//! 小规模、固定维数线性系统的统一求解入口。

use core::fmt;
use rcmg_core::FloatScalar;

use crate::{GenericLinearSolveError, finite::is_finite, solve_generic_linear_system};

/// 三变量正规方程求解选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormalEquation3Options<T: FloatScalar> {
    /// 添加到正规矩阵对角线的 Tikhonov 正则量。
    pub diagonal_regularization: T,
    /// 数值主元绝对容差。
    pub pivot_tolerance: T,
}

/// 三变量正规方程求解报告。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NormalEquation3Report<T: FloatScalar> {
    /// 最小二乘解。
    pub solution: [T; 3],
    /// 线性求解器确认的数值秩。
    pub rank: usize,
    /// 基于主元的条件数估计。
    pub pivot_condition_estimate: T,
    /// 原始约束上的二范数残差。
    pub residual_norm: T,
}

/// 三变量正规方程定义或求解错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NormalEquation3Error {
    /// 未提供任何约束。
    EmptyConstraints,
    /// 正则量不是非负有限数。
    InvalidRegularization,
    /// 约束包含 NaN 或无穷值。
    NonFiniteConstraint,
    /// 底层线性系统求解失败。
    Linear(GenericLinearSolveError),
}

impl fmt::Display for NormalEquation3Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyConstraints => formatter.write_str("三变量正规方程没有约束"),
            Self::InvalidRegularization => formatter.write_str("三变量正规方程正则量非法"),
            Self::NonFiniteConstraint => formatter.write_str("三变量正规方程包含非有限约束"),
            Self::Linear(error) => write!(formatter, "三变量正规方程求解失败：{error}"),
        }
    }
}

impl std::error::Error for NormalEquation3Error {}

/// 求解 `argmin Σ(direction · x - target)^2 + λ||x||²`。
///
/// 该接口集中拥有 CAD 直接编辑、过渡曲面等场景共用的三变量正规方程策略，
/// 上层模块不得再复制高斯消元或主元选择实现。
pub fn solve_normal_equations_3<T: FloatScalar>(
    constraints: &[([T; 3], T)],
    options: NormalEquation3Options<T>,
) -> Result<NormalEquation3Report<T>, NormalEquation3Error> {
    if constraints.is_empty() {
        return Err(NormalEquation3Error::EmptyConstraints);
    }
    if !is_finite(options.diagonal_regularization) || options.diagonal_regularization < T::zero() {
        return Err(NormalEquation3Error::InvalidRegularization);
    }
    if constraints.iter().any(|(direction, target)| {
        !is_finite(*target) || direction.iter().any(|value| !is_finite(*value))
    }) {
        return Err(NormalEquation3Error::NonFiniteConstraint);
    }

    let mut matrix = vec![vec![T::zero(); 3]; 3];
    let mut right_hand_side = vec![T::zero(); 3];
    for (direction, target) in constraints {
        for row in 0..3 {
            right_hand_side[row] = right_hand_side[row] + direction[row] * *target;
            for column in 0..3 {
                matrix[row][column] = matrix[row][column] + direction[row] * direction[column];
            }
        }
    }
    for (axis, row) in matrix.iter_mut().enumerate() {
        row[axis] = row[axis] + options.diagonal_regularization;
    }

    let linear = solve_generic_linear_system(&matrix, &right_hand_side, options.pivot_tolerance)
        .map_err(NormalEquation3Error::Linear)?;
    let solution = [linear.solution[0], linear.solution[1], linear.solution[2]];
    let residual_squared = constraints
        .iter()
        .fold(T::zero(), |sum, (direction, target)| {
            let residual = direction[0] * solution[0]
                + direction[1] * solution[1]
                + direction[2] * solution[2]
                - *target;
            sum + residual * residual
        });
    Ok(NormalEquation3Report {
        solution,
        rank: linear.rank,
        pivot_condition_estimate: linear.pivot_condition_estimate,
        residual_norm: residual_squared.sqrt(),
    })
}
