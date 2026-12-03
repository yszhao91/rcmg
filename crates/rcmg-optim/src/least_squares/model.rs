//! 非线性最小二乘的配置、诊断与结果模型。

use alloc::vec::Vec;

use super::RobustLoss;
use crate::solver_policy::{SolveIntent, SolverSelectionReason};

/// 非线性最小二乘步长算法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeastSquaresMethod {
    /// 优先使用 Dog-Leg，奇异时自动回退到 LM。
    Auto,
    /// 严格优先级零空间求解；仅由分层问题入口产生，不是普通最小二乘覆盖项。
    Hierarchical,
    /// 使用精确逐残差 Hessian，缺失时回退数值 Hessian 的 Newton 法。
    Newton,
    /// Gauss-Newton 法。
    GaussNewton,
    /// Levenberg-Marquardt 法。
    LevenbergMarquardt,
    /// Powell Dog-Leg 信赖域法。
    DogLeg,
    /// 带 Armijo 回溯的梯度下降。
    GradientDescent,
}

/// 求解终止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TerminationReason {
    /// 加权残差二范数不大于残差容差，目标方程已在规定精度内满足。
    ResidualConverged,
    /// 代价函数梯度的无穷范数不大于梯度容差，达到一阶驻点条件。
    GradientConverged,
    /// 本轮参数增量的缩放二范数不大于步长容差，继续迭代已无有效位移。
    StepConverged,
    /// 相邻已接受迭代的代价变化不大于代价容差，目标值已稳定。
    CostConverged,
    /// 已执行配置允许的最大迭代次数，但尚未满足其他收敛条件。
    MaxIterations,
    /// 问题维度、初值、尺度或模型求值不满足求解器输入契约。
    InvalidProblem,
    /// 线性子问题、导数求值或迭代状态出现无法恢复的数值故障。
    NumericalFailure,
}

/// 单轮迭代使用的 Hessian 模型来源。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HessianEvaluationSource {
    /// 当前方法或当前迭代不需要显式评估残差的二阶导数。
    NotRequested,
    /// Hessian 修正项来自逐残差稀疏自动微分，保留模型的精确二阶信息。
    SparseAutomaticDifferentiation,
    /// Hessian 修正项来自梯度的中心有限差分，是缺少精确二阶信息时的数值回退。
    CentralFiniteDifference,
}

/// 求解配置。
#[derive(Debug, Clone)]
pub struct LeastSquaresConfig {
    /// 非线性步长构造方法；`Auto` 允许策略层依据问题状态选择并回退。
    pub method: LeastSquaresMethod,
    /// 求解意图，用于向统一策略层表达交互、重建等时延与稳健性偏好。
    pub intent: SolveIntent,
    /// 允许执行的最大非线性迭代次数，单位为次。
    pub max_iterations: usize,
    /// 加权残差二范数的收敛阈值，单位与归一化后的残差一致。
    pub residual_tolerance: f64,
    /// 代价函数对缩放参数梯度无穷范数的收敛阈值，位于归一化参数空间。
    pub gradient_tolerance: f64,
    /// 缩放参数增量二范数的收敛阈值，位于归一化参数空间。
    pub step_tolerance: f64,
    /// 相邻已接受迭代代价绝对变化的收敛阈值，单位为加权残差平方。
    pub cost_tolerance: f64,
    /// 单轮参数步长的缩放二范数上限，位于归一化参数空间。
    pub max_step: f64,
    /// Levenberg-Marquardt 等阻尼方法的初始非负阻尼系数，无量纲。
    pub initial_damping: f64,
    /// Dog-Leg 等信赖域方法的初始半径，位于归一化参数空间。
    pub initial_trust_radius: f64,
    /// 加入正规方程对角线的非负正则化强度，无量纲。
    pub regularization: f64,
    /// 数值导数相对于参数尺度采用的有限差分基准步长，无量纲。
    pub finite_difference_step: f64,
    /// 每个参数的正尺度，用于把物理参数映射到无量纲求解空间；长度必须等于参数数目。
    pub parameter_scales: Option<Vec<f64>>,
    /// 未显式提供参数尺度时，是否依据局部 Jacobian 自动估计正尺度。
    pub automatic_parameter_scaling: bool,
    /// 逐残差乘法尺度，用于统一不同物理单位和权重；长度必须等于残差数目。
    pub residual_scales: Option<Vec<f64>>,
    /// 作用于已缩放残差的稳健 M-estimator，用于抑制离群观测。
    pub robust_loss: RobustLoss,
}

