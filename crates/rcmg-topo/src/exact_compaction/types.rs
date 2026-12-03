//! 通用显式根提取/压实结果；不依赖作者序列化或编辑器类型。
use crate::{BRepTopology, EdgeId, ExactTopologyEntity, FaceId, LoopId, ShellId, VertexId};
use alloc::{string::String, vec::Vec};
use core::fmt;
/// 精确实体压实过程中的错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactCompactionError {
    /// 输入不包含可作为所有权根的实体。
    MissingSolid,
    /// 完整输入表与关联访问规模超出显式预算或usize。
    Budget,
    /// 显式根种类、引用、唯一性或重建后的极大所有权无效。
    InvalidRoots(String),
    /// 输入拓扑引用无效，原模型保持不变。
    InvalidSource(String),
    /// 压实后的内部拓扑引用无效，原模型保持不变。
    InvalidResult(String),
}

impl fmt::Display for ExactCompactionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingSolid => formatter.write_str("精确 B-Rep 不包含可压实的实体"),
            Self::Budget => formatter.write_str("精确BRep压实超过表项与关联访问预算"),
            Self::InvalidRoots(reason) => write!(formatter, "精确BRep显式压实根无效：{reason}"),
            Self::InvalidSource(reason) => write!(formatter, "输入精确 B-Rep 无效：{reason}"),
            Self::InvalidResult(reason) => write!(formatter, "压实后的精确 B-Rep 无效：{reason}"),
        }
    }
}

/// 压实前 ID 到压实后 ID 的完整映射；被删除的元素对应 `None`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactCompactionMap {
    /// 顶点旧新映射。
    pub vertices: Vec<Option<VertexId>>,
    /// 边旧新映射。
    pub edges: Vec<Option<EdgeId>>,
    /// 环旧新映射。
    pub loops: Vec<Option<LoopId>>,
    /// 面旧新映射。
    pub faces: Vec<Option<FaceId>>,
    /// 壳体旧新映射。
    pub shells: Vec<Option<ShellId>>,
    /// 实体索引旧新映射。
    pub solids: Vec<Option<usize>>,
    /// pcurve旧出现位置到新出现位置；几何及原生参数值不重算。
    pub pcurves: Vec<Option<usize>>,
}

/// 精确实体压实结果统计。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactCompactionReport {
    /// 所有拓扑层级的旧新映射。
    pub map: ExactCompactionMap,
    /// 输出极大根；严格roots保原顺序，seeds沿原公共infer顺序，不收留闭包外孤儿。
    pub roots: Vec<ExactTopologyEntity>,
    /// 输入root/seed逐项映射，保持原顺序与重复；不等同输出极大根列表。
    pub mapped_inputs: Vec<ExactTopologyEntity>,
    /// 被排除的实体数量。
    pub removed_solids: usize,
    /// 删除的无所有者顶点数。
    pub removed_vertices: usize,
    /// 删除的无所有者边数。
    pub removed_edges: usize,
    /// 删除的无所有者环数。
    pub removed_loops: usize,
    /// 删除的无所有者面数。
    pub removed_faces: usize,
    /// 删除的无所有者壳体数。
    pub removed_shells: usize,
    /// 删除的无所有者 p-curve 数。
    pub removed_pcurves: usize,
}

/// 只分配选中闭包的几何数据；完整映射仍以原输入稠密域编号。
#[derive(Debug, Clone)]
pub struct ExactBRepExtraction {
    /// 同一BRep/native参数合同的提取结果。
    pub topology: BRepTopology,
    /// 全表旧新映射及显式根，不生成持久作者身份。
    pub report: ExactCompactionReport,
}
impl ExactCompactionMap {
    /// 查询单一原稠密元素的新位置；未保留及整体模型返回None。
    pub fn entity(&self, old: ExactTopologyEntity) -> Option<ExactTopologyEntity> {
        use ExactTopologyEntity as E;
        match old {
            E::Vertex(id) => self.vertices.get(id.0).copied().flatten().map(E::Vertex),
            E::Edge(id) => self.edges.get(id.0).copied().flatten().map(E::Edge),
            E::Loop(id) => self.loops.get(id.0).copied().flatten().map(E::Loop),
            E::Face(id) => self.faces.get(id.0).copied().flatten().map(E::Face),
            E::Shell(id) => self.shells.get(id.0).copied().flatten().map(E::Shell),
            E::Solid(id) => self.solids.get(id).copied().flatten().map(E::Solid),
            E::PCurve(id) => self.pcurves.get(id).copied().flatten().map(E::PCurve),
            E::Model => None,
        }
    }
}
/// 原Solid入口的公开类型名保持兼容；通用数据与实现只有一份。
pub type ExactSolidCompactionError = ExactCompactionError;
/// 原Solid映射名，复用同一完整稠密映射。
pub type ExactSolidCompactionMap = ExactCompactionMap;
/// 原Solid结果名，复用同一统计及根结果。
pub type ExactSolidCompactionReport = ExactCompactionReport;

/// 原生BRep表的只读借用投影；完整源与尚未append的新表复用同一计数公式。
/// 不要求表ID构成独立拓扑，也不授予引用/几何资格，不拥有或复制任何几何。
#[derive(Default)]
pub struct ExactBRepEntryView<'a> {
    /// 顶点表。
    pub vertices: &'a [crate::BRepVertex],
    /// 边表。
    pub edges: &'a [crate::BRepEdge],
    /// 环表。
    pub loops: &'a [crate::BRepLoop],
    /// 面表。
    pub faces: &'a [crate::BRepFace],
    /// 壳表。
    pub shells: &'a [crate::BRepShell],
    /// 实体表。
    pub solids: &'a [crate::BRepSolid],
    /// native pcurve出现位置表。
    pub pcurves: &'a [crate::BRepPCurve],
}
impl<'a> From<&'a BRepTopology> for ExactBRepEntryView<'a> {
    fn from(t: &'a BRepTopology) -> Self {
        Self {
            vertices: &t.vertices,
            edges: &t.edges,
            loops: &t.loops,
            faces: &t.faces,
            shells: &t.shells,
            solids: &t.solids,
            pcurves: &t.pcurves,
        }
    }
}
impl ExactBRepEntryView<'_> {
    /// 与完整源唯一相同的原表项/关联计数；溢出明确返回Budget。
    pub fn entry_count(&self) -> Result<usize, ExactCompactionError> {
        super::validation::count_view(self)
    }
}
