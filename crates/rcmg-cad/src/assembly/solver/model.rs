//! 装配求解策略、配置、结果与自由度诊断模型。

use super::*;

/// 装配约束的整体求解组织策略。
#[derive(Debug, PartialEq, Eq)]
pub enum SolverStrategy {
    /// 顺序求解（按配合顺序）
    Sequential,

    /// 同时求解（全局优化）
    Simultaneous,

    /// 层级求解（子装配体优先）
    Hierarchical,

    /// PGS 迭代求解器（仅当启用 pgs-solver 特性时可用）
    #[cfg(feature = "pgs-solver")]
    PGS,
}

/// 求解器参数
#[derive(Debug, Clone)]
pub struct SolverParams {
    /// 最大迭代次数
    pub max_iterations: usize,

    /// 收敛容差
    pub tolerance: f32,

    /// 松弛因子（0.0-1.0）
    pub relaxation: f32,

    /// 是否使用数值微分
    pub use_numerical_jacobian: bool,

    /// 数值微分步长
    pub numerical_step: f32,

    /// 是否禁止为缺失的配合引用生成占位几何。
    pub require_resolved_geometry: bool,
}

impl Default for SolverParams {
    fn default() -> Self {
        Self {
            max_iterations: 100,
            tolerance: 1e-6,
            relaxation: 0.5,
            use_numerical_jacobian: true,
            numerical_step: 1e-6,
            require_resolved_geometry: false,
        }
    }
}

/// 求解结果
#[derive(Debug, Clone)]
pub struct SolverResult {
    /// 是否收敛
    pub converged: bool,

    /// 迭代次数
    pub iterations: usize,

    /// 最大残差
    pub max_residual: f32,

    /// 组件变换（求解后的位姿）
    pub component_transforms: BTreeMap<ComponentId, CoordinateSystem>,

    /// 本次求解实际采用的尺度感知容差，禁止静默放宽请求值。
    pub tolerance: SolverToleranceReport,
}

/// 装配求解的显式数值容差来源。
#[derive(Debug, Clone, Copy)]
pub struct SolverToleranceReport {
    /// 调用方请求的绝对容差。
    pub requested_absolute: f32,
    /// 当前装配平移坐标的最大绝对尺度。
    pub coordinate_scale: f32,
    /// 由 f32 表示能力推导出的舍入误差地板。
    pub numerical_floor: f32,
    /// 实际收敛阈值，为请求值和数值地板的较大者。
    pub effective: f32,
}

/// 自由度分析结果
#[derive(Debug, Clone)]
pub struct DOFAnalysis {
    /// 总自由度
    pub total_dof: usize,

    /// 约束的自由度
    pub constrained_dof: usize,

    /// 剩余自由度
    pub remaining_dof: usize,

    /// 自由度状态
    pub status: DOFStatus,

    /// 有效约束数（矩阵秩）
    pub rank: usize,

    /// 约束总数
    pub constraint_count: usize,

    /// 展开后的标量约束方程数量。
    pub equation_count: usize,

    /// 冗余约束索引列表
    pub redundant_constraints: Vec<usize>,

    /// 独立约束索引列表
    pub independent_constraints: Vec<usize>,

    /// 实际进入秩分析的稳定约束 ID，顺序与分析矩阵一致。
    pub constraint_ids: Vec<u64>,

    /// 可移除而不降低秩的稳定约束 ID。
    pub redundant_constraint_ids: Vec<u64>,

    /// 构成当前行空间基的稳定约束 ID。
    pub independent_constraint_ids: Vec<u64>,

    /// 造成当前线性化系统不一致的稳定约束 ID。
    pub conflicting_constraint_ids: Vec<u64>,

    /// 过约束程度
    pub overconstraint_degree: usize,

    /// 欠约束程度
    pub underconstraint_degree: usize,

    /// 使用的数值秩分析方法。
    pub method_used: Option<RankAnalysisMethod>,

    /// 使用 SVD 时得到的奇异值。
    pub singular_values: Option<Vec<f32>>,

    /// 使用 SVD 时得到的有效条件数。
    pub condition_number: Option<f32>,

    /// SVD 秩判定使用的实际阈值。
    pub rank_threshold: f32,

    /// 当前状态下最大的绝对残差。
    pub max_residual: f32,

    /// SVD 分解是否在扫描预算内收敛。
    pub decomposition_converged: bool,
}

impl DOFAnalysis {
    /// 检查是否存在过约束
    pub fn is_overconstrained(&self) -> bool {
        self.overconstraint_degree > 0
    }

    /// 检查是否存在欠约束
    pub fn is_underconstrained(&self) -> bool {
        self.underconstraint_degree > 0
    }

    /// 检查是否完全约束
    pub fn is_fully_constrained(&self) -> bool {
        self.remaining_dof == 0 && self.overconstraint_degree == 0
    }
}

/// 自由度状态
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DOFStatus {
    /// 完全约束（自由度 = 0）
    FullyConstrained,

    /// 欠约束（自由度 > 0）
    UnderConstrained(usize),

    /// 过约束（冲突）
    OverConstrained(usize),
}
