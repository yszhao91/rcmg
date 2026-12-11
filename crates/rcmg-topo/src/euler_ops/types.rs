//! 原派生BRep的编辑合同；稠密表身份和精确BRep的ID不可互换。
use crate::{EdgeIndex, FaceIndex, OuterBoundaryJoinError, VertexIndex};
use alloc::vec::Vec;

/// 编辑失败不改原模型；预算为单一快照的表项、环和环关联总数，不是字节/CPU时间保证。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BRepOperationError {
    /// 来源或结果逻辑记录数超出显式上限或usize。
    Budget,
    /// 派生三角测度Owner明确拒绝，保留数值/索引/容量原因。
    Measurement(rcmg_mesh::measurement::MeshMeasureError),
    /// 公共多边形Owner拒绝当前面材料域。
    Triangulation(rcmg_mesh::PolygonTriangulationError),
    /// 壳不是连通、闭合、可定向的流形边界。
    NotClosedBoundary,
    /// 顶点引用越界。
    VertexNotFound(VertexIndex),
    /// 边引用越界。
    EdgeNotFound(EdgeIndex),
    /// 面引用越界。
    FaceNotFound(FaceIndex),
    /// 壳体引用越界。
    ShellNotFound(usize),
    /// 顶点位置不有限。
    NonFinitePosition(VertexIndex),
    /// 派生直边退化为同一端点。
    DegenerateEdge(EdgeIndex),
    /// f32几何中点与端点重合，无法表达真实拆分。
    UnrepresentableSplit(EdgeIndex),
    /// 外环或孔环开口、重复边/顶点、少于三边，或壳重复引用该面。
    InvalidLoop(FaceIndex),
    /// 给定边界切片不是本模型的简单闭环。
    InvalidBoundary,
    /// 同边超过两个面use，或同一面重用一条边。
    NonManifoldEdge(EdgeIndex),
    /// 顶点邻域不是一个连通圆盘或半圆盘。
    NonManifoldVertex(VertexIndex),
    /// 原相邻面环在共享边上使用相同方向；不是空间外向判断。
    InconsistentOrientation(EdgeIndex),
    /// 无向边度不满足操作前置条件。
    InvalidDegree {
        /// 目标点。
        vertex: VertexIndex,
        /// 实际边度。
        actual: usize,
        /// 所需边度。
        required: usize,
    },
    /// 叶边仍被面引用，不能作为悬枝删除。
    EdgeInFace(EdgeIndex),
    /// 指定边不是所选面的外环分隔边。
    NotOuterBoundary {
        /// 选定面。
        face: FaceIndex,
        /// 选定边。
        edge: EdgeIndex,
    },
    /// 合并前置条件或输出环不满足同一个拓扑内核合同。
    BoundaryJoin(OuterBoundaryJoinError),
}
impl core::fmt::Display for BRepOperationError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "派生BRep操作被拒绝: {self:?}")
    }
}
impl core::error::Error for BRepOperationError {}

/// 完整旧表到新表映射；被移除的旧项为None。不是稳定作者身份。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BRepEditMap {
    /// 顶点旧新索引。
    pub vertices: Vec<Option<VertexIndex>>,
    /// 边旧新索引；保留边可能已改变端点，几何不一定保持。
    pub edges: Vec<Option<EdgeIndex>>,
    /// 面旧新索引；保留面可能已合并边界。
    pub faces: Vec<Option<FaceIndex>>,
}
/// 原子编辑后供Shell/Compound/选择适配的回执；索引属于提交后的同一模型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BRepEditReport {
    /// 外部持有者必须应用的旧新映射。
    pub map: BRepEditMap,
    /// 本次新增顶点，最多一个。
    pub created_vertex: Option<VertexIndex>,
    /// 本次新增边，最多一个。
    pub created_edge: Option<EdgeIndex>,
    /// 本次新增面，最多一个。
    pub created_face: Option<FaceIndex>,
}
