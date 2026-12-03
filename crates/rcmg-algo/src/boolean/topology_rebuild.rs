//! 拓扑重建算法
//!
//! 用于布尔运算后的拓扑修复和重建

extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;

use rcmg_spatial::bsp_tree::Triangle;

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

impl TopologyMesh {
    /// 创建空网格
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            faces: Vec::new(),
        }
    }

    /// 从三角形列表创建网格
    pub fn from_triangles(triangles: &[Triangle], tolerance: f32) -> Self {
        let mut mesh = Self::new();

        for triangle in triangles {
            let v0 = mesh.add_or_find_vertex(triangle.vertices[0], tolerance);
            let v1 = mesh.add_or_find_vertex(triangle.vertices[1], tolerance);
            let v2 = mesh.add_or_find_vertex(triangle.vertices[2], tolerance);

            // 避免退化三角形
            if v0 != v1 && v1 != v2 && v2 != v0 {
                mesh.faces.push(Face::new(v0, v1, v2));
            }
        }

        mesh
    }

    /// 添加或查找顶点
    fn add_or_find_vertex(&mut self, vertex: XYZ<f32>, tolerance: f32) -> VertexIndex {
        // 查找是否已存在相近的顶点
        for (i, v) in self.vertices.iter().enumerate() {
            let dist_sq =
                (v.x - vertex.x).powi(2) + (v.y - vertex.y).powi(2) + (v.z - vertex.z).powi(2);

            if dist_sq < tolerance * tolerance {
                return i;
            }
        }

        // 添加新顶点
        let index = self.vertices.len();
        self.vertices.push(vertex);
        index
    }

    /// 获取所有边
    pub fn get_edges(&self) -> Vec<Edge> {
        let mut edges = Vec::new();

        for face in &self.faces {
            for edge in face.edges().iter() {
                if !edges.contains(edge) {
                    edges.push(*edge);
                }
            }
        }

        edges
    }

    /// 查找边界边（只被一个面使用的边）
    pub fn find_boundary_edges(&self) -> Vec<Edge> {
        let mut edge_count = alloc::collections::BTreeMap::new();

        for face in &self.faces {
            for edge in face.edges().iter() {
                *edge_count.entry(*edge).or_insert(0) += 1;
            }
        }

        edge_count
            .into_iter()
            .filter(|(_, count)| *count == 1)
            .map(|(edge, _)| edge)
            .collect()
    }

    /// 查找非流形边（被超过两个面使用的边）
    pub fn find_non_manifold_edges(&self) -> Vec<Edge> {
        let mut edge_count = alloc::collections::BTreeMap::new();

        for face in &self.faces {
            for edge in face.edges().iter() {
                *edge_count.entry(*edge).or_insert(0) += 1;
            }
        }

        edge_count
            .into_iter()
            .filter(|(_, count)| *count > 2)
            .map(|(edge, _)| edge)
            .collect()
    }

    /// 移除重复面
    pub fn remove_duplicate_faces(&mut self) {
        let mut unique_faces = Vec::new();

        for face in &self.faces {
            if !unique_faces.contains(face) {
                unique_faces.push(*face);
            }
        }

        self.faces = unique_faces;
    }

    /// 移除退化面（面积为零的面）
    pub fn remove_degenerate_faces(&mut self) {
        self.faces.retain(|face| {
            let v0 = self.vertices[face.vertices[0]];
            let v1 = self.vertices[face.vertices[1]];
            let v2 = self.vertices[face.vertices[2]];

            // 计算面积
            let edge1 = v1 - v0;
            let edge2 = v2 - v0;

            let cross = XYZ::new(
                edge1.y * edge2.z - edge1.z * edge2.y,
                edge1.z * edge2.x - edge1.x * edge2.z,
                edge1.x * edge2.y - edge1.y * edge2.x,
            );

            let area_sq = cross.x * cross.x + cross.y * cross.y + cross.z * cross.z;

            area_sq > 1e-10
        });
    }

    /// 修复法向量方向
    pub fn fix_normals(&mut self) {
        // 简化实现：确保所有面的法向量指向外侧
        // 完整实现需要连通性分析和方向传播
    }

    /// 转换为三角形列表
    pub fn to_triangles(&self) -> Vec<Triangle> {
        self.faces
            .iter()
            .map(|face| {
                Triangle::new(
                    self.vertices[face.vertices[0]],
                    self.vertices[face.vertices[1]],
                    self.vertices[face.vertices[2]],
                )
            })
            .collect()
    }
}

impl Default for TopologyMesh {
    fn default() -> Self {
        Self::new()
    }
}

