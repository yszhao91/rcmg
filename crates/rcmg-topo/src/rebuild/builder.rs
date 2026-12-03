//! 保真索引重建：面顺序与绕序一对一，不兼任重复面/材料清理。
use super::{TopologyMesh, TopologyRebuildError, TopologyValidation, validation};
use rcmg_spatial::Triangle;

/// 按请求公差焊接顶点并保留全部源面的拓扑重建器。
pub struct TopologyBuilder {
    /// 模型空间的绝对长度公差，单位与输入坐标一致。
    pub tolerance: f32,
}

impl TopologyBuilder {
    /// 配置焊接公差；执行时检查有限性、正值和原焊接核的平方表示范围。
    pub fn new(tolerance: f32) -> Self {
        Self { tolerance }
    }

    /// 重建索引，成功时源面与输出面按顺序一对一，角点绕序保持。
    ///
    /// 只允许原首匹配焊接移动角点；不隐式删面、去重或反转法向。
    /// 输入严格退化或焊接使面折叠/共线时返回错误；空输入合法。
    /// 这不是闭合性、完整流形性或自相交认证。
    pub fn rebuild(&self, triangles: &[Triangle]) -> Result<TopologyMesh, TopologyRebuildError> {
        let squared = self.tolerance * self.tolerance;
        if !self.tolerance.is_finite()
            || self.tolerance <= 0.0
            || !squared.is_finite()
            || squared <= 0.0
        {
            return Err(TopologyRebuildError::InvalidTolerance);
        }
        for (face, triangle) in triangles.iter().enumerate() {
            if validation::is_degenerate(triangle.vertices, face)? {
                return Err(TopologyRebuildError::DegenerateInput { face });
            }
        }
        let mesh = TopologyMesh::from_triangles(triangles, self.tolerance);
        // 原索引焊接核会略去角点合并的面；严格门面禁止把这种损失发布为成功。
        if mesh.faces.len() != triangles.len() {
            return Err(TopologyRebuildError::WeldCollapsed {
                input_faces: triangles.len(),
                output_faces: mesh.faces.len(),
            });
        }
        for face in 0..mesh.faces.len() {
            if validation::face_is_degenerate(&mesh, face)? {
                return Err(TopologyRebuildError::WeldDegenerate { face });
            }
        }
        Ok(mesh)
    }

    /// 查询边使用次数；结果不含顶点扇、自相交及绕序一致性认证。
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
