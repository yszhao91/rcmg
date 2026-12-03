//! 半边数据结构（Halfedge Data Structure）
//!
//! 用于表示和操作多边形网格的拓扑结构。

use alloc::vec::Vec;
use rcmg_core::XYZ;

mod adjacency;
mod types;
pub use types::{Face, FaceIndex, Halfedge, HalfedgeIndex, MeshStats, Vertex, VertexIndex};

/// 半边网格
///
/// # 示例
///
/// ```
/// use rcmg_mesh::halfedge::HalfedgeMesh;
/// use rcmg_core::XYZ;
///
/// let mut mesh = HalfedgeMesh::new();
///
/// // 添加三角形的三个顶点
/// let v0 = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0));
/// let v1 = mesh.add_vertex(XYZ::new(1.0, 0.0, 0.0));
/// let v2 = mesh.add_vertex(XYZ::new(0.5, 1.0, 0.0));
///
/// // 添加三角形面
/// let face = mesh.add_face(&[v0, v1, v2]);
/// assert!(face.is_some());
/// ```
#[derive(Debug, Clone)]
pub struct HalfedgeMesh {
    /// 顶点列表
    pub vertices: Vec<Vertex>,
    /// 半边列表
    pub halfedges: Vec<Halfedge>,
    /// 面列表
    pub faces: Vec<Face>,
}

impl HalfedgeMesh {
    /// 创建空网格
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            halfedges: Vec::new(),
            faces: Vec::new(),
        }
    }

    /// 添加顶点
    pub fn add_vertex(&mut self, position: XYZ<f32>) -> VertexIndex {
        let index = self.vertices.len();
        self.vertices.push(Vertex::new(position));
        index
    }

    /// 添加面（多边形）
    ///
    /// 顶点按逆时针顺序排列
    pub fn add_face(&mut self, vertex_indices: &[VertexIndex]) -> Option<FaceIndex> {
        if vertex_indices.len() < 3 {
            return None;
        }

        let face_index = self.faces.len();
        let first_halfedge = self.halfedges.len();

        // 创建半边环
        for i in 0..vertex_indices.len() {
            let vertex = vertex_indices[i];
            let halfedge_index = self.halfedges.len();

            let mut halfedge = Halfedge::new(vertex);
            halfedge.face = Some(face_index);

            // 设置 next 和 prev
            let next_i = (i + 1) % vertex_indices.len();
            let prev_i = if i == 0 {
                vertex_indices.len() - 1
            } else {
                i - 1
            };

            halfedge.next = Some(first_halfedge + next_i);
            halfedge.prev = Some(first_halfedge + prev_i);

            self.halfedges.push(halfedge);

            // 更新顶点的半边引用
            if self.vertices[vertex].halfedge.is_none() {
                self.vertices[vertex].halfedge = Some(halfedge_index);
            }
        }

        // 尝试连接 twin 半边
        self.connect_twins(first_halfedge, vertex_indices.len());

        // 创建面
        self.faces.push(Face::new(first_halfedge));

        Some(face_index)
    }

    /// 连接新添加的半边的 twin
    fn connect_twins(&mut self, start: HalfedgeIndex, count: usize) {
        for i in 0..count {
            let he_idx = start + i;
            let next_idx = start + ((i + 1) % count);

            let from_vertex = self.halfedges[he_idx].vertex;
            let to_vertex = self.halfedges[next_idx].vertex;

            // 查找反向半边
            for j in 0..self.halfedges.len() {
                if j >= start && j < start + count {
                    continue; // 跳过当前面的半边
                }

                let other_he = &self.halfedges[j];
                if let Some(other_next) = other_he.next {
                    let other_from = other_he.vertex;
                    let other_to = self.halfedges[other_next].vertex;

                    // 检查是否是反向边
                    if other_from == to_vertex && other_to == from_vertex {
                        self.halfedges[he_idx].twin = Some(j);
                        self.halfedges[j].twin = Some(he_idx);
                        break;
                    }
                }
            }
        }
    }

    /// 获取面的所有顶点
    pub fn face_vertices(&self, face_index: FaceIndex) -> Vec<VertexIndex> {
        let mut vertices = Vec::new();
        let face = &self.faces[face_index];
        let mut current = face.halfedge;
        let start = current;

        loop {
            let halfedge = &self.halfedges[current];
            vertices.push(halfedge.vertex);

            if let Some(next) = halfedge.next {
                current = next;
                if current == start {
                    break;
                }
            } else {
                break;
            }
        }

        vertices
    }

    /// 获取网格统计信息
    pub fn stats(&self) -> MeshStats {
        MeshStats {
            num_vertices: self.vertices.len(),
            num_halfedges: self.halfedges.len(),
            num_faces: self.faces.len(),
        }
    }

    /// 分裂边：在边的中点插入新顶点
    pub fn split_edge(&mut self, halfedge_index: HalfedgeIndex) -> Option<VertexIndex> {
        let he = &self.halfedges[halfedge_index];
        let v0 = he.vertex;
        let next_idx = he.next?;
        let v1 = self.halfedges[next_idx].vertex;

        // 计算中点
        let p0 = self.vertices[v0].position;
        let p1 = self.vertices[v1].position;
        let mid = XYZ::new(
            (p0.x + p1.x) * 0.5,
            (p0.y + p1.y) * 0.5,
            (p0.z + p1.z) * 0.5,
        );

        // 添加新顶点
        let new_vertex = self.add_vertex(mid);

        // 半边拓扑结构更新需要：
        // 1. 重新计算 next/prev 指针
        // 2. 更新面的外边界半边
        // 3. 验证拓扑一致性（每条边有两个半边）
        // 这需要复杂的拓扑操作，暂时返回新顶点索引

        Some(new_vertex)
    }
}

impl Default for HalfedgeMesh {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