/// 拓扑重建器
pub struct TopologyBuilder {
    /// 容差
    pub tolerance: f32,
}

impl TopologyBuilder {
    /// 创建拓扑重建器
    pub fn new(tolerance: f32) -> Self {
        Self { tolerance }
    }

    /// 重建拓扑
    pub fn rebuild(&self, triangles: &[Triangle]) -> TopologyMesh {
        let mut mesh = TopologyMesh::from_triangles(triangles, self.tolerance);

        // 清理网格
        mesh.remove_duplicate_faces();
        mesh.remove_degenerate_faces();
        mesh.fix_normals();

        mesh
    }

    /// 验证拓扑
    pub fn validate(&self, mesh: &TopologyMesh) -> TopologyValidation {
        let boundary_edges = mesh.find_boundary_edges();
        let non_manifold_edges = mesh.find_non_manifold_edges();

        TopologyValidation {
            is_closed: boundary_edges.is_empty(),
            is_manifold: non_manifold_edges.is_empty(),
            boundary_edge_count: boundary_edges.len(),
            non_manifold_edge_count: non_manifold_edges.len(),
        }
    }
}

impl Default for TopologyBuilder {
    fn default() -> Self {
        Self::new(1e-6)
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_edge_creation() {
        let edge1 = Edge::new(0, 1);
        let edge2 = Edge::new(1, 0);

        // 边应该被规范化
        assert_eq!(edge1, edge2);
        assert_eq!(edge1.start, 0);
        assert_eq!(edge1.end, 1);
    }

    #[test]
    fn test_edge_contains() {
        let edge = Edge::new(0, 1);

        assert!(edge.contains(0));
        assert!(edge.contains(1));
        assert!(!edge.contains(2));
    }

    #[test]
    fn test_face_edges() {
        let face = Face::new(0, 1, 2);
        let edges = face.edges();

        assert_eq!(edges.len(), 3);
        assert_eq!(edges[0], Edge::new(0, 1));
        assert_eq!(edges[1], Edge::new(1, 2));
        assert_eq!(edges[2], Edge::new(2, 0));
    }

    #[test]
    fn test_topology_mesh_from_triangles() {
        let triangles = vec![
            Triangle::new(
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
            ),
            Triangle::new(
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(1.0, 1.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
            ),
        ];

        let mesh = TopologyMesh::from_triangles(&triangles, 1e-6);

        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.faces.len(), 2);
    }

    #[test]
    fn test_topology_mesh_vertex_merging() {
        let triangles = vec![
            Triangle::new(
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
            ),
            Triangle::new(
                XYZ::new(0.0, 0.0, 0.0),
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 0.0, 1.0),
            ),
        ];

        let mesh = TopologyMesh::from_triangles(&triangles, 1e-6);

        // 共享顶点应该被合并
        assert_eq!(mesh.vertices.len(), 4);
        assert_eq!(mesh.faces.len(), 2);
    }

    #[test]
    fn test_find_boundary_edges() {
        let triangles = vec![Triangle::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        )];

        let mesh = TopologyMesh::from_triangles(&triangles, 1e-6);
        let boundary_edges = mesh.find_boundary_edges();

        // 单个三角形有 3 条边界边
        assert_eq!(boundary_edges.len(), 3);
    }

    #[test]
    fn test_remove_duplicate_faces() {
        let mut mesh = TopologyMesh::new();
        mesh.vertices.push(XYZ::new(0.0, 0.0, 0.0));
        mesh.vertices.push(XYZ::new(1.0, 0.0, 0.0));
        mesh.vertices.push(XYZ::new(0.0, 1.0, 0.0));

        mesh.faces.push(Face::new(0, 1, 2));
        mesh.faces.push(Face::new(0, 1, 2));

        mesh.remove_duplicate_faces();

        assert_eq!(mesh.faces.len(), 1);
    }

    #[test]
    fn test_topology_builder() {
        let triangles = vec![Triangle::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        )];

        let builder = TopologyBuilder::default();
        let mesh = builder.rebuild(&triangles);

        assert_eq!(mesh.vertices.len(), 3);
        assert_eq!(mesh.faces.len(), 1);
    }

    #[test]
    fn test_topology_validation() {
        let triangles = vec![Triangle::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        )];

        let builder = TopologyBuilder::default();
        let mesh = builder.rebuild(&triangles);
        let validation = builder.validate(&mesh);

        assert!(!validation.is_closed);
        assert!(validation.is_manifold);
        assert_eq!(validation.boundary_edge_count, 3);
    }
}
