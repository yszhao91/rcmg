use alloc::vec::Vec;
use rcmg_linalg::DenseMatrix;

/// 残差形式的微分代数系统 `F(t, y, y') = 0`。
///
/// `derivative_factor` 是离散导数对当前状态的偏导系数。有效雅可比应为
/// `dF/dy + derivative_factor * dF/dy'`。系统可使用解析、自动微分或稀疏装配，
/// 时间积分器不需要了解领域模型。
pub trait DaeSystem {
    /// 领域残差或雅可比计算错误。
    type Error;

    /// 计算当前 DAE 残差。
    fn residual(
        &mut self,
        time: f64,
        state: &[f64],
        derivative: &[f64],
    ) -> Result<Vec<f64>, Self::Error>;

    /// 计算牛顿迭代所需的有效雅可比。
    fn effective_jacobian(
        &mut self,
        time: f64,
        state: &[f64],
        derivative: &[f64],
        derivative_factor: f64,
    ) -> Result<DenseMatrix, Self::Error>;
}

/// DAE 牛顿校正使用的可替换线性求解后端。
pub trait DaeLinearSolver {
    /// 线性求解错误。
    type Error;

    /// 求解 `matrix * correction = right_hand_side`。
    fn solve(
        &mut self,
        matrix: DenseMatrix,
        right_hand_side: &[f64],
    ) -> Result<Vec<f64>, Self::Error>;
}

impl<E, F> DaeLinearSolver for F
where
    F: FnMut(DenseMatrix, &[f64]) -> Result<Vec<f64>, E>,
{
    type Error = E;

    fn solve(
        &mut self,
        matrix: DenseMatrix,
        right_hand_side: &[f64],
    ) -> Result<Vec<f64>, Self::Error> {
        self(matrix, right_hand_side)
    }
}
