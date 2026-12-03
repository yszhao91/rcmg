//! 游戏有向距离场组合。
use crate::Vec3;

/// 球体 SDF
pub fn sphere(point: Vec3, center: Vec3, radius: f32) -> f32 {
    (point - center).length() - radius
}

/// 立方体 SDF
pub fn box_sdf(point: Vec3, center: Vec3, size: Vec3) -> f32 {
    let d = (point - center).abs() - size * 0.5;
    let outside = Vec3::new(d.x.max(0.0), d.y.max(0.0), d.z.max(0.0)).length();
    let inside = d.x.max(d.y.max(d.z)).min(0.0);
    outside + inside
}

/// 圆柱体 SDF
pub fn cylinder(point: Vec3, center: Vec3, radius: f32, height: f32) -> f32 {
    let p = point - center;
    let d = Vec3::new(
        (p.x * p.x + p.z * p.z).sqrt() - radius,
        p.y.abs() - height * 0.5,
        0.0,
    );
    d.x.max(d.y).min(0.0) + Vec3::new(d.x.max(0.0), d.y.max(0.0), 0.0).length()
}

/// 圆环 SDF
pub fn torus(point: Vec3, center: Vec3, major_radius: f32, minor_radius: f32) -> f32 {
    let p = point - center;
    let q = Vec3::new((p.x * p.x + p.z * p.z).sqrt() - major_radius, p.y, 0.0);
    Vec3::new(q.x, q.y, 0.0).length() - minor_radius
}

/// SDF 并集（Union）
pub fn union(d1: f32, d2: f32) -> f32 {
    d1.min(d2)
}

/// SDF 交集（Intersection）
pub fn intersection(d1: f32, d2: f32) -> f32 {
    d1.max(d2)
}

/// SDF 差集（Subtraction）
pub fn subtraction(d1: f32, d2: f32) -> f32 {
    (-d2).max(d1)
}

/// 平滑并集
pub fn smooth_union(d1: f32, d2: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (d2 - d1) / k).clamp(0.0, 1.0);
    d2 * (1.0 - h) + d1 * h - k * h * (1.0 - h)
}

/// 计算 SDF 梯度（法线）
pub fn gradient(sdf_fn: impl Fn(Vec3) -> f32, point: Vec3, epsilon: f32) -> Vec3 {
    let dx =
        sdf_fn(point + Vec3::new(epsilon, 0.0, 0.0)) - sdf_fn(point - Vec3::new(epsilon, 0.0, 0.0));
    let dy =
        sdf_fn(point + Vec3::new(0.0, epsilon, 0.0)) - sdf_fn(point - Vec3::new(0.0, epsilon, 0.0));
    let dz =
        sdf_fn(point + Vec3::new(0.0, 0.0, epsilon)) - sdf_fn(point - Vec3::new(0.0, 0.0, epsilon));

    Vec3::new(dx, dy, dz).normalize()
}
