//! 最小方差法线调用原 DenseSvd；不通过协方差列叉积假装 PCA。
extern crate alloc;
use super::super::{PointCloudError, numerics};
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_linalg::DenseMatrix;

/// 估计邻域的单位法线；方向正负未定，失败返回 None。
///
/// 查询点保留原接口，但拟合由 neighbors 的质心定义。重复/共线点、
/// 最小方差方向不唯一、非有限输入或未收敛均不发布默认法线。
pub fn estimate_normal_pca(point: XYZ<f32>, neighbors: &[XYZ<f32>]) -> Option<XYZ<f32>> {
    try_estimate_normal_pca(point, neighbors).ok()
}

/// 带明确失败原因的 PCA；单位随输入，判退化采用相对奇异谱。
pub fn try_estimate_normal_pca(
    _point: XYZ<f32>,
    neighbors: &[XYZ<f32>],
) -> Result<XYZ<f32>, PointCloudError> {
    let points: Vec<_> = neighbors.iter().copied().map(numerics::promote).collect();
    let (center, scale) = numerics::frame(&points)?;
    let mut values = Vec::with_capacity(points.len() * 3);
    for point in points {
        let p = (point - center) / scale;
        values.extend([p.x, p.y, p.z]);
    }
    let matrix = DenseMatrix::new(neighbors.len(), 3, values)
        .map_err(|_| PointCloudError::NumericalFailure)?;
    let svd = numerics::decompose(&matrix)?;
    let singular = svd.singular_values();
    // 一条线有二维法线空间；各向同性最小方向也不能冒充唯一法线。
    if svd.rank() < 2 || singular[1] - singular[2] <= singular[0] * 1.0e-12 {
        return Err(PointCloudError::Degenerate);
    }
    let v = svd.right_vectors();
    let normal = XYZ::new(v[(0, 2)] as f32, v[(1, 2)] as f32, v[(2, 2)] as f32);
    if !numerics::finite(numerics::promote(normal)) || normal.length_squared() == 0.0 {
        return Err(PointCloudError::NumericalFailure);
    }
    Ok(normal.normalize())
}
