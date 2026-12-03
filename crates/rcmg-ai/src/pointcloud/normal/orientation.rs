//! 法线正负朝向是独立于 PCA 的显示/视点策略。
extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 法线方向一致性调整（使法线朝向一致）
///
/// # 参数
/// - `normals`: 输入法线
/// - `viewpoint`: 视点位置
/// - `points`: 对应的点云
///
/// # 返回
/// 调整后的法线
pub fn orient_normals_towards_viewpoint(
    normals: &[XYZ<f32>],
    viewpoint: XYZ<f32>,
    points: &[XYZ<f32>],
) -> Vec<XYZ<f32>> {
    normals
        .iter()
        .zip(points.iter())
        .map(|(&normal, &point)| {
            let to_viewpoint = viewpoint - point;
            if normal.dot(to_viewpoint) < 0.0 {
                -normal
            } else {
                normal
            }
        })
        .collect()
}
