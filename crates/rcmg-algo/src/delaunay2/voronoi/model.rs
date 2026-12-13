use super::super::{DelaunayError, DelaunaySnapshot};
use alloc::vec::Vec;
use rcmg_core::XY;
use rcmg_geometry::{
    PredicateError,
    certified_predicates::{CircumcenterError, ConstructedPoint2},
};

/// 无界性不是空结果；单点单元覆盖整张平面。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoronoiCellKind {
    /// 单个唯一位置的整个平面。
    WholePlane,
    /// 至少一条无界射线或直线。
    Unbounded,
    /// 有限闭合单元。
    Bounded,
}
/// 对偶边几何；这是快照关系元数据，不是第二份线/射线作者。
/// 射线/直线按origin+direction_m*t解释，t无量纲，方向不强制归一化。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum VoronoiEdgeGeometry {
    /// 两端为vertices数组序号；可具有真实零长度。
    Segment {
        /// 对应三角外心序号。
        vertices: [u32; 2],
    },
    /// 无界半线，t>=0；不能用视口截断端点伪装真实端点。
    Ray {
        /// 有限外心序号。
        vertex: u32,
        /// 朝无限端的方向，m。
        direction_m: XY<f64>,
    },
    /// 线维数据的整条平分线；没有虚构Voronoi顶点。
    Line {
        /// 两来源站点中点的f64舍入估计，m。
        origin_m: XY<f64>,
        /// 方向m，t属于全实数。
        direction_m: XY<f64>,
    },
}
/// 一个真实Delaunay无向边的对偶；零长标记不删除原三角/邻接。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoronoiDualEdge {
    /// primal.edges中的索号，与同一快照绑定。
    pub primal_edge: u32,
    /// 对偶几何，坐标构造与拓扑判号资格分开。
    pub geometry: VoronoiEdgeGeometry,
    /// 由四源点精确共圆判号取得；true不依靠两个舍入中心是否相等。
    pub zero_length: bool,
}
/// 单元左侧有向边引用；反向只改变遍历方向，不复制边。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VoronoiIncidence {
    /// dual_edges索号。
    pub edge: u32,
    /// 相对该无向边选定方向是否反向。
    pub reversed: bool,
}
/// 同一次不可变图导出，原站点/来源/三角只保在primal一份。
#[derive(Clone, Debug, PartialEq)]
pub struct VoronoiSnapshot {
    /// 唯一原图快照；站点索号也就是单元索号，外心索号也就是三角索号。
    pub primal: DelaunaySnapshot,
    /// 三角外心原Geometry结果，包含真实坐标包围和精化路径。
    pub vertices: Vec<ConstructedPoint2>,
    /// 与primal.edges同序的对偶边，保无界/零长度。
    pub dual_edges: Vec<VoronoiDualEdge>,
    /// 每站点累计有向边数，对应incidences连续段。
    pub cell_ends: Vec<u32>,
    /// 每站点真实无界性，与cell_ends等长。
    pub cell_kinds: Vec<VoronoiCellKind>,
    /// 按单元逆时针排列的对偶引用；线维为边界直线关联，不伪装有限环。
    pub incidences: Vec<VoronoiIncidence>,
}
/// 对偶构造/工作资格失败，不伪造空单元或有限无界线。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoronoiError {
    /// 同一Owner的身份、容量、预算、取消及一致性错误。
    Graph(DelaunayError),
    /// 外心构造失败或超出认证算术域。
    Construction(CircumcenterError),
    /// 共圆判号未获资格。
    Predicate(PredicateError),
}
impl From<DelaunayError> for VoronoiError {
    fn from(e: DelaunayError) -> Self {
        Self::Graph(e)
    }
}
impl core::fmt::Display for VoronoiError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Voronoi2: {self:?}")
    }
}
#[cfg(feature = "std")]
impl std::error::Error for VoronoiError {}
