//! 细分曲面
//!
//! 实现 Catmull-Clark 和 Loop 细分算法。

use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 半边数据结构，用于细分曲面
#[derive(Debug, Clone)]
pub struct HalfEdgeMesh {
    /// 顶点位置
    pub vertices: Vec<XYZ<f32>>,
    /// 面（每个面是顶点索引列表）
    pub faces: Vec<Vec<usize>>,
}

impl HalfEdgeMesh {
    /// 创建新的半边网格
    pub fn new(vertices: Vec<XYZ<f32>>, faces: Vec<Vec<usize>>) -> Self {
        Self { vertices, faces }
    }

    /// 原无预算入口；合法输入仍返回细分网格，委托唯一内核。
    ///
    /// # Panics
    /// 非法拓扑会失败；新调用方应使用`subdivide_catmull_clark`取得错误和显式预算。
    pub fn catmull_clark_subdivide(&self) -> Self {
        let input = super::IndexedPolygonMesh {
            vertices: self.vertices.iter().map(|p| [p.x, p.y, p.z]).collect(),
            faces: self.faces.clone(),
        };
        let result = super::subdivide_catmull_clark(
            &input,
            super::CatmullClarkOptions { iterations: 1 },
            super::catmull_clark::legacy_limits(),
        )
        .expect("Catmull-Clark输入必须是合法定向流形");
        Self::new(
            result
                .mesh
                .vertices
                .into_iter()
                .map(|[x, y, z]| XYZ::new(x, y, z))
                .collect(),
            result.mesh.faces,
        )
    }

    /// 在显式输入和输出规模预算下细分合法的定向三角二流形。
    pub fn loop_subdivide(
        &self,
        limits: super::LoopSubdivisionLimits,
    ) -> Result<Self, super::LoopSubdivisionError> {
        super::checked_loop::validate_input_limits(self.vertices.len(), self.faces.len(), limits)?;
        let mut triangles = Vec::with_capacity(self.faces.len());
        for (face, indices) in self.faces.iter().enumerate() {
            let [a, b, c] = indices.as_slice() else {
                return Err(super::LoopSubdivisionError::NonTriangleFace {
                    face,
                    vertex_count: indices.len(),
                });
            };
            triangles.push([*a, *b, *c]);
        }
        let vertices = self
            .vertices
            .iter()
            .map(|point| [point.x, point.y, point.z])
            .collect();
        let result = super::subdivide_loop_triangles(
            &crate::simplification::IndexedTriangleMesh {
                vertices,
                triangles,
            },
            super::LoopSubdivisionOptions { iterations: 1 },
            limits,
        )?;
        let vertices = result
            .mesh
            .vertices
            .into_iter()
            .map(|[x, y, z]| XYZ::new(x, y, z))
            .collect();
        let faces = result
            .mesh
            .triangles
            .into_iter()
            .map(|triangle| triangle.to_vec())
            .collect();
        Ok(Self::new(vertices, faces))
    }
}

#[cfg(test)]
#[path = "surface/tests.rs"]
mod tests;
