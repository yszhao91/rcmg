//! 三角边界重建的数据类型。
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 顶点索引
pub type VertexIndex = usize;

/// 边定义
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Edge {
    /// 起点索引
    pub start: VertexIndex,
    /// 终点索引
    pub end: VertexIndex,
}

impl Edge {
    /// 创建边
    pub fn new(start: VertexIndex, end: VertexIndex) -> Self {
        // 规范化：始终保持 start < end
        if start < end {
            Self { start, end }
        } else {
            Self {
                start: end,
                end: start,
            }
        }
    }

    /// 判断是否包含顶点
    pub fn contains(&self, vertex: VertexIndex) -> bool {
        self.start == vertex || self.end == vertex
    }
}

/// 面定义
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Face {
    /// 三个顶点索引
    pub vertices: [VertexIndex; 3],
}

impl Face {
    /// 创建面
    pub fn new(v0: VertexIndex, v1: VertexIndex, v2: VertexIndex) -> Self {
        Self {
            vertices: [v0, v1, v2],
        }
    }

    /// 获取边
    pub fn edges(&self) -> [Edge; 3] {
        [
            Edge::new(self.vertices[0], self.vertices[1]),
            Edge::new(self.vertices[1], self.vertices[2]),
            Edge::new(self.vertices[2], self.vertices[0]),
        ]
    }
}

/// 拓扑网格
#[derive(Debug, Clone)]
pub struct TopologyMesh {
    /// 顶点列表
    pub vertices: Vec<XYZ<f32>>,
    /// 面列表
    pub faces: Vec<Face>,
}

/// 拓扑验证结果
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TopologyValidation {
    /// 是否闭合
    pub is_closed: bool,
    /// 是否流形
    pub is_manifold: bool,
    /// 边界边数量
    pub boundary_edge_count: usize,
    /// 非流形边数量
    pub non_manifold_edge_count: usize,
}
