//! 旧Mesh API只投影拓扑和混合方式；有序邻接与均值唯一归rcmg-mesh。
use super::Mesh;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_mesh::neighborhood::{NeighborMultiplicity, VertexNeighborhoods};

impl Mesh {
    /// Jacobi 拉普拉斯平滑；拓扑只准备一次，每轮线性遍历实际邻接。
    ///
    /// # Panics
    /// 三角索引必须在顶点范围内；无效索引、容量溢出或分配失败时拒绝输入。
    pub fn laplacian_smooth(&mut self, iterations: usize, lambda: f32) {
        if iterations == 0 {
            // 原合同即使零次平滑也会重算法线。
            self.recalculate_normals();
            return;
        }
        let directed = self.triangles.iter().flat_map(|triangle| {
            triangle.indices.into_iter().flat_map(move |a| {
                triangle
                    .indices
                    .into_iter()
                    .filter(move |&b| a != b)
                    .map(move |b| (a, b))
            })
        });
        // 退化面也按原首次出现的唯一邻点处理，不要求流形或偷偷删面。
        let rows = VertexNeighborhoods::from_directed_edges(
            self.vertices.len(),
            directed,
            NeighborMultiplicity::Unique,
            self.triangles.len().checked_mul(6).expect("邻接条数溢出"),
        )
        .expect("平滑输入必须为有效顶点索引且可分配");
        let mut positions = Vec::with_capacity(self.vertices.len());
        for _ in 0..iterations {
            positions.clear();
            for (vertex, item) in self.vertices.iter().enumerate() {
                let old = item.position;
                let point = rows
                    .mean_with(vertex, |i| self.vertices[i].position)
                    .map_or(old, |avg| {
                        // 保持旧版逐分量运算顺序与全轮读取旧位置的同步更新。
                        XYZ::new(
                            old.x + lambda * (avg.x - old.x),
                            old.y + lambda * (avg.y - old.y),
                            old.z + lambda * (avg.z - old.z),
                        )
                    });
                positions.push(point);
            }
            for (vertex, &position) in self.vertices.iter_mut().zip(&positions) {
                vertex.position = position;
            }
        }
        self.recalculate_normals();
    }
}
