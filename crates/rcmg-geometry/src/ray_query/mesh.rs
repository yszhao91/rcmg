//! 带预算的三角网格射线遍历和最近命中排序。

use alloc::vec::Vec;

use super::{Ray3, RayError, RayHit, ray_triangle};

/// 三角网格射线查询的输入与输出预算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriangleMeshRayQueryLimits {
    /// 单次查询允许的最大顶点数。
    pub max_vertices: usize,
    /// 单次查询允许遍历的最大三角形数。
    pub max_triangles: usize,
    /// 最多返回的最近命中数。
    pub max_hits: usize,
}

impl Default for TriangleMeshRayQueryLimits {
    fn default() -> Self {
        Self {
            max_vertices: 1_048_576,
            max_triangles: 1_048_576,
            max_hits: 4096,
        }
    }
}

/// 三角网格中的一次射线命中。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TriangleMeshRayHit {
    /// 命中三角形在输入索引数组中的位置。
    pub triangle_index: usize,
    /// 精确三角形相交结果，包含距离、位置和重心坐标。
    pub hit: RayHit,
}

/// 三角网格射线查询的验证错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriangleMeshRayQueryError {
    /// 顶点输入超过调用方的显式预算。
    VertexBudget {
        /// 本次请求的顶点数。
        requested: usize,
        /// 调用方允许的最大顶点数。
        maximum: usize,
    },
    /// 三角形输入超过调用方的显式预算。
    TriangleBudget {
        /// 本次请求的三角形数。
        requested: usize,
        /// 调用方允许的最大三角形数。
        maximum: usize,
    },
    /// 三角形索引引用了输入顶点数组之外的位置。
    InvalidIndex {
        /// 错误三角形在输入数组中的位置。
        triangle_index: usize,
        /// 三角形中的角序号，范围为0至2。
        corner: usize,
        /// 三角形引用的顶点索引。
        vertex_index: u32,
        /// 输入顶点总数。
        vertex_count: usize,
    },
    /// 被引用的三角形含无效坐标或相交数值溢出。
    InvalidTriangle {
        /// 查询失败的三角形在输入数组中的位置。
        triangle_index: usize,
        /// 底层三角形相交的原因。
        source: RayError,
    },
}

impl core::fmt::Display for TriangleMeshRayQueryError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::VertexBudget { requested, maximum } => {
                write!(formatter, "网格顶点数{requested}超过预算{maximum}")
            }
            Self::TriangleBudget { requested, maximum } => {
                write!(formatter, "网格三角形数{requested}超过预算{maximum}")
            }
            Self::InvalidIndex {
                triangle_index,
                corner,
                vertex_index,
                vertex_count,
            } => write!(
                formatter,
                "三角形{triangle_index}的第{corner}个顶点索引{vertex_index}超出顶点数{vertex_count}"
            ),
            Self::InvalidTriangle {
                triangle_index,
                source,
            } => write!(formatter, "三角形{triangle_index}查询失败：{source}"),
        }
    }
}

#[cfg(feature = "std")]
impl std::error::Error for TriangleMeshRayQueryError {}

/// 遍历索引三角网格并返回最近的有限数量命中。
///
/// 所有索引先整体验证，避免无效输入时泄漏部分结果。只校验被三角形引用的顶点；
/// 未引用顶点不会影响相交查询。命中按距离、原三角形索引稳定排序，然后截取最近结果。
pub fn ray_triangle_mesh(
    ray: &Ray3,
    vertices: &[rcmg_core::XYZ<f64>],
    triangles: &[[u32; 3]],
    limits: TriangleMeshRayQueryLimits,
) -> Result<Vec<TriangleMeshRayHit>, TriangleMeshRayQueryError> {
    if vertices.len() > limits.max_vertices {
        return Err(TriangleMeshRayQueryError::VertexBudget {
            requested: vertices.len(),
            maximum: limits.max_vertices,
        });
    }
    if triangles.len() > limits.max_triangles {
        return Err(TriangleMeshRayQueryError::TriangleBudget {
            requested: triangles.len(),
            maximum: limits.max_triangles,
        });
    }
    for (triangle_index, triangle) in triangles.iter().enumerate() {
        for (corner, vertex_index) in triangle.iter().copied().enumerate() {
            if vertex_index as usize >= vertices.len() {
                return Err(TriangleMeshRayQueryError::InvalidIndex {
                    triangle_index,
                    corner,
                    vertex_index,
                    vertex_count: vertices.len(),
                });
            }
        }
    }

    let mut hits = Vec::new();
    for (triangle_index, [a, b, c]) in triangles.iter().copied().enumerate() {
        let intersection = ray_triangle(
            ray,
            vertices[a as usize],
            vertices[b as usize],
            vertices[c as usize],
        )
        .map_err(|source| TriangleMeshRayQueryError::InvalidTriangle {
            triangle_index,
            source,
        })?;
        if let Some(hit) = intersection {
            hits.push(TriangleMeshRayHit {
                triangle_index,
                hit,
            });
        }
    }
    hits.sort_by(|left, right| {
        left.hit
            .distance
            .total_cmp(&right.hit.distance)
            .then_with(|| left.triangle_index.cmp(&right.triangle_index))
    });
    hits.truncate(limits.max_hits);
    Ok(hits)
}
