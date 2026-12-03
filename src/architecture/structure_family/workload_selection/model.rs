//! 结构选择器的公共契约模型。

use super::super::workload_profile::{
    StructureBackendCandidate, StructureCorrectnessClass, StructureMutationPattern,
    StructureWorkloadProfile,
};

/// 后端在当前构建中的交付状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureBackendDelivery {
    /// 已实现并可用于生产路径。
    Available,
    /// 已实现但仍需更多生产验证。
    Experimental,
    /// 已进入计划但没有可调用实现。
    Planned,
    /// 当前构建明确禁用。
    Unavailable,
}

/// 叶 crate 向统一策略层提交的后端事实。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureBackendState {
    /// 必须与工作负载画像中的后端标识一致。
    pub backend_id: &'static str,
    /// 当前交付状态。
    pub delivery: StructureBackendDelivery,
    /// 支持的数据更新模型。
    pub mutation_models: &'static [StructureMutationPattern],
    /// 支持的正确性等级。
    pub correctness_classes: &'static [StructureCorrectnessClass],
    /// 支持的最大维数；`None` 表示不以欧氏维数描述。
    pub maximum_dimension: Option<u8>,
    /// 是否支持真正的外存分页，而不只是序列化。
    pub supports_out_of_core: bool,
    /// 并行执行时是否仍保证确定性结果。
    pub deterministic: bool,
    /// 是否提供并行构建或并行查询路径。
    pub parallel: bool,
    /// 后端质量基准分，可由基准与成熟度维护。
    pub baseline_score: i32,
}

/// 一次选择所需的运行时上下文。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StructureSelectionContext {
    /// 预计被索引的对象数量。
    pub object_count: u64,
    /// 问题维数；非欧氏问题使用 `None`。
    pub dimensionality: Option<u8>,
    /// 单次工作周期内发生更新的对象比例，范围为 `[0, 1]`。
    pub mutation_ratio: f64,
    /// 查询次数与更新次数的比值。
    pub query_to_update_ratio: f64,
    /// 可供该结构使用的内存预算。
    pub memory_budget_bytes: Option<u64>,
    /// 是否必须支持超出内存的数据规模。
    pub out_of_core_required: bool,
    /// 是否要求跨线程和跨运行结果确定。
    pub deterministic_required: bool,
    /// 可用并行工作线程数量。
    pub parallelism: u16,
}

impl Default for StructureSelectionContext {
    fn default() -> Self {
        Self {
            object_count: 0,
            dimensionality: None,
            mutation_ratio: 0.0,
            query_to_update_ratio: 1.0,
            memory_budget_bytes: None,
            out_of_core_required: false,
            deterministic_required: true,
            parallelism: 1,
        }
    }
}

/// 叶模块可追加的领域评分结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructurePolicyDecision {
    /// 接受候选，并调整统一基准分。
    Accept {
        /// 可正可负的评分增量。
        score_delta: i32,
        /// 面向诊断输出的评分依据。
        reason: String,
    },
    /// 因领域条件不满足而拒绝候选。
    Reject {
        /// 面向诊断输出的拒绝依据。
        reason: String,
    },
}

/// 叶模块的可插拔选择策略。
pub trait StructureSelectionPolicy {
    /// 对一个已经通过通用能力检查的候选追加评分或拒绝。
    fn evaluate(
        &self,
        profile: &StructureWorkloadProfile,
        candidate: &StructureBackendCandidate,
        state: &StructureBackendState,
        context: &StructureSelectionContext,
    ) -> StructurePolicyDecision;
}

/// 单个后端的完整评估记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureBackendAssessment {
    /// 后端稳定标识。
    pub backend_id: &'static str,
    /// 是否来自首选列表而非退化列表。
    pub preferred: bool,
    /// 最终分数；被拒绝时为 `None`。
    pub score: Option<i32>,
    /// 所有通用检查和领域策略产生的依据。
    pub reasons: Vec<String>,
}

/// 统一结构选择结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureSelectionResult {
    /// 工作负载画像标识。
    pub workload_id: &'static str,
    /// 最终选中的后端标识。
    pub selected_backend_id: &'static str,
    /// 按分数和稳定标识确定性排序的全部评估记录。
    pub assessments: Vec<StructureBackendAssessment>,
}

/// 组合计划中一个结构族角色的选择结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructurePlanStage {
    /// 根结构目录中的稳定族标识。
    pub family_id: &'static str,
    /// 当前可用的最佳后端；没有兼容实现时为 `None`。
    pub selected_backend_id: Option<&'static str>,
    /// 该角色下全部候选的确定性评估记录。
    pub assessments: Vec<StructureBackendAssessment>,
}

/// 一个工作负载所需全部正交结构角色的组合计划。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureSelectionPlan {
    /// 工作负载画像标识。
    pub workload_id: &'static str,
    /// 是否每个必需结构族都有兼容后端。
    pub complete: bool,
    /// 按画像声明顺序排列的结构族角色。
    pub stages: Vec<StructurePlanStage>,
}

/// 统一选择失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructureSelectionError {
    /// 工作负载画像不存在。
    UnknownWorkload(String),
    /// 所有候选均不可用或不满足要求。
    NoCompatibleBackend {
        /// 请求的画像标识。
        workload_id: String,
        /// 仍返回评估记录，便于 CLI 和 AI 诊断。
        assessments: Vec<StructureBackendAssessment>,
    },
}
