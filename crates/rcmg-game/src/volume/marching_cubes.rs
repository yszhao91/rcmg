//! 游戏网格只投影标量载荷，分类、插值和共享边缓存归公共 Mesh 核。
use super::VoxelGrid;
use crate::Vec3;
use rcmg_mesh::isosurface::{marching_cubes, IsosurfaceError, IsosurfaceOptions, ScalarGrid};
use std::vec::Vec;

/// 保持原游戏三角形输出合同。
#[derive(Debug, Clone, Copy)]
pub struct Triangle {
    /// 第一个顶点。
    pub v0: Vec3,
    /// 第二个顶点。
    pub v1: Vec3,
    /// 第三个顶点。
    pub v2: Vec3,
}

/// 经典 MC 提取；位置以原采样格索引为单位，保留原公开入口。
///
/// 完整处理 256 类，但不提供 MC33 的歧义拓扑保证。
/// # Panics
/// 非法输入或超出默认额度时明确失败；需要处理错误的调用方使用
/// [`try_extract_surface`]，不能把失败当作空场。
pub fn extract_surface(grid: &VoxelGrid, iso_level: f32) -> Vec<Triangle> {
    try_extract_surface(
        grid,
        IsosurfaceOptions {
            iso_level,
            ..Default::default()
        },
    )
    .expect("经典 MC 提取失败；可失败输入请使用 try_extract_surface")
}

/// 显式提供空间尺度和额度；失败时不返回部分三角形。
pub fn try_extract_surface(
    grid: &VoxelGrid,
    options: IsosurfaceOptions,
) -> Result<Vec<Triangle>, IsosurfaceError> {
    let mesh = marching_cubes(
        ScalarGrid {
            dimensions: [grid.width, grid.height, grid.depth],
            values: &grid.data,
        },
        options,
    )?;
    let mut triangles = Vec::new();
    triangles
        .try_reserve_exact(mesh.triangles.len())
        .map_err(|_| IsosurfaceError::Allocation)?;
    for indices in mesh.triangles {
        let [a, b, c] = indices.map(|i| mesh.vertices[i]);
        let vector = |p: [f32; 3]| Vec3::new(p[0], p[1], p[2]);
        triangles.push(Triangle {
            v0: vector(a),
            v1: vector(b),
            v2: vector(c),
        });
    }
    Ok(triangles)
}
