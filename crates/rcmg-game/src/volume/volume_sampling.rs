//! 体积采样，与等值面拓扑提取分离。
use crate::Vec3;
use std::vec::Vec;

mod ray;
pub use ray::{ray_march, try_ray_march, RayMarchError};

/// 球形采样
///
/// 在球体内均匀采样点
pub fn sample_sphere(center: Vec3, radius: f32, num_samples: usize, seed: u32) -> Vec<Vec3> {
    let mut samples = Vec::new();
    let mut rng = seed;
    let mut rand = || {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (rng as f32) / (u32::MAX as f32)
    };

    for _ in 0..num_samples {
        // 均匀球体采样
        let theta = rand() * 2.0 * core::f32::consts::PI;
        let phi = (rand() * 2.0 - 1.0).acos();
        let r = radius * rand().cbrt();

        let x = r * phi.sin() * theta.cos();
        let y = r * phi.sin() * theta.sin();
        let z = r * phi.cos();

        samples.push(center + Vec3::new(x, y, z));
    }

    samples
}
