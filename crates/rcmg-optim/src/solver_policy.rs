//! 跨 CAD、机构和通用优化共享的自动求解策略。

use crate::least_squares::LeastSquaresMethod;

/// 调用方表达的求解意图，不暴露具体数值算法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolveIntent {
    /// 交互拖动，优先稳定、连续且低延迟的步骤。
    InteractiveDrag,
    /// 交互创建或编辑约束，要求在 UI 帧预算外快速结束。
    InteractiveEdit,
    /// 参数或拓扑变化后的确定性重建。
    Rebuild,
    /// 需要更完整秩与局部二阶信息的诊断求解。
    Diagnostic,
    /// 前序步骤失败后的保守恢复。
    Recovery,
}

impl SolveIntent {
    /// 是否属于不能执行全局冲突隔离等重诊断的交互路径。
    pub const fn is_interactive(self) -> bool {
        matches!(self, Self::InteractiveDrag | Self::InteractiveEdit)
    }
}

/// 当前线性化问题的数值画像。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SolverProblemProfile {
    /// 自变量数量。
    pub variable_count: usize,
    /// 残差方程数量。
    pub residual_count: usize,
    /// 当前 Jacobian 或正规矩阵数值秩。
    pub numerical_rank: usize,
    /// 当前无量纲条件性估计。
    pub condition_estimate: f64,
    /// 当前求解已拒绝的步骤数量。
    pub rejected_steps: usize,
}

/// 自动策略选择原因，可直接进入求解报告。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolverSelectionReason {
    /// 调用方使用了专家级显式覆盖。
    ExplicitOverride,
    /// 问题包含严格优先级目标，使用零空间分层与可行流形回缩。
    HierarchicalPriority,
    /// 交互意图选择信赖域 Dog-Leg。
    InteractiveTrustRegion,
    /// 小型方阵诊断选择 Newton。
    SmallSquareDiagnostic,
    /// 满秩且条件良好的最小二乘选择 Gauss-Newton。
    WellConditionedLeastSquares,
    /// 欠秩问题选择带阻尼的 LM。
    RankDeficient,
    /// 病态问题选择带阻尼的 LM。
    IllConditioned,
    /// 连续拒绝步骤后切换到恢复策略。
    RejectedStepRecovery,
    /// 线性子问题失败后回退到 LM。
    NumericalFailureFallback,
    /// 非下降方向回退到梯度下降。
    NonDescentFallback,
}

/// 一次可审计的算法决策。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SolverDecision {
    /// 实际选择的数值方法。
    pub method: LeastSquaresMethod,
    /// 选择原因。
    pub reason: SolverSelectionReason,
}

impl SolverDecision {
    /// 构造专家级显式算法覆盖。
    pub const fn explicit(method: LeastSquaresMethod) -> Self {
        Self {
            method,
            reason: SolverSelectionReason::ExplicitOverride,
        }
    }
}

/// 自动数值策略阈值。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutomaticSolverPolicy {
    /// 超过该条件估计时视为病态。
    pub ill_conditioned_threshold: f64,
    /// 连续拒绝达到该数量后进入恢复策略。
    pub recovery_rejection_threshold: usize,
    /// Diagnostic 意图允许数值 Newton 的最大变量数。
    pub diagnostic_newton_limit: usize,
}

impl Default for AutomaticSolverPolicy {
    fn default() -> Self {
        Self {
            ill_conditioned_threshold: 1.0e10,
            recovery_rejection_threshold: 3,
            diagnostic_newton_limit: 24,
        }
    }
}

impl AutomaticSolverPolicy {
    /// 根据意图、秩、条件数和迭代历史选择算法。
    pub fn select(&self, intent: SolveIntent, profile: SolverProblemProfile) -> SolverDecision {
        if intent == SolveIntent::Recovery
            || profile.rejected_steps >= self.recovery_rejection_threshold
        {
            return SolverDecision {
                method: LeastSquaresMethod::LevenbergMarquardt,
                reason: SolverSelectionReason::RejectedStepRecovery,
            };
        }
        let expected_rank = profile.variable_count.min(profile.residual_count);
        if profile.numerical_rank < expected_rank {
            return SolverDecision {
                method: LeastSquaresMethod::LevenbergMarquardt,
                reason: SolverSelectionReason::RankDeficient,
            };
        }
        if !profile.condition_estimate.is_finite()
            || profile.condition_estimate >= self.ill_conditioned_threshold
        {
            return SolverDecision {
                method: LeastSquaresMethod::LevenbergMarquardt,
                reason: SolverSelectionReason::IllConditioned,
            };
        }
        if intent.is_interactive() {
            return SolverDecision {
                method: LeastSquaresMethod::DogLeg,
                reason: SolverSelectionReason::InteractiveTrustRegion,
            };
        }
        if intent == SolveIntent::Diagnostic
            && profile.variable_count == profile.residual_count
            && profile.variable_count <= self.diagnostic_newton_limit
        {
            return SolverDecision {
                method: LeastSquaresMethod::Newton,
                reason: SolverSelectionReason::SmallSquareDiagnostic,
            };
        }
        if profile.residual_count >= profile.variable_count {
            SolverDecision {
                method: LeastSquaresMethod::GaussNewton,
                reason: SolverSelectionReason::WellConditionedLeastSquares,
            }
        } else {
            SolverDecision {
                method: LeastSquaresMethod::DogLeg,
                reason: SolverSelectionReason::InteractiveTrustRegion,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(rank: usize, condition: f64) -> SolverProblemProfile {
        SolverProblemProfile {
            variable_count: 4,
            residual_count: 6,
            numerical_rank: rank,
            condition_estimate: condition,
            rejected_steps: 0,
        }
    }

    #[test]
    fn chooses_intent_and_condition_aware_methods() {
        let policy = AutomaticSolverPolicy::default();
        assert_eq!(
            policy
                .select(SolveIntent::InteractiveDrag, profile(4, 20.0))
                .method,
            LeastSquaresMethod::DogLeg
        );
        assert_eq!(
            policy.select(SolveIntent::Rebuild, profile(4, 20.0)).method,
            LeastSquaresMethod::GaussNewton
        );
        assert_eq!(
            policy.select(SolveIntent::Rebuild, profile(3, 20.0)).method,
            LeastSquaresMethod::LevenbergMarquardt
        );
        assert_eq!(
            policy
                .select(SolveIntent::Rebuild, profile(4, f64::INFINITY))
                .method,
            LeastSquaresMethod::LevenbergMarquardt
        );
    }
}
