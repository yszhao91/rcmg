//! 统一多体求解器的兼容门面。
//!
//! 历史版本在这里维护了一套只处理重合与距离、Jacobian 恒为零的独立 LM 实现。
//! 公开类型继续保留，但所有求解均委托 `AssemblySolver` 的解析几何残差块引擎。

use super::*;

/// 向后兼容的刚体全局求解器配置。
pub struct RigidBodySolver {
    /// LM 初始阻尼。
    pub(crate) lambda: f32,
    /// 拒绝候选步后的阻尼增长率。
    pub(crate) lambda_increase: f32,
    /// 接受候选步后的阻尼缩减率。
    pub(crate) lambda_decrease: f32,
}

impl RigidBodySolver {
    /// 创建稳定默认策略。
    pub fn new() -> Self {
        Self {
            lambda: 0.01,
            lambda_increase: 10.0,
            lambda_decrease: 0.1,
        }
    }

    /// 覆盖 LM 阻尼策略；非法值在边界处被限制为稳定范围。
    pub fn with_damping_policy(mut self, initial: f32, increase: f32, decrease: f32) -> Self {
        self.lambda = initial.max(1.0e-9);
        self.lambda_increase = increase.max(1.0);
        self.lambda_decrease = decrease.clamp(1.0e-6, 1.0);
        self
    }

    /// 使用统一解析几何残差、数值 Jacobian 和 LM 接受/拒绝策略求解。
    pub fn solve(
        &self,
        assembly: &mut Assembly,
        params: &SolverParams,
    ) -> AssemblyResult<SolverResult> {
        AssemblySolver::new()
            .with_params(params.clone())
            .solve_multibody_system_with_policy(
                assembly,
                self.lambda,
                self.lambda_increase,
                self.lambda_decrease,
            )
    }
}

impl Default for RigidBodySolver {
    fn default() -> Self {
        Self::new()
    }
}
