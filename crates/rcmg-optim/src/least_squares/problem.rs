//! 非线性最小二乘问题对象与统一求解入口。

use alloc::vec::Vec;
use rcmg_linalg::sparse::CsrMatrix;

use super::engine::try_solve_least_squares_with_workspace_and_hessians;
use super::{JacobianMatrix, LeastSquaresConfig, LeastSquaresResult, LeastSquaresWorkspace};

/// 与具体 Dog-Leg、Newton、Gauss-Newton 或 LM 策略解耦的问题端口。
pub trait LeastSquaresProblem {
    /// 领域评估错误。
    type Error;
    /// Jacobian 存储与运算后端。
    type Jacobian: JacobianMatrix;

    /// 返回一次求解使用的初始参数快照。
    fn initial_parameters(&self) -> Result<Vec<f64>, Self::Error>;
    /// 计算当前参数的残差向量。
    fn evaluate_residuals(&self, parameters: &[f64]) -> Result<Vec<f64>, Self::Error>;
    /// 计算当前参数的 Jacobian。
    fn evaluate_jacobian(&self, parameters: &[f64]) -> Result<Self::Jacobian, Self::Error>;

    /// 交接与初始参数对应的预计算 Jacobian。
    ///
    /// 默认不提供。领域适配器若已经为尺度分析或秩诊断生成了初始
    /// Jacobian，可通过该端口把所有权交给求解器，避免首轮重复线性化。
    /// 返回值只会在一次求解开始时读取一次。
    fn take_initial_jacobian(
        &self,
        _parameters: &[f64],
    ) -> Result<Option<Self::Jacobian>, Self::Error> {
        Ok(None)
    }

    /// 返回每个残差关于全部参数的稀疏对称 Hessian。
    ///
    /// 一阶问题保持默认 `None`；精确 Newton 可用它装配
    /// `JᵀWJ + Σᵢ (Wr)ᵢHᵢ`，Gauss-Newton、LM 与 Dog-Leg 不依赖该能力。
    fn evaluate_residual_hessians(
        &self,
        _parameters: &[f64],
    ) -> Result<Option<Vec<CsrMatrix>>, Self::Error> {
        Ok(None)
    }
}

/// 使用持久工作区求解统一问题对象。
pub fn try_solve_least_squares_problem<P: LeastSquaresProblem>(
    problem: &P,
    config: &LeastSquaresConfig,
    workspace: &mut LeastSquaresWorkspace,
) -> Result<LeastSquaresResult, P::Error> {
    let initial = problem.initial_parameters()?;
    let initial_jacobian = core::cell::RefCell::new(problem.take_initial_jacobian(&initial)?);
    try_solve_least_squares_with_workspace_and_hessians(
        &initial,
        config,
        |parameters| problem.evaluate_residuals(parameters),
        |parameters| {
            if parameters == initial.as_slice()
                && let Some(jacobian) = initial_jacobian.borrow_mut().take()
            {
                return Ok(jacobian);
            }
            problem.evaluate_jacobian(parameters)
        },
        |parameters| problem.evaluate_residual_hessians(parameters),
        workspace,
    )
}

#[cfg(test)]
mod tests {
    use alloc::{vec, vec::Vec};
    use core::cell::{Cell, RefCell};

    use super::*;

    struct SeededProblem {
        evaluated_jacobians: Cell<usize>,
        initial_jacobian: RefCell<Option<Vec<Vec<f64>>>>,
    }

    impl LeastSquaresProblem for SeededProblem {
        type Error = core::convert::Infallible;
        type Jacobian = Vec<Vec<f64>>;

        fn initial_parameters(&self) -> Result<Vec<f64>, Self::Error> {
            Ok(vec![0.0])
        }

        fn evaluate_residuals(&self, _parameters: &[f64]) -> Result<Vec<f64>, Self::Error> {
            Ok(vec![0.0])
        }

        fn evaluate_jacobian(&self, _parameters: &[f64]) -> Result<Self::Jacobian, Self::Error> {
            self.evaluated_jacobians
                .set(self.evaluated_jacobians.get() + 1);
            Ok(vec![vec![1.0]])
        }

        fn take_initial_jacobian(
            &self,
            _parameters: &[f64],
        ) -> Result<Option<Self::Jacobian>, Self::Error> {
            Ok(self.initial_jacobian.borrow_mut().take())
        }
    }

    #[test]
    fn precomputed_initial_jacobian_skips_duplicate_evaluation() {
        let problem = SeededProblem {
            evaluated_jacobians: Cell::new(0),
            initial_jacobian: RefCell::new(Some(vec![vec![1.0]])),
        };
        let mut workspace = LeastSquaresWorkspace::default();

        let result = try_solve_least_squares_problem(
            &problem,
            &LeastSquaresConfig::default(),
            &mut workspace,
        )
        .expect("不可失败的问题应完成求解");

        assert_eq!(result.iterations, 0);
        assert_eq!(problem.evaluated_jacobians.get(), 0);
    }
}
