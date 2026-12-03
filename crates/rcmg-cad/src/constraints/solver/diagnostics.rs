//! 约束求解的结构化诊断数据合同。

extern crate alloc;

use alloc::vec::Vec;

use rcmg_optim::least_squares::{HessianEvaluationSource, TerminationReason};

use super::DOFStatus;
use super::model::DEFAULT_FEASIBILITY_TOLERANCE;
use super::structural_diagnostics::ConstraintStructuralDecomposition;
use crate::constraints::EntityId;

/// Jacobian 的实际数值生成路径。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JacobianEvaluationSource {
    /// 稀疏前向自动微分。
    SparseAutomaticDifferentiation,
    /// 中心有限差分。
    CentralFiniteDifference,
    /// 同一次区域求解中先后使用了两种路径。
    Mixed,
}

/// 从首选 Jacobian 路径降级的可机器读取原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JacobianDegradationReason {
    /// 扩展 Provider 注入了尚未声明解析残差支持的约束类型。
    UnsupportedConstraint,
    /// 自动微分期间残差函数拒绝了当前状态。
    ResidualEvaluationFailure,
    /// 自动微分种子、导数或稀疏装配失败。
    AutomaticDifferentiationFailure,
}

/// 单个约束区域的 Jacobian 生成与稀疏性审计。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JacobianDiagnostic {
    /// 连通约束区域编号。
    pub region_id: usize,
    /// 配置的首选 Jacobian 生成路径。
    pub preferred_source: JacobianEvaluationSource,
    /// 本次求解实际采用的 Jacobian 生成路径。
    pub effective_source: JacobianEvaluationSource,
    /// 首选路径发生降级时的原因。
    pub degradation_reason: Option<JacobianDegradationReason>,
    /// 自动微分实际执行次数。
    pub automatic_evaluations: usize,
    /// 中心有限差分实际执行次数。
    pub finite_difference_evaluations: usize,
    /// 最近一次 Jacobian 的行数。
    pub last_row_count: usize,
    /// 最近一次 Jacobian 的列数。
    pub last_column_count: usize,
    /// 最近一次 Jacobian 的非零标量数量。
    pub last_non_zero_count: usize,
    /// 最近一次 Jacobian 的非零行块数量。
    pub last_row_block_count: usize,
    /// 最近一次 Jacobian 的非零列块数量。
    pub last_column_block_count: usize,
    /// 最近一次 Jacobian 的非零块数量。
    pub last_non_zero_block_count: usize,
    /// 稀疏符号结构重新分析次数。
    pub sparse_symbolic_analyses: usize,
    /// 稀疏符号结构复用次数。
    pub sparse_symbolic_reuses: usize,
    /// 分块求解计划重新分析次数。
    pub block_plan_analyses: usize,
    /// 分块求解计划复用次数。
    pub block_plan_reuses: usize,
    /// 成功请求分块 Schur 求解的次数。
    pub block_schur_solves: usize,
    /// 分块 Schur 路径降级至通用求解的次数。
    pub block_schur_fallbacks: usize,
}

/// 单个约束区域的二阶模型来源与降级审计。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HessianDiagnostic {
    /// 连通约束区域编号。
    pub region_id: usize,
    /// 每轮迭代请求的 Hessian 来源。
    pub sources: Vec<HessianEvaluationSource>,
    /// 成功装配并请求求解的稀疏解析 Hessian 次数。
    pub exact_evaluations: usize,
    /// 请求中心有限差分 Hessian 的次数。
    pub finite_difference_evaluations: usize,
}

/// 单约束残差摘要，可稳定映射回上层约束记录。
#[derive(Debug, Clone)]
pub struct ConstraintResidual {
    /// 求解器全局约束索引。
    pub constraint_index: usize,
    /// 所属连通区域。
    pub region_id: usize,
    /// 约束类型名。
    pub name: &'static str,
    /// 实际残差方程数。
    pub equations: usize,
    /// 残差二范数。
    pub residual: f32,
}

/// 自由度数值秩分析。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DOFAnalysis {
    /// 参与分析的总自由度数。
    pub total_dof: usize,
    /// 已由固定条件消除的自由度数。
    pub fixed_dof: usize,
    /// 约束残差方程总数。
    pub equation_count: usize,
    /// 按容差计算的 Jacobian 数值秩。
    pub jacobian_rank: usize,
    /// 数值秩分析后剩余的自由度数。
    pub remaining_dof: usize,
    /// 超出 Jacobian 数值秩的方程数。
    pub redundant_equations: usize,
    /// 根据剩余自由度与冗余量归类的约束状态。
    pub status: DOFStatus,
}

