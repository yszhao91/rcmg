//! 旧装配 `f32` 数据与统一 `f64` 线性代数内核之间的适配。

use alloc::{string::ToString, vec::Vec};
use rcmg_linalg::{
    AdaptiveLeastSquaresOptions, DenseMatrix, DenseVector, LinearSolveOptions,
    solve_adaptive_damped_least_squares,
};

use crate::assembly::{AssemblyError, AssemblyResult};

/// 使用统一自适应内核求解旧装配阻尼最小二乘问题。
pub(super) fn solve_damped_f32(
    jacobian: &[Vec<f32>],
    right_hand_side: &[f32],
    damping: f32,
) -> AssemblyResult<Vec<f32>> {
    let rows = jacobian
        .iter()
        .map(|row| {
            row.iter()
                .map(|value| f64::from(*value))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let jacobian = DenseMatrix::from_rows(&rows)
        .map_err(|error| AssemblyError::SolveFailed(error.to_string()))?;
    let right_hand_side = DenseVector::new(
        right_hand_side
            .iter()
            .map(|value| f64::from(*value))
            .collect(),
    )
    .map_err(|error| AssemblyError::SolveFailed(error.to_string()))?;
    solve_adaptive_damped_least_squares(
        &jacobian,
        &right_hand_side,
        f64::from(damping),
        AdaptiveLeastSquaresOptions {
            dense: LinearSolveOptions {
                pivot_tolerance: 1.0e-10,
                ..Default::default()
            },
            ..AdaptiveLeastSquaresOptions::default()
        },
    )
    .map(|report| {
        report
            .solution
            .into_values()
            .into_iter()
            .map(|value| value as f32)
            .collect()
    })
    .map_err(|error| AssemblyError::SolveFailed(error.to_string()))
}
