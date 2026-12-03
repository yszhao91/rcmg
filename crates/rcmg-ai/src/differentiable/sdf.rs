//! 可微分有向距离场（SDF）

use rcmg_core::XYZ;

/// 球体 SDF（可微分）
///
/// # 参数
/// - `p`: 查询点
/// - `center`: 球心
/// - `radius`: 半径
///
/// # 返回
/// 有向距离（负值表示在球内）
///
/// # 示例
///
/// ```
/// use rcmg_core::XYZ;
/// use rcmg_ai::differentiable::sdf::sphere_sdf;
///
/// let p = XYZ::new(2.0, 0.0, 0.0);
/// let center = XYZ::new(0.0, 0.0, 0.0);
/// let radius = 1.0;
///
/// let dist = sphere_sdf(p, center, radius);
/// assert!((dist - 1.0).abs() < 1e-6);
/// ```
pub fn sphere_sdf(p: XYZ<f32>, center: XYZ<f32>, radius: f32) -> f32 {
    (p - center).length() - radius
}

/// 盒子 SDF（可微分）
///
/// # 参数
/// - `p`: 查询点
/// - `center`: 盒子中心
/// - `half_extents`: 半边长
///
/// # 返回
/// 有向距离
pub fn box_sdf(p: XYZ<f32>, center: XYZ<f32>, half_extents: XYZ<f32>) -> f32 {
    let q = (p - center).abs() - half_extents;
    let outside = XYZ::new(q.x.max(0.0), q.y.max(0.0), q.z.max(0.0)).length();
    let inside = q.x.max(q.y.max(q.z)).min(0.0);
    outside + inside
}

/// 平面 SDF（可微分）
///
/// # 参数
/// - `p`: 查询点
/// - `normal`: 平面法线（归一化）
/// - `distance`: 平面到原点的距离
///
/// # 返回
/// 有向距离
pub fn plane_sdf(p: XYZ<f32>, normal: XYZ<f32>, distance: f32) -> f32 {
    p.dot(normal) - distance
}

/// 圆环 SDF（可微分）
///
/// # 参数
/// - `p`: 查询点
/// - `center`: 圆环中心
/// - `major_radius`: 主半径（圆环中心到管道中心的距离）
/// - `minor_radius`: 次半径（管道半径）
///
/// # 返回
/// 有向距离
pub fn torus_sdf(p: XYZ<f32>, center: XYZ<f32>, major_radius: f32, minor_radius: f32) -> f32 {
    let q = p - center;
    let xy_dist = (q.x * q.x + q.y * q.y).sqrt();
    let d = XYZ::new(xy_dist - major_radius, q.z, 0.0);
    d.length() - minor_radius
}

/// SDF 梯度（数值微分）
///
/// # 参数
/// - `sdf_fn`: SDF 函数
/// - `p`: 查询点
/// - `epsilon`: 微分步长
///
/// # 返回
/// 梯度向量（指向距离增加的方向）
///
/// # 示例
///
/// ```
/// use rcmg_core::XYZ;
/// use rcmg_ai::differentiable::sdf::{sphere_sdf, sdf_gradient};
///
/// let p = XYZ::new(2.0, 0.0, 0.0);
/// let center = XYZ::new(0.0, 0.0, 0.0);
/// let radius = 1.0;
///
/// let grad = sdf_gradient(|q| sphere_sdf(q, center, radius), p, 1e-4);
///
/// // 梯度应该指向远离球心的方向
/// assert!(grad.x > 0.9);
/// assert!(grad.y.abs() < 0.1);
/// assert!(grad.z.abs() < 0.1);
/// ```
pub fn sdf_gradient<F>(sdf_fn: F, p: XYZ<f32>, epsilon: f32) -> XYZ<f32>
where
    F: Fn(XYZ<f32>) -> f32,
{
    let dx = XYZ::new(epsilon, 0.0, 0.0);
    let dy = XYZ::new(0.0, epsilon, 0.0);
    let dz = XYZ::new(0.0, 0.0, epsilon);

    let grad_x = (sdf_fn(p + dx) - sdf_fn(p - dx)) / (2.0 * epsilon);
    let grad_y = (sdf_fn(p + dy) - sdf_fn(p - dy)) / (2.0 * epsilon);
    let grad_z = (sdf_fn(p + dz) - sdf_fn(p - dz)) / (2.0 * epsilon);

    XYZ::new(grad_x, grad_y, grad_z)
}