/// 单个连通约束区域的可视化诊断。
#[derive(Debug, Clone)]
pub struct RegionDiagnostic {
    /// 连通约束区域编号。
    pub region_id: usize,
    /// 区域内实体的稳定标识。
    pub entity_ids: Vec<EntityId>,
    /// 区域内约束在全局约束表中的索引。
    pub constraint_indices: Vec<usize>,
    /// 区域自由度状态。
    pub dof_status: DOFStatus,
    /// 区域最终残差二范数。
    pub residual: f32,
    /// 区域求解迭代次数。
    pub iterations: usize,
    /// 区域是否达到收敛判据。
    pub converged: bool,
    /// 区域求解终止原因。
    pub termination: TerminationReason,
    /// 区域 Jacobian 路径诊断；未装配时为空。
    pub jacobian: Option<JacobianDiagnostic>,
    /// 区域 Hessian 路径诊断；未请求二阶模型时为空。
    pub hessian: Option<HessianDiagnostic>,
}

/// CAD 冲突分析的资源和精度合同。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ConflictAnalysisObjective {
    /// 返回一个删除任意成员都会恢复可行性的冲突集。
    #[default]
    SubsetMinimal,
    /// 在预算内搜索并证明约束数量最少的冲突集。
    MinimumCardinality,
}

/// CAD 冲突分析的资源和精度合同。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConflictAnalysisOptions {
    /// 冲突集最小化目标。
    pub objective: ConflictAnalysisObjective,
    /// 判定区域可行性的残差容差。
    pub tolerance: f32,
    /// 单区域允许参与冲突隔离的最大约束数。
    pub maximum_constraints_per_region: usize,
    /// 单区域允许调用可行性判定器的最大次数。
    pub maximum_evaluations_per_region: usize,
}

impl Default for ConflictAnalysisOptions {
    fn default() -> Self {
        Self {
            objective: ConflictAnalysisObjective::SubsetMinimal,
            tolerance: DEFAULT_FEASIBILITY_TOLERANCE,
            maximum_constraints_per_region: 512,
            maximum_evaluations_per_region: 1024,
        }
    }
}

/// 单区域冲突隔离终止状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintConflictStatus {
    /// 区域在给定容差内可行。
    Feasible,
    /// 已隔离并证明目标要求的冲突集。
    Isolated,
    /// 找到冲突候选，但未完成全部最小性证明。
    PartiallyIsolated,
    /// 单个约束自身即不可行。
    IntrinsicInfeasibility,
    /// 数值求解无法可靠判定可行性。
    Indeterminate,
    /// 在完成隔离前耗尽评估预算。
    EvaluationBudgetExhausted,
}

/// 一个连通区域中经可行性 oracle 验证的冲突集合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionConflictDiagnostic {
    /// 连通约束区域编号。
    pub region_id: usize,
    /// 本区域采用的冲突集最小化目标。
    pub objective: ConflictAnalysisObjective,
    /// 本区域冲突隔离终止状态。
    pub status: ConstraintConflictStatus,
    /// 全局约束索引中的冲突成员。
    pub conflict_indices: Vec<usize>,
    /// 已证明可移除且不改变不可行性的全局约束索引。
    pub removed_indices: Vec<usize>,
    /// 数值求解无法判定、因而被保守保留的全局约束索引。
    pub indeterminate_indices: Vec<usize>,
    /// 本区域实际调用可行性判定器的次数。
    pub evaluations: usize,
    /// 是否已证明冲突集满足子集最小性。
    pub minimality_proven: bool,
    /// 请求最小基数目标时，是否排除了所有更小冲突集。
    pub cardinality_proven: bool,
}

/// 全系统按连通区域组织的冲突隔离报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstraintConflictAnalysis {
    /// 全局冲突集最小化目标。
    pub objective: ConflictAnalysisObjective,
    /// 按连通区域组织的冲突诊断。
    pub regions: Vec<RegionConflictDiagnostic>,
    /// 全部区域累计的可行性评估次数。
    pub evaluations: usize,
    /// 所有不可行区域是否都证明了子集最小性。
    pub complete: bool,
}

/// 一条 CAD 约束在分组 Jacobian 中的秩贡献。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstraintRankContribution {
    /// 约束在全局约束表中的索引。
    pub constraint_index: usize,
    /// 该约束贡献的残差方程数。
    pub equation_count: usize,
    /// 该约束新增的独立方程数。
    pub independent_equations: usize,
    /// 该约束中未增加数值秩的方程数。
    pub redundant_equations: usize,
}

/// CAD 约束分组秩、完全冗余与部分冗余报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConstraintRedundancyAnalysis {
    /// 分组 Jacobian 的数值秩。
    pub rank: usize,
    /// 参与分析的残差方程总数。
    pub equation_count: usize,
    /// 秩分析后剩余的自由度数。
    pub remaining_dof: usize,
    /// 未增加数值秩的方程总数。
    pub redundant_equations: usize,
    /// 所有方程均贡献独立秩的约束索引。
    pub independent_constraint_indices: Vec<usize>,
    /// 所有方程均冗余的约束索引。
    pub redundant_constraint_indices: Vec<usize>,
    /// 同时包含独立与冗余方程的约束索引。
    pub partially_redundant_constraint_indices: Vec<usize>,
    /// 每条约束的逐项秩贡献。
    pub contributions: Vec<ConstraintRankContribution>,
    /// 与数值秩并列的 DM 结构分解，不替代尺度和奇异性诊断。
    pub structural: ConstraintStructuralDecomposition,
}
