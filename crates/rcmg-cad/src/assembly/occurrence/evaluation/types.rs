use rcmg_geometry::CoordinateSystem;

use super::super::{
    AssemblyOccurrence, OccurrencePath, OccurrenceValidationReport,
};
use super::super::state::{
    OccurrenceStateError, OccurrenceStateValidationReport, ResolvedOccurrenceState,
};

/// 具体实例路径完成配置和层级求值后的结果。
#[derive(Debug, Clone)]
pub struct EvaluatedOccurrence {
    /// 稳定实例路径。
    pub path: OccurrencePath,
    /// occurrence 结构链接。
    pub occurrence: AssemblyOccurrence,
    /// 完成定义和路径覆写后的局部状态。
    pub state: ResolvedOccurrenceState,
    /// 从根装配坐标到当前实例的世界位姿。
    pub world_transform: CoordinateSystem,
    /// 自身或祖先是否被抑制。
    pub effective_suppressed: bool,
    /// 自身及所有祖先是否可见。
    pub effective_visible: bool,
}

impl EvaluatedOccurrence {
    /// 是否作为活动刚体候选进入装配求解。
    pub fn participates_in_solve(&self) -> bool {
        !self.effective_suppressed && self.state.participates_in_solve()
    }
}

/// occurrence 求值失败。
#[derive(Debug, Clone)]
pub enum OccurrenceEvaluationError {
    /// occurrence DAG 未通过完整性检查。
    InvalidStructure(OccurrenceValidationReport),
    /// occurrence 状态未通过完整性检查。
    InvalidState(OccurrenceStateValidationReport),
    /// 单个路径状态解析失败。
    State(OccurrenceStateError),
    /// 深度优先遍历未先产生父路径。
    MissingParent(OccurrencePath),
}
