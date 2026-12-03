//! 分层求解配置、终止状态与诊断。

use alloc::vec::Vec;
use rcmg_linalg::LinearAlgebraError;

/// 非线性分层求解配置。
#[derive(Debug, Clone, PartialEq)]
pub struct HierarchicalConfig {
    /// 最大外层非线性迭代数。
    pub max_iterations: usize,
    /// 每个候选点投影回一级可行流形的最大 Newton 次数。
    pub max_retraction_iterations: usize,
    /// 一级残差无穷范数容差。
    pub primary_tolerance: f64,
    /// 缩放参数空间中的步长收敛阈值。
    pub step_tolerance: f64,
    /// 初始信赖域半径。
    pub initial_trust_radius: f64,
    /// 最小信赖域半径。
    pub minimum_trust_radius: f64,
    /// 最大信赖域半径。
    pub maximum_trust_radius: f64,
    /// 拒绝候选步后的半径缩小倍率。
    pub trust_shrink: f64,
    /// 模型可信时的半径增长倍率。
    pub trust_grow: f64,
    /// 接受模型下降比的参考阈值。
    pub acceptance_ratio: f64,
    /// SVD 相对秩判定阈值。
    pub rank_tolerance: f64,
    /// 每个参数的正物理尺度。
    pub parameter_scales: Option<Vec<f64>>,
}

impl Default for HierarchicalConfig {
    fn default() -> Self {
        Self {
            max_iterations: 80,
            max_retraction_iterations: 12,
            primary_tolerance: 1.0e-8,
            step_tolerance: 1.0e-10,
            initial_trust_radius: 1.0,
            minimum_trust_radius: 1.0e-8,
            maximum_trust_radius: 100.0,
            trust_shrink: 0.25,
            trust_grow: 2.0,
            acceptance_ratio: 0.05,
            rank_tolerance: 1.0e-12,
            parameter_scales: None,
        }
    }
}

impl HierarchicalConfig {
    pub(super) fn validate(&self, variable_count: usize) -> bool {
        self.max_iterations > 0
            && self.max_retraction_iterations > 0
            && self.primary_tolerance.is_finite()
            && self.primary_tolerance > 0.0
            && self.step_tolerance.is_finite()
            && self.step_tolerance > 0.0
            && self.minimum_trust_radius.is_finite()
            && self.initial_trust_radius.is_finite()
            && self.maximum_trust_radius.is_finite()
            && self.minimum_trust_radius > 0.0
            && self.minimum_trust_radius <= self.initial_trust_radius
            && self.initial_trust_radius <= self.maximum_trust_radius
            && self.trust_shrink > 0.0
            && self.trust_shrink < 1.0
            && self.trust_grow > 1.0
            && self.acceptance_ratio >= 0.0
            && self.acceptance_ratio < 1.0
            && self.rank_tolerance.is_finite()
            && self.rank_tolerance > 0.0
            && self.parameter_scales.as_ref().is_none_or(|scales| {
                scales.len() == variable_count
                    && scales.iter().all(|scale| scale.is_finite() && *scale > 0.0)
            })
    }
}

/// 分层求解终止原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HierarchicalTermination {
    /// 每一级残差都达到一级容差。
    ResidualConverged,
    /// 分层零空间步长已小于阈值。
    StepConverged,
    /// 信赖域收缩到下限，无法接受更多位移。
    TrustRegionExhausted,
    /// 达到最大迭代次数。
    MaxIterations,
}

/// 单轮分层求解诊断。
#[derive(Debug, Clone, PartialEq)]
pub struct HierarchicalIteration {
    /// 从零开始的迭代序号。
    pub iteration: usize,
    /// 候选前各级残差二范数。
    pub level_residual_norms: Vec<f64>,
    /// 各级投影 Jacobian 的数值秩。
    pub level_ranks: Vec<usize>,
    /// 缩放参数空间中的尝试步长。
    pub step_norm: f64,
    /// 当前信赖域半径。
    pub trust_radius: f64,
    /// 实际下降与线性预测下降之比。
    pub reduction_ratio: f64,
    /// 候选点是否被接受。
    pub accepted: bool,
    /// 候选点是否成功回到一级可行流形。
    pub retracted: bool,
}

/// 分层非线性最小二乘结果。
#[derive(Debug, Clone, PartialEq)]
pub struct HierarchicalResult {
    /// 最终参数。
    pub parameters: Vec<f64>,
    /// 最终各级残差二范数。
    pub level_residual_norms: Vec<f64>,
    /// 最后一次线性化中各级数值秩。
    pub level_ranks: Vec<usize>,
    /// 最大投影 Jacobian 条件数估计。
    pub condition_estimate: f64,
    /// 接受的候选步数。
    pub accepted_steps: usize,
    /// 拒绝的候选步数。
    pub rejected_steps: usize,
    /// 终止原因。
    pub termination: HierarchicalTermination,
    /// 逐轮诊断记录。
    pub history: Vec<HierarchicalIteration>,
}

/// 分层求解错误。
#[derive(Debug, Clone, PartialEq)]
pub enum HierarchicalSolveError<E> {
    /// 参数、层级或配置不满足契约。
    InvalidProblem,
    /// 领域问题评估失败。
    Evaluation(E),
    /// SVD 或矩阵运算失败。
    LinearAlgebra(LinearAlgebraError),
}

impl<E: core::fmt::Display> core::fmt::Display for HierarchicalSolveError<E> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidProblem => formatter.write_str("分层最小二乘问题或配置无效"),
            Self::Evaluation(error) => write!(formatter, "分层问题评估失败：{error}"),
            Self::LinearAlgebra(error) => write!(formatter, "分层线性子问题失败：{error}"),
        }
    }
}

#[cfg(feature = "std")]
impl<E: core::fmt::Debug + core::fmt::Display> std::error::Error for HierarchicalSolveError<E> {}
