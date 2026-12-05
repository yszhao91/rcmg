//! 资源预算只由调用方选择；受限入口与无预算入口共用QEM实现。
use super::{
    IndexedTriangleMesh, MeshSimplificationError, MeshSimplificationOptions,
    MeshSimplificationResult,
};

/// 调用方为输入及算法工作设置的上限。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MeshSimplificationLimits {
    /// 输入顶点上限。
    pub max_vertices: usize,
    /// 输入三角形上限。
    pub max_triangles: usize,
    /// 允许的边折叠上限。
    pub max_collapses: usize,
}

impl Default for MeshSimplificationLimits {
    fn default() -> Self {
        Self {
            max_vertices: 256,
            max_triangles: 512,
            max_collapses: 64,
        }
    }
}

/// 声明预算且要求有限误差/目标不超过输入的调用合同。
/// 不传预算的原入口仍允许正无穷误差与大于输入的目标，不收窄其合法域。
pub fn simplify_indexed_triangle_mesh_with_limits(
    mesh: &IndexedTriangleMesh,
    options: MeshSimplificationOptions,
    limits: MeshSimplificationLimits,
) -> Result<MeshSimplificationResult, MeshSimplificationError> {
    if mesh.vertices.len() > limits.max_vertices {
        return Err(MeshSimplificationError::VertexBudget {
            requested: mesh.vertices.len(),
            maximum: limits.max_vertices,
        });
    }
    if mesh.triangles.len() > limits.max_triangles {
        return Err(MeshSimplificationError::TriangleBudget {
            requested: mesh.triangles.len(),
            maximum: limits.max_triangles,
        });
    }
    if options.maximum_collapses > limits.max_collapses {
        return Err(MeshSimplificationError::CollapseBudget {
            requested: options.maximum_collapses,
            maximum: limits.max_collapses,
        });
    }
    if options.target_triangle_count == 0
        || options.target_triangle_count > mesh.triangles.len()
        || !options.maximum_error.is_finite()
        || options.maximum_error < 0.0
        || !options.weld_tolerance.is_finite()
        || options.weld_tolerance <= 0.0
        || !options.feature_angle_degrees.is_finite()
        || !(0.0..180.0).contains(&options.feature_angle_degrees)
        || options.maximum_collapses == 0
    {
        return Err(MeshSimplificationError::InvalidOptions);
    }
    super::simplify_indexed_triangle_mesh(mesh, options)
}
