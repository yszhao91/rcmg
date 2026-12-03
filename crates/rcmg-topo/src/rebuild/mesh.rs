//! 三角网格构造、原首匹配焊接回退与三角输出。
use super::{TopologyMesh, VertexIndex, indexed_weld};
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_spatial::Triangle;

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
        indexed_weld::build(triangles, tolerance)
    }

    /// 添加或查找顶点
    pub(super) fn add_or_find_vertex(&mut self, vertex: XYZ<f32>, tolerance: f32) -> VertexIndex {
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