/// SDF 法线（归一化梯度）
///
/// # 参数
/// - `sdf_fn`: SDF 函数
/// - `p`: 查询点
/// - `epsilon`: 微分步长
///
/// # 返回
/// 归一化的法线向量
pub fn sdf_normal<F>(sdf_fn: F, p: XYZ<f32>, epsilon: f32) -> XYZ<f32>
where
    F: Fn(XYZ<f32>) -> f32,
{
    let grad = sdf_gradient(sdf_fn, p, epsilon);
    let len = grad.length();
    if len > 1e-6 {
        grad / len
    } else {
        XYZ::new(0.0, 0.0, 1.0)
    }
}

/// SDF 并集（可微分）
pub fn sdf_union(d1: f32, d2: f32) -> f32 {
    d1.min(d2)
}

/// SDF 交集（可微分）
pub fn sdf_intersection(d1: f32, d2: f32) -> f32 {
    d1.max(d2)
}

/// SDF 差集（可微分）
pub fn sdf_subtraction(d1: f32, d2: f32) -> f32 {
    d1.max(-d2)
}

/// SDF 平滑并集（可微分）
///
/// # 参数
/// - `d1, d2`: 两个 SDF 值
/// - `k`: 平滑系数（越大越平滑）
pub fn sdf_smooth_union(d1: f32, d2: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (d2 - d1) / k).clamp(0.0, 1.0);
    d2 * (1.0 - h) + d1 * h - k * h * (1.0 - h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sphere_sdf() {
        let center = XYZ::new(0.0, 0.0, 0.0);
        let radius = 1.0;

        // 球面上的点
        let p1 = XYZ::new(1.0, 0.0, 0.0);
        assert!((sphere_sdf(p1, center, radius)).abs() < 1e-6);

        // 球外的点
        let p2 = XYZ::new(2.0, 0.0, 0.0);
        assert!((sphere_sdf(p2, center, radius) - 1.0).abs() < 1e-6);

        // 球内的点
        let p3 = XYZ::new(0.5, 0.0, 0.0);
        assert!(sphere_sdf(p3, center, radius) < 0.0);
    }

    #[test]
    fn test_box_sdf() {
        let center = XYZ::new(0.0, 0.0, 0.0);
        let half_extents = XYZ::new(1.0, 1.0, 1.0);

        // 盒子中心
        let p1 = XYZ::new(0.0, 0.0, 0.0);
        assert!(box_sdf(p1, center, half_extents) < 0.0);

        // 盒子外
        let p2 = XYZ::new(2.0, 0.0, 0.0);
        assert!(box_sdf(p2, center, half_extents) > 0.0);
    }

    #[test]
    fn test_plane_sdf() {
        let normal = XYZ::new(0.0, 1.0, 0.0);
        let distance = 0.0;

        let p1 = XYZ::new(0.0, 1.0, 0.0);
        assert!((plane_sdf(p1, normal, distance) - 1.0).abs() < 1e-6);

        let p2 = XYZ::new(0.0, -1.0, 0.0);
        assert!((plane_sdf(p2, normal, distance) + 1.0).abs() < 1e-6);
    }

    #[test]
    fn test_sdf_gradient() {
        let center = XYZ::new(0.0, 0.0, 0.0);
        let radius = 1.0;

        let p = XYZ::new(2.0, 0.0, 0.0);
        let grad = sdf_gradient(|q| sphere_sdf(q, center, radius), p, 1e-4);

        // 梯度应该指向 +X 方向
        assert!(grad.x > 0.9);
        assert!(grad.y.abs() < 0.1);
        assert!(grad.z.abs() < 0.1);
    }

    #[test]
    fn test_sdf_normal() {
        let center = XYZ::new(0.0, 0.0, 0.0);
        let radius = 1.0;

        let p = XYZ::new(2.0, 0.0, 0.0);
        let normal = sdf_normal(|q| sphere_sdf(q, center, radius), p, 1e-4);

        // 法线应该是归一化的
        assert!((normal.length() - 1.0).abs() < 1e-5);
        assert!(normal.x > 0.9);
    }

    #[test]
    fn test_sdf_operations() {
        assert_eq!(sdf_union(1.0, 2.0), 1.0);
        assert_eq!(sdf_intersection(1.0, 2.0), 2.0);
        assert_eq!(sdf_subtraction(2.0, 1.0), 2.0);
    }

    #[test]
    fn test_sdf_smooth_union() {
        let d1 = 1.0;
        let d2 = 2.0;
        let k = 0.5;

        let result = sdf_smooth_union(d1, d2, k);

        // 平滑并集应该在两个值之间
        assert!(result >= d1 - k);
        assert!(result <= d1);
    }
}
