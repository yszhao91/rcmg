//! 约束优化配置、边界与诊断报告。

use alloc::vec::Vec;

/// 约束优化方法。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstrainedMethod {
    /// 带活动不等式集和 BFGS Hessian 的序列二次规划。
    SequentialQuadraticProgramming,
    /// Powell-Hestenes-Rockafellar 增广拉格朗日与投影 BFGS。
    AugmentedLagrangian,
}

/// 变量上下界。无界方向使用对应正负无穷值。
#[derive(Debug, Clone, PartialEq)]
pub struct VariableBounds {
    /// 下界。
    pub lower: Vec<f64>,
    /// 上界。
    pub upper: Vec<f64>,
}

impl VariableBounds {
    /// 创建全无界变量。
    pub fn unbounded(variable_count: usize) -> Self {
        Self {
            lower: alloc::vec![f64::NEG_INFINITY; variable_count],
            upper: alloc::vec![f64::INFINITY; variable_count],
        }
    }

    pub(super) fn validate(&self, count: usize) -> bool {
        self.lower.len() == count
            && self.upper.len() == count
            && self
                .lower
                .iter()
                .zip(&self.upper)
                .all(|(lower, upper)| !lower.is_nan() && !upper.is_nan() && lower <= upper)
    }

    pub(super) fn project(&self, values: &mut [f64]) {
        for ((value, lower), upper) in values.iter_mut().zip(&self.lower).zip(&self.upper) {
            *value = value.max(*lower).min(*upper);
        }
    }
}

/// 约束优化配置。
#[derive(Debug, Clone, PartialEq)]
pub struct ConstrainedConfig {
    /// 求解方法。
    pub method: ConstrainedMethod,
    /// 最大迭代次数。
    pub max_iterations: usize,
    /// 原始可行性无穷范数阈值。
    pub feasibility_tolerance: f64,
    /// 拉格朗日梯度无穷范数阈值。
    pub gradient_tolerance: f64,
    /// 变量步长阈值。
    pub step_tolerance: f64,
    /// 不等式进入活动集的距离。
    pub active_set_tolerance: f64,
    /// Hessian 和 KKT 对角正则量。
    pub regularization: f64,
    /// SQP 精确罚函数初始系数。
    pub merit_penalty: f64,
    /// 增广拉格朗日初始罚因子。
    pub initial_penalty: f64,
    /// 可行性改善不足时的罚因子增长倍率。
    pub penalty_growth: f64,
    /// Armijo 常数。
    pub armijo: f64,
    /// 回溯步长收缩倍率。
    pub line_search_contraction: f64,
    /// 最小线搜索倍率。
    pub minimum_step_scale: f64,
}

impl Default for ConstrainedConfig {
    fn default() -> Self {
        Self {
            method: ConstrainedMethod::SequentialQuadraticProgramming,
            max_iterations: 120,
            feasibility_tolerance: 1.0e-8,
            gradient_tolerance: 1.0e-8,
            step_tolerance: 1.0e-10,
            active_set_tolerance: 1.0e-6,
            regularization: 1.0e-10,
            merit_penalty: 10.0,
            initial_penalty: 10.0,
            penalty_growth: 10.0,
            armijo: 1.0e-4,
            line_search_contraction: 0.5,
            minimum_step_scale: 1.0e-8,
        }
    }
}

impl ConstrainedConfig {
    pub(super) fn valid(&self) -> bool {
        self.max_iterations > 0
            && [
                self.feasibility_tolerance,
                self.gradient_tolerance,
                self.step_tolerance,
                self.active_set_tolerance,
                self.regularization,
                self.merit_penalty,
                self.initial_penalty,
                self.penalty_growth,
                self.armijo,
                self.line_search_contraction,
                self.minimum_step_scale,
            ]
            .into_iter()
            .all(|value| value.is_finite() && value > 0.0)
            && self.penalty_growth > 1.0
            && self.armijo < 1.0
            && self.line_search_contraction < 1.0
            && self.minimum_step_scale < 1.0
    }
}

/// 终止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstrainedTermination {
    /// KKT 与原始可行性同时收敛。
    Converged,
    /// 可行步长低于阈值。
    StepConverged,
    /// 达到最大迭代次数。
    MaxIterations,
}

/// 单轮约束优化诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct ConstrainedIteration {
    /// 迭代序号。
    pub iteration: usize,
    /// 目标值。
    pub objective: f64,
    /// 原始可行性无穷范数。
    pub feasibility: f64,
    /// 拉格朗日或增广梯度无穷范数。
    pub gradient_norm: f64,
    /// 尝试步长二范数。
    pub step_norm: f64,
    /// 实际接受的线搜索倍率。
    pub step_scale: f64,
    /// 当前罚因子。
    pub penalty: f64,
    /// 当前活动不等式数量。
    pub active_inequalities: usize,
    /// KKT 线性系统数值秩。
    pub linear_rank: usize,
    /// KKT 线性系统条件性估计。
    pub linear_condition_estimate: f64,
}

/// 约束优化结果。
#[derive(Debug, Clone, PartialEq)]
pub struct ConstrainedResult {
    /// 最终变量。
    pub variables: Vec<f64>,
    /// 最终目标值。
    pub objective: f64,
    /// 最终原始可行性。
    pub feasibility: f64,
    /// 最终拉格朗日梯度范数。
    pub gradient_norm: f64,
    /// 等式乘子。
    pub equality_multipliers: Vec<f64>,
    /// 不等式乘子。
    pub inequality_multipliers: Vec<f64>,
    /// 最大互补残差。
    pub complementarity: f64,
    /// 终止原因。
    pub termination: ConstrainedTermination,
    /// 迭代诊断。
    pub history: Vec<ConstrainedIteration>,
}

/// 求解建立或评估错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstrainedSolveError {
    /// 初值、边界或配置无效。
    InvalidProblem,
    /// 用户评估失败。
    EvaluationFailed,
    /// KKT 或 BFGS 线性系统失败。
    LinearSolveFailed,
    /// 线搜索无法获得有限下降点。
    LineSearchFailed,
}

impl core::fmt::Display for ConstrainedSolveError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidProblem => write!(formatter, "约束优化问题、初值、边界或配置无效"),
            Self::EvaluationFailed => write!(formatter, "约束优化问题求值失败"),
            Self::LinearSolveFailed => write!(formatter, "约束优化线性子问题求解失败"),
            Self::LineSearchFailed => write!(formatter, "约束优化线搜索无法获得下降点"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for ConstrainedSolveError {}
