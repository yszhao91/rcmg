//! 擦除能力、预算和完整诊断；不再以仅共面单边作为编辑白名单。
use super::super::{DirectBodyEvolution, DirectBodySource, DirectBodySourceError};
use alloc::{boxed::Box, string::String, vec::Vec};
use core::fmt;
/// 单事件来源及目标预算，先于decode与候选分配检查。
#[derive(Debug, Clone, Copy)]
pub struct DirectBodyEraseBudget {
    /// 六层表/pcurve/roots/解析支撑及全部成员关联总数。
    pub max_source_elements: usize,
    /// 稳定边请求上限；重复目标只删一次。
    pub max_selected_edges: usize,
}
impl Default for DirectBodyEraseBudget {
    fn default() -> Self {
        Self {
            max_source_elements: 100_000,
            max_selected_edges: 128,
        }
    }
}
/// 六种稳定拓扑元素同一事件的源/目标预算；不是单边擦除额度的别名。
#[derive(Debug, Clone, Copy)]
pub struct DirectBodyElementEraseBudget {
    /// 六层表、参数关联、根与成员引用总数。
    pub max_source_elements: usize,
    /// 原始选择请求数上限，含去重前重复项。
    pub max_selected_elements: usize,
}
impl Default for DirectBodyElementEraseBudget {
    fn default() -> Self {
        Self {
            max_source_elements: 100_000,
            max_selected_elements: 128,
        }
    }
}
/// 同一作者定义的完整候选；发布仍走宿主原历史/Writer事务。
#[derive(Debug, Clone)]
pub struct DirectBodyEraseChange {
    /// 唯一作者来源，合法空作者仍保所属Entity。
    pub source: DirectBodySource,
    /// 实际删除的稳定边，含显式Vertex/容器的合法级联，不含其它开放残线。
    pub removed_edges: Vec<String>,
    /// 合面恰有一个结果时的兼容字段；零/多个时None。
    pub primary_face: Option<String>,
    /// 全部真实合面Face，不以幸存任意Face冒充新结果。
    pub primary_faces: Vec<String>,
    /// 完整拓扑身份演化；未变线/面/孔保持旧ID。
    pub evolution: DirectBodyEvolution,
}
/// 完整失败，不能部分发布或降级删除所属Entity。
#[derive(Debug, Clone)]
pub enum DirectBodyEraseError {
    /// 原codec完整诊断。
    Source(Box<DirectBodySourceError>),
    /// 不允许空请求隐式清理。
    EmptySelection,
    /// 源或目标数量预算不足。
    Budget,
    /// 唯一公共拓扑计划诊断。
    Topology(rcmg_topo::BRepEdgeEraseError),
    /// 原公共六层元素依赖/根计划诊断。
    ElementTopology(rcmg_topo::BRepElementEraseError),
    /// 原参数面域闭环角色未获证。
    BoundaryDomain(rcmg_topo::PCurveDomainError),
}
impl From<DirectBodySourceError> for DirectBodyEraseError {
    fn from(value: DirectBodySourceError) -> Self {
        Self::Source(Box::new(value))
    }
}
impl fmt::Display for DirectBodyEraseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source(e) => write!(f, "直接删边来源被拒绝: {e}"),
            Self::EmptySelection => f.write_str("删边必须指定当前稳定边"),
            Self::Budget => f.write_str("删边超出源或目标预算"),
            Self::Topology(e) => write!(f, "{e}"),
            Self::ElementTopology(e) => write!(f, "{e}"),
            Self::BoundaryDomain(e) => write!(f, "删边面域未获证: {e}"),
        }
    }
}
#[cfg(feature = "std")]
impl std::error::Error for DirectBodyEraseError {}
