//! 删除面 patch 分析的公共模型。

use alloc::vec::Vec;

use rcmg_topo::{EdgeId, FaceId, VertexId};

/// healing 所关心的支撑曲面类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ExactDeleteFaceSupportKind {
    /// 平面。
    Plane,
    /// 圆柱面。
    Cylinder,
    /// 圆锥面。
    Cone,
    /// 球面。
    Sphere,
    /// 环面。
    Torus,
    /// NURBS、扫掠、放样或其他一般曲面。
    General,
}

/// 一条连接选中 patch 和保留拓扑的边。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactDeleteFaceBoundaryEdge {
    /// 权威边 ID。
    pub edge: EdgeId,
    /// 使用该边的选中面。
    pub selected_faces: Vec<FaceId>,
    /// 使用该边的保留面。
    pub retained_faces: Vec<FaceId>,
}

/// 一条确定性排序的闭合 patch 边界环。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactDeleteFaceBoundaryLoop {
    /// 按连续顺序排列的边。
    pub edges: Vec<EdgeId>,
    /// 与边序列对应的环顶点，不重复末端起点。
    pub vertices: Vec<VertexId>,
    /// 环外侧接触的全部保留面。
    pub retained_faces: Vec<FaceId>,
}

/// 所有 Provider 共用的删除面 patch 分析结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactDeleteFacePatchAnalysis {
    /// 按最小面 ID 排序的选中面连通分量。
    pub selected_components: Vec<Vec<FaceId>>,
    /// 只连接选中面的内部边。
    pub selected_interior_edges: Vec<EdgeId>,
    /// 选中面与保留面之间的边界边。
    pub boundary_edges: Vec<ExactDeleteFaceBoundaryEdge>,
    /// 由边界边形成的闭合环。
    pub boundary_loops: Vec<ExactDeleteFaceBoundaryLoop>,
    /// 与 patch 相邻的全部保留面。
    pub retained_neighbor_faces: Vec<FaceId>,
    /// 选中面使用的支撑曲面类别。
    pub selected_support_kinds: Vec<ExactDeleteFaceSupportKind>,
    /// 保留邻接面使用的支撑曲面类别。
    pub retained_support_kinds: Vec<ExactDeleteFaceSupportKind>,
}

/// 删除面 patch 无法形成可 healing 的拓扑区域。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactDeleteFaceAnalysisError {
    /// 实体、外壳或选择为空。
    InvalidInput,
    /// B-Rep 引用无效。
    InvalidTopology,
    /// 选择面不属于目标外壳。
    FaceOutsideTargetShell(FaceId),
    /// 选择面重复。
    DuplicateFace(FaceId),
    /// 删除了整个外壳，没有可延伸的保留面。
    MissingRetainedFace,
    /// 闭壳边不是严格的双面流形边。
    NonManifoldEdge(EdgeId),
    /// 一个选中连通分量没有接触任何保留面。
    MissingComponentBoundary(FaceId),
    /// patch 边界在某个顶点断开。
    OpenBoundary(VertexId),
    /// patch 边界在某个顶点分叉或非流形。
    BranchingBoundary(VertexId),
}

impl core::fmt::Display for ExactDeleteFaceAnalysisError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("删除面 patch 分析输入无效"),
            Self::InvalidTopology => formatter.write_str("删除面 patch 拓扑引用无效"),
            Self::FaceOutsideTargetShell(face) => {
                write!(formatter, "选择面不属于目标外壳: {}", face.0)
            }
            Self::DuplicateFace(face) => write!(formatter, "选择面重复: {}", face.0),
            Self::MissingRetainedFace => formatter.write_str("删除面 patch 没有保留邻接面"),
            Self::NonManifoldEdge(edge) => {
                write!(formatter, "目标闭壳包含非双面流形边: {}", edge.0)
            }
            Self::MissingComponentBoundary(face) => {
                write!(formatter, "选中面分量没有 healing 边界，起始面: {}", face.0)
            }
            Self::OpenBoundary(vertex) => {
                write!(formatter, "删除面 patch 边界在顶点 {} 断开", vertex.0)
            }
            Self::BranchingBoundary(vertex) => {
                write!(formatter, "删除面 patch 边界在顶点 {} 分叉", vertex.0)
            }
        }
    }
}