impl Default for LeastSquaresConfig {
    fn default() -> Self {
        Self {
            method: LeastSquaresMethod::Auto,
            intent: SolveIntent::Rebuild,
            max_iterations: 120,
            residual_tolerance: 1.0e-8,
            gradient_tolerance: 1.0e-9,
            step_tolerance: 1.0e-10,
            cost_tolerance: 1.0e-12,
            max_step: 1.0,
            initial_damping: 1.0e-3,
            initial_trust_radius: 1.0,
            regularization: 1.0e-10,
            finite_difference_step: 1.0e-6,
            parameter_scales: None,
            automatic_parameter_scaling: true,
            residual_scales: None,
            robust_loss: RobustLoss::None,
        }
    }
}

/// 单轮求解诊断。
#[derive(Debug, Clone)]
pub struct IterationRecord {
    /// 从零开始的非线性迭代序号，单位为次。
    pub iteration: usize,
    /// 本轮候选状态的稳健加权代价，通常为各残差损失之和。
    pub cost: f64,
    /// 本轮状态的稳健加权残差二范数，单位与归一化后的残差一致。
    pub residual_norm: f64,
    /// 代价函数对缩放参数梯度的无穷范数，位于归一化参数空间。
    pub gradient_norm: f64,
    /// 本轮候选参数增量的缩放二范数，位于归一化参数空间。
    pub step_norm: f64,
    /// 候选步是否通过下降比或线搜索准则并提交为当前状态。
    pub accepted: bool,
    /// 本轮实际采用的步长算法；自动策略选择后记录具体方法而非仅记录请求值。
    pub method: LeastSquaresMethod,
    /// 本轮 Newton 修正所采用的 Hessian 信息来源。
    pub hessian_source: HessianEvaluationSource,
    /// 统一求解策略选择或回退到该方法的可审计原因。
    pub selection_reason: SolverSelectionReason,
    /// 本轮线性化系统的估计数值秩，单位为独立方向数。
    pub linear_rank: usize,
    /// 本轮线性化系统的条件数估计；无量纲，值越大表示病态程度越高。
    pub linear_condition_estimate: f64,
}

/// 非线性最小二乘结果及可观测求解统计。
#[derive(Debug, Clone)]
pub struct LeastSquaresResult {
    /// 终止时的参数向量，顺序和物理单位与问题定义一致。
    pub parameters: Vec<f64>,
    /// 终止状态的稳健加权残差二范数，单位与归一化后的残差一致。
    pub residual_norm: f64,
    /// 终止状态的稳健加权代价，通常为各残差损失之和。
    pub cost: f64,
    /// 实际执行的非线性迭代总数，单位为次。
    pub iterations: usize,
    /// 满足接受准则并更新参数状态的步数，单位为次。
    pub accepted_steps: usize,
    /// 未满足接受准则而被丢弃的候选步数，单位为次。
    pub rejected_steps: usize,
    /// 求解停止的规范化原因。
    pub termination: TerminationReason,
    /// 按执行顺序保存的逐轮诊断记录，用于分析收敛、回退和病态问题。
    pub history: Vec<IterationRecord>,
    /// 最终线性化系统的估计数值秩，单位为独立方向数。
    pub final_linear_rank: usize,
    /// 最终线性化系统的条件数估计；无量纲，非有限值表示无法可靠估计。
    pub final_condition_estimate: f64,
    /// 稀疏线性系统执行符号结构分析的累计次数，单位为次。
    pub sparse_symbolic_analyses: usize,
    /// 稀疏线性系统复用既有符号结构的累计次数，单位为次。
    pub sparse_symbolic_reuses: usize,
    /// 块结构线性求解计划重新分析的累计次数，单位为次。
    pub block_plan_analyses: usize,
    /// 块结构线性求解计划复用的累计次数，单位为次。
    pub block_plan_reuses: usize,
    /// 成功采用块 Schur 补消元路径的累计次数，单位为次。
    pub block_schur_solves: usize,
    /// 块 Schur 路径不可用并回退到通用线性求解器的累计次数，单位为次。
    pub block_schur_fallbacks: usize,
    /// 使用逐残差精确二阶导数构造 Hessian 修正项的累计次数，单位为次。
    pub exact_hessian_evaluations: usize,
    /// 使用中心有限差分构造 Hessian 修正项的累计次数，单位为次。
    pub finite_difference_hessian_evaluations: usize,
}

impl LeastSquaresResult {
    /// 是否达到任一收敛条件。
    pub fn converged(&self) -> bool {
        matches!(
            self.termination,
            TerminationReason::ResidualConverged
                | TerminationReason::GradientConverged
                | TerminationReason::StepConverged
                | TerminationReason::CostConverged
        )
    }
}
