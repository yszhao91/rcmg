use crate::{EdgeId, FaceId, OrientedEdge, ShellId};
use alloc::vec::Vec;
use core::fmt;

/// 边删除计划的有界、可定位错误；不改变输入。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BRepEdgeEraseError {
    /// 输入引用、环或方向关系无效。
    InvalidTopology,
    /// 空选择不是清理命令。
    EmptySelection,
    /// 元素/关联预算不足。
    Budget,
    /// 原同域内未删闭边不能冒充桥被吞掉。
    InconsistentEmbeddedDomain(EdgeId),
}
impl fmt::Display for BRepEdgeEraseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "删边拓扑计划被拒绝: {self:?}")
    }
}
/// 仅沿已删共面分隔边连通的原面域；方向已转回首面原始框。
#[derive(Debug, Clone)]
pub struct BRepErasedFaceDomain {
    /// 原面身份；第一项是临时代表，不是持久新面身份。
    pub sources: Vec<FaceId>,
    /// 消除确证桥后独立闭边界，外/孔由原参数几何Owner分类。
    pub boundaries: Vec<Vec<OrientedEdge>>,
}
/// 一个原壳的删除后连通分量。
#[derive(Debug, Clone)]
pub struct BRepErasedShell {
    /// 原壳。
    pub source: ShellId,
    /// 不跨仅共顶点关系合壳；面引用使用域代表。
    pub components: Vec<(Vec<FaceId>, bool)>,
}
/// 同一事务的拓扑计划；未选Edge/Vertex几何从不被计划删除。
#[derive(Debug, Clone)]
pub struct BRepEdgeErasePlan {
    /// 真正请求删除的边，已排序去重。
    pub erased_edges: Vec<EdgeId>,
    /// 因边界打开而失效的面；不含可合并面。
    pub invalid_faces: Vec<FaceId>,
    /// 只有至少两个成员的真实合面域。
    pub merged_domains: Vec<BRepErasedFaceDomain>,
    /// 所有原壳的剩余连通性与真实闭合标记。
    pub shells: Vec<BRepErasedShell>,
}
