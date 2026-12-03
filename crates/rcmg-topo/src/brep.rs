//! 渲染网格和离散算法使用的派生多面体拓扑。
//!
//! 精确建模主数据使用 crate 根导出的 `BRepTopology`；本类型不保存解析曲线和曲面。

extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 顶点索引
pub type VertexIndex = usize;
/// 边索引
pub type EdgeIndex = usize;
/// 面索引
pub type FaceIndex = usize;

/// 拓扑顶点
#[derive(Debug, Clone)]
pub struct Vertex {
    /// 几何位置
    pub position: XYZ<f32>,
    /// 关联的边（出边）
    pub edges: Vec<EdgeIndex>,
}

impl Vertex {
    /// 创建新顶点
    pub fn new(position: XYZ<f32>) -> Self {
        Self {
            position,
            edges: Vec::new(),
        }
    }
}

/// 拓扑边
#[derive(Debug, Clone)]
pub struct Edge {
    /// 起点
    pub start: VertexIndex,
    /// 终点
    pub end: VertexIndex,
    /// 左侧面
    pub left_face: Option<FaceIndex>,
    /// 右侧面
    pub right_face: Option<FaceIndex>,
}

impl Edge {
    /// 创建新边
    pub fn new(start: VertexIndex, end: VertexIndex) -> Self {
        Self {
            start,
            end,
            left_face: None,
            right_face: None,
        }
    }

    /// 判断是否为边界边
    pub fn is_boundary(&self) -> bool {
        self.left_face.is_none() || self.right_face.is_none()
    }
}

/// 拓扑面
#[derive(Debug, Clone)]
pub struct Face {
    /// 边界边（外环）
    pub outer_loop: Vec<EdgeIndex>,
    /// 内环（孔）
    pub inner_loops: Vec<Vec<EdgeIndex>>,
}

impl Face {
    /// 创建新面
    pub fn new(outer_loop: Vec<EdgeIndex>) -> Self {
        Self {
            outer_loop,
            inner_loops: Vec::new(),
        }
    }

    /// 添加内环
    pub fn add_hole(&mut self, hole: Vec<EdgeIndex>) {
        self.inner_loops.push(hole);
    }

    /// 获取所有边
    pub fn all_edges(&self) -> Vec<EdgeIndex> {
        let mut edges = self.outer_loop.clone();
        for hole in &self.inner_loops {
            edges.extend(hole);
        }
        edges
    }
}

/// B-Rep 拓扑结构
#[derive(Debug, Clone)]
pub struct BRep {
    /// 顶点列表
    pub vertices: Vec<Vertex>,
    /// 边列表
    pub edges: Vec<Edge>,
    /// 面列表
    pub faces: Vec<Face>,
}

impl BRep {
    /// 创建空的 B-Rep
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            edges: Vec::new(),
            faces: Vec::new(),
        }
    }

    /// 添加顶点
    pub fn add_vertex(&mut self, position: XYZ<f32>) -> VertexIndex {
        let index = self.vertices.len();
        self.vertices.push(Vertex::new(position));
        index
    }

    /// 添加边
    pub fn add_edge(&mut self, start: VertexIndex, end: VertexIndex) -> EdgeIndex {
        let index = self.edges.len();
        self.edges.push(Edge::new(start, end));

        // 更新顶点的边列表
        if start < self.vertices.len() {
            self.vertices[start].edges.push(index);
        }

        index
    }

    /// 添加面
    pub fn add_face(&mut self, edges: Vec<EdgeIndex>) -> FaceIndex {
        let index = self.faces.len();
        self.faces.push(Face::new(edges));
        index
    }

    /// 计算欧拉示性数（V - E + F）
    pub fn euler_characteristic(&self) -> i32 {
        self.vertices.len() as i32 - self.edges.len() as i32 + self.faces.len() as i32
    }

    /// 获取顶点的度数
    pub fn vertex_degree(&self, vertex: VertexIndex) -> usize {
        if vertex < self.vertices.len() {
            self.vertices[vertex].edges.len()
        } else {
            0
        }
    }

    /// 获取边界边
    pub fn boundary_edges(&self) -> Vec<EdgeIndex> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.is_boundary())
            .map(|(i, _)| i)
            .collect()
    }

    /// 获取面的顶点
    pub fn face_vertices(&self, face: FaceIndex) -> Vec<VertexIndex> {
        if face >= self.faces.len() {
            return Vec::new();
        }

        let mut vertices = Vec::new();
        for &edge_idx in &self.faces[face].outer_loop {
            if edge_idx < self.edges.len() {
                vertices.push(self.edges[edge_idx].start);
            }
        }

        vertices
    }

    /// 验证拓扑一致性
    pub fn validate(&self) -> bool {
        // 检查边的顶点索引有效性
        for edge in &self.edges {
            if edge.start >= self.vertices.len() || edge.end >= self.vertices.len() {
                return false;
            }
        }

        // 检查面的边索引有效性
        for face in &self.faces {
            for &edge_idx in &face.outer_loop {
                if edge_idx >= self.edges.len() {
                    return false;
                }
            }
        }

        true
    }
}

