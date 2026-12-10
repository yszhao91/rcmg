//! 保留稳定等距顺序的原邻域适配；空间索引迁移另行测量。
extern crate alloc;
use super::estimate_normal_pca;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 使用 K 近邻估计点云的所有法线
///
/// # 参数
/// - `points`: 输入点云
/// - `k`: 邻域大小
///
/// # 返回
/// 每个点的法线向量。退化邻域保留历史展示默认值 +Z；需要有效性判断时
/// 请对邻域调用 `try_estimate_normal_pca`，默认值不代表估计成功。
pub fn estimate_normals_knn(points: &[XYZ<f32>], k: usize) -> Vec<XYZ<f32>> {
    let mut normals = Vec::with_capacity(points.len());

    for (i, &point) in points.iter().enumerate() {
        // 找到 k 个最近邻
        let mut neighbors = Vec::with_capacity(k);
        let mut distances: Vec<(usize, f32)> = points
            .iter()
            .enumerate()
            .filter(|(j, _)| *j != i)
            .map(|(j, p)| (j, (*p - point).length_squared()))
            .collect();

        distances.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal));

        for (j, _) in distances.iter().take(k.min(points.len() - 1)) {
            neighbors.push(points[*j]);
        }

        if let Some(normal) = estimate_normal_pca(point, &neighbors) {
            normals.push(normal);
        } else {
            normals.push(XYZ::new(0.0, 0.0, 1.0)); // 默认法线
        }
    }

    normals
}

/// 使用半径搜索估计点云的所有法线
///
/// # 参数
/// - `points`: 输入点云
/// - `radius`: 搜索半径
///
/// # 返回
/// 每个点的法线向量。退化邻域保留历史展示默认值 +Z；需要有效性判断时
/// 请对邻域调用 `try_estimate_normal_pca`，默认值不代表估计成功。
pub fn estimate_normals_radius(points: &[XYZ<f32>], radius: f32) -> Vec<XYZ<f32>> {
    let mut normals = Vec::with_capacity(points.len());
    let radius_sq = radius * radius;

    for (i, &point) in points.iter().enumerate() {
        // 找到半径内的所有邻居
        let neighbors: Vec<XYZ<f32>> = points
            .iter()
            .enumerate()
            .filter(|(j, p)| *j != i && (**p - point).length_squared() <= radius_sq)
            .map(|(_, p)| *p)
            .collect();

        if let Some(normal) = estimate_normal_pca(point, &neighbors) {
            normals.push(normal);
        } else {
            normals.push(XYZ::new(0.0, 0.0, 1.0)); // 默认法线
        }
    }

    normals
}
