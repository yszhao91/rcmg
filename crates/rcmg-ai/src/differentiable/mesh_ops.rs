//! 可微分网格操作

use rcmg_core::XYZ;

#[cfg(not(feature = "std"))]
use alloc::{vec, vec::Vec};

/// 可微分顶点变换
///
/// 对顶点应用变换，保持梯度可追踪
///
/// # 参数
/// - `vertices`: 输入顶点
/// - `translation`: 平移向量
/// - `scale`: 缩放因子
///
/// # 返回
/// 变换后的顶点
///
/// # 示例
///
/// ```
/// use rcmg_core::XYZ;
/// use rcmg_ai::differentiable::mesh_ops::transform_vertices;
///
/// let vertices = vec![
///     XYZ::new(0.0, 0.0, 0.0),
///     XYZ::new(1.0, 0.0, 0.0),
///     XYZ::new(0.0, 1.0, 0.0),
/// ];
///
/// let translation = XYZ::new(1.0, 2.0, 3.0);
/// let scale = 2.0;
///
/// let transformed = transform_vertices(&vertices, translation, scale);
/// assert_eq!(transformed[0], XYZ::new(1.0, 2.0, 3.0));
/// assert_eq!(transformed[1], XYZ::new(3.0, 2.0, 3.0));
/// ```
pub fn transform_vertices(
    vertices: &[XYZ<f32>],
    translation: XYZ<f32>,
    scale: f32,
) -> Vec<XYZ<f32>> {
    vertices.iter().map(|&v| v * scale + translation).collect()
}

/// 计算三角形法线（可微分）
///
/// # 参数
/// - `v0, v1, v2`: 三角形顶点
///
/// # 返回
/// 归一化的法线向量
pub fn triangle_normal(v0: XYZ<f32>, v1: XYZ<f32>, v2: XYZ<f32>) -> XYZ<f32> {
    let e1 = v1 - v0;
    let e2 = v2 - v0;
    let normal = e1.cross(e2);

    let len = normal.length();
    if len > 1e-6 {
        normal / len
    } else {
        XYZ::new(0.0, 0.0, 1.0)
    }
}

/// 计算网格法线（可微分）
///
/// # 参数
/// - `vertices`: 顶点数组
/// - `indices`: 三角形索引（每 3 个索引定义一个三角形）
///
/// # 返回
/// 每个顶点的法线（面积加权平均）
///
/// # 示例
///
/// ```
/// use rcmg_core::XYZ;
/// use rcmg_ai::differentiable::mesh_ops::compute_vertex_normals;
///
/// let vertices = vec![
///     XYZ::new(0.0, 0.0, 0.0),
///     XYZ::new(1.0, 0.0, 0.0),
///     XYZ::new(0.0, 1.0, 0.0),
/// ];
///
/// let indices = vec![0, 1, 2];
///
/// let normals = compute_vertex_normals(&vertices, &indices);
/// assert_eq!(normals.len(), 3);
/// ```
pub fn compute_vertex_normals(vertices: &[XYZ<f32>], indices: &[usize]) -> Vec<XYZ<f32>> {
    let mut normals = vec![XYZ::new(0.0, 0.0, 0.0); vertices.len()];

    // 累积每个三角形的法线到顶点
    for i in (0..indices.len()).step_by(3) {
        let i0 = indices[i];
        let i1 = indices[i + 1];
        let i2 = indices[i + 2];

        let v0 = vertices[i0];
        let v1 = vertices[i1];
        let v2 = vertices[i2];

        let normal = triangle_normal(v0, v1, v2);

        normals[i0] += normal;
        normals[i1] += normal;
        normals[i2] += normal;
    }

    // 归一化
    normals
        .iter()
        .map(|&n| {
            let len = n.length();
            if len > 1e-6 {
                n / len
            } else {
                XYZ::new(0.0, 0.0, 1.0)
            }
        })
        .collect()
}

/// 可微分拉普拉斯平滑
///
/// # 参数
/// - `vertices`: 顶点数组
/// - `edges`: 边列表（每条边是一对顶点索引）
/// - `lambda`: 平滑系数（0.0 = 无平滑，1.0 = 完全平滑）
///
/// # 返回
/// 平滑后的顶点
///
/// # Panics
/// 边端点必须在 `vertices` 范围内；索引越界、容量溢出或分配失败时拒绝输入。
/// 重复边按出现次数计权，自环只计一次；空边集保留原位置。
pub fn laplacian_smooth(
    vertices: &[XYZ<f32>],
    edges: &[(usize, usize)],
    lambda: f32,
) -> Vec<XYZ<f32>> {
    use rcmg_mesh::neighborhood::{NeighborMultiplicity, VertexNeighborhoods};
    // 保留原重边权重与自环只计一次的合同；算法正文与Mesh共用。
    let directed = edges
        .iter()
        .flat_map(|&(a, b)| core::iter::once((a, b)).chain((a != b).then_some((b, a))));
    let rows = VertexNeighborhoods::from_directed_edges(
        vertices.len(),
        directed,
        NeighborMultiplicity::Occurrences,
        edges.len().checked_mul(2).expect("邻接条数溢出"),
    )
    .expect("平滑输入必须为有效顶点索引且可分配");
    vertices
        .iter()
        .enumerate()
        .map(|(vertex, &old)| {
            // 保留原可微分调用方的算术顺序，不改写成另一个代数等价式。
            rows.mean_with(vertex, |i| vertices[i])
                .map_or(old, |avg| old * (1.0 - lambda) + avg * lambda)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_transform_vertices() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ];

        let translation = XYZ::new(1.0, 2.0, 3.0);
        let scale = 2.0;

        let transformed = transform_vertices(&vertices, translation, scale);

        assert_eq!(transformed[0], XYZ::new(1.0, 2.0, 3.0));
        assert_eq!(transformed[1], XYZ::new(3.0, 2.0, 3.0));
        assert_eq!(transformed[2], XYZ::new(1.0, 4.0, 3.0));
    }

    #[test]
    fn test_triangle_normal() {
        let v0 = XYZ::new(0.0, 0.0, 0.0);
        let v1 = XYZ::new(1.0, 0.0, 0.0);
        let v2 = XYZ::new(0.0, 1.0, 0.0);

        let normal = triangle_normal(v0, v1, v2);

        assert!((normal.z - 1.0).abs() < 1e-6);
        assert!(normal.x.abs() < 1e-6);
        assert!(normal.y.abs() < 1e-6);
    }

    #[test]
    fn test_compute_vertex_normals() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ];

        let indices = vec![0, 1, 2];

        let normals = compute_vertex_normals(&vertices, &indices);

        assert_eq!(normals.len(), 3);
        for normal in &normals {
            assert!((normal.z - 1.0).abs() < 1e-5);
        }
    }

    #[test]
    fn test_laplacian_smooth() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(2.0, 1.0, 0.0),
        ];

        let edges = vec![(0, 1), (1, 2)];

        let smoothed = laplacian_smooth(&vertices, &edges, 0.5);

        // 中间顶点应该向邻居平均位置移动
        assert!(smoothed[1].x > 0.5 && smoothed[1].x < 1.5);
    }
}