impl Default for BRep {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_brep_creation() {
        let brep = BRep::new();
        assert_eq!(brep.vertices.len(), 0);
        assert_eq!(brep.edges.len(), 0);
        assert_eq!(brep.faces.len(), 0);
    }

    #[test]
    fn test_add_vertex() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));

        assert_eq!(v0, 0);
        assert_eq!(v1, 1);
        assert_eq!(brep.vertices.len(), 2);
    }

    #[test]
    fn test_add_edge() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));

        let e0 = brep.add_edge(v0, v1);

        assert_eq!(e0, 0);
        assert_eq!(brep.edges.len(), 1);
        assert_eq!(brep.edges[0].start, v0);
        assert_eq!(brep.edges[0].end, v1);
    }

    #[test]
    fn test_add_face() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v0);

        let f0 = brep.add_face(vec![e0, e1, e2]);

        assert_eq!(f0, 0);
        assert_eq!(brep.faces.len(), 1);
    }

    #[test]
    fn test_euler_characteristic() {
        let mut brep = BRep::new();

        // 创建三角形：V=3, E=3, F=1
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v0);

        brep.add_face(vec![e0, e1, e2]);

        // χ = V - E + F = 3 - 3 + 1 = 1
        assert_eq!(brep.euler_characteristic(), 1);
    }

    #[test]
    fn test_boundary_edges() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));

        let e0 = brep.add_edge(v0, v1);

        let boundary = brep.boundary_edges();
        assert_eq!(boundary.len(), 1);
        assert_eq!(boundary[0], e0);
    }

    #[test]
    fn test_vertex_degree() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

        brep.add_edge(v0, v1);
        brep.add_edge(v0, v2);

        assert_eq!(brep.vertex_degree(v0), 2);
        assert_eq!(brep.vertex_degree(v1), 0);
    }

    #[test]
    fn test_face_vertices() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(0.5, 1.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v0);

        let f0 = brep.add_face(vec![e0, e1, e2]);

        let vertices = brep.face_vertices(f0);
        assert_eq!(vertices.len(), 3);
        assert_eq!(vertices[0], v0);
        assert_eq!(vertices[1], v1);
        assert_eq!(vertices[2], v2);
    }

    #[test]
    fn test_validate() {
        let mut brep = BRep::new();
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));

        brep.add_edge(v0, v1);

        assert!(brep.validate());
    }

    #[test]
    fn test_face_with_hole() {
        let mut brep = BRep::new();

        // 外环
        let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
        let v1 = brep.add_vertex(XYZ::new(2.0, 0.0, 0.0));
        let v2 = brep.add_vertex(XYZ::new(2.0, 2.0, 0.0));
        let v3 = brep.add_vertex(XYZ::new(0.0, 2.0, 0.0));

        let e0 = brep.add_edge(v0, v1);
        let e1 = brep.add_edge(v1, v2);
        let e2 = brep.add_edge(v2, v3);
        let e3 = brep.add_edge(v3, v0);

        let f0 = brep.add_face(vec![e0, e1, e2, e3]);

        // 内环（孔）
        let v4 = brep.add_vertex(XYZ::new(0.5, 0.5, 0.0));
        let v5 = brep.add_vertex(XYZ::new(1.5, 0.5, 0.0));
        let v6 = brep.add_vertex(XYZ::new(1.5, 1.5, 0.0));
        let v7 = brep.add_vertex(XYZ::new(0.5, 1.5, 0.0));

        let e4 = brep.add_edge(v4, v5);
        let e5 = brep.add_edge(v5, v6);
        let e6 = brep.add_edge(v6, v7);
        let e7 = brep.add_edge(v7, v4);

        brep.faces[f0].add_hole(vec![e4, e5, e6, e7]);

        assert_eq!(brep.faces[f0].inner_loops.len(), 1);
    }
}
