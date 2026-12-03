//! 原半边元素和索引合同；公开类型路径保持不变。
use rcmg_core::XYZ;

/// 顶点索引
pub type VertexIndex = usize;

/// 半边索引
pub type HalfedgeIndex = usize;

/// 面索引
pub type FaceIndex = usize;

/// 顶点
///
/// 存储顶点的几何位置和指向其中一条出边的引用
#[derive(Debug, Clone)]
pub struct Vertex {
    /// 顶点位置
    pub position: XYZ<f32>,
    /// 指向从该顶点出发的一条半边
    pub halfedge: Option<HalfedgeIndex>,
}

impl Vertex {
    /// 创建新顶点
    pub fn new(position: XYZ<f32>) -> Self {
        Self {
            position,
            halfedge: None,
        }
    }
}

/// 半边
///
/// 半边数据结构的核心，每条边被拆分为两条方向相反的半边
#[derive(Debug, Clone)]
pub struct Halfedge {
    /// 起点顶点
    pub vertex: VertexIndex,
    /// 对偶半边（同一条边的另一半）
    pub twin: Option<HalfedgeIndex>,
    /// 下一条半边（同一个面内）
    pub next: Option<HalfedgeIndex>,
    /// 前一条半边（同一个面内）
    pub prev: Option<HalfedgeIndex>,
    /// 所属面
    pub face: Option<FaceIndex>,
}

impl Halfedge {
    /// 创建新半边
    pub fn new(vertex: VertexIndex) -> Self {
        Self {
            vertex,
            twin: None,
            next: None,
            prev: None,
            face: None,
        }
    }
}

/// 面
///
/// 表示一个多边形面
#[derive(Debug, Clone)]
pub struct Face {
    /// 指向该面的一条半边
    pub halfedge: HalfedgeIndex,
}

impl Face {
    /// 创建新面
    pub fn new(halfedge: HalfedgeIndex) -> Self {
        Self { halfedge }
    }
}

/// 网格统计信息
#[derive(Debug, Clone, Copy)]
pub struct MeshStats {
    /// 顶点数
    pub num_vertices: usize,
    /// 半边数
    pub num_halfedges: usize,
    /// 面数
    pub num_faces: usize,
}
