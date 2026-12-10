//! 保留原Game采样合同；通用策略的进一步Owner/输入审查另列。
use crate::Vec3;
/// 余弦加权半球采样
///
/// 用于漫反射光照计算
pub fn cosine_weighted_hemisphere(u: f32, v: f32) -> Vec3 {
    let phi = 2.0 * core::f32::consts::PI * u;
    let cos_theta = (1.0 - v).sqrt();
    let sin_theta = v.sqrt();

    Vec3::new(sin_theta * phi.cos(), sin_theta * phi.sin(), cos_theta)
}

/// GGX 重要性采样
///
/// 用于镜面反射光照计算
///
/// # 参数
///
/// - `u`, `v`: 随机数 [0, 1]
/// - `roughness`: 粗糙度
pub fn ggx_importance_sample(u: f32, v: f32, roughness: f32) -> Vec3 {
    let alpha = roughness * roughness;
    let phi = 2.0 * core::f32::consts::PI * u;

    let cos_theta = ((1.0 - v) / (1.0 + (alpha * alpha - 1.0) * v)).sqrt();
    let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

    Vec3::new(sin_theta * phi.cos(), sin_theta * phi.sin(), cos_theta)
}

/// 均匀球面采样
pub fn uniform_sphere(u: f32, v: f32) -> Vec3 {
    let phi = 2.0 * core::f32::consts::PI * u;
    let cos_theta = 1.0 - 2.0 * v;
    let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

    Vec3::new(sin_theta * phi.cos(), sin_theta * phi.sin(), cos_theta)
}

/// 均匀圆盘采样
pub fn uniform_disk(u: f32, v: f32) -> (f32, f32) {
    let r = u.sqrt();
    let theta = 2.0 * core::f32::consts::PI * v;
    (r * theta.cos(), r * theta.sin())
}
