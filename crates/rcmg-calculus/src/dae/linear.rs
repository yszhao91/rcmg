//! DAE 默认稠密线性求解适配器。

use alloc::vec::Vec;
use rcmg_linalg::{
    DenseMatrix, DenseVector, LinearAlgebraError, LinearSolveOptions, solve_linear_system,
};

use super::DaeLinearSolver;

/// 使用带部分主元 LU 的 DAE 稠密线性后端。
///
/// 中小规模问题可直接使用本实现；大规模系统通过相同接口替换为稀疏、Schur
/// 或矩阵自由后端，BDF 算法不依赖具体分解方法。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DenseDaeLinearSolver {
    /// 动态线性系统求解选项。
    pub options: LinearSolveOptions,
}

impl DaeLinearSolver for DenseDaeLinearSolver {
    type Error = LinearAlgebraError;

    fn solve(
        &mut self,
        matrix: DenseMatrix,
        right_hand_side: &[f64],
    ) -> Result<Vec<f64>, Self::Error> {
        let right_hand_side = DenseVector::new(right_hand_side.to_vec())?;
        solve_linear_system(&matrix, &right_hand_side, self.options)
            .map(|report| report.solution.into_values())
    }
}
