//! 保留原Game采样合同；通用策略的进一步Owner/输入审查另列。
use crate::Vec3;
extern crate alloc;
use alloc::vec::Vec;
/// 2D 分层采样
///
/// 将区域划分为网格，每个网格内随机采样一个点
///
/// # 参数
///
/// - `width`, `height`: 区域尺寸
/// - `strata_x`, `strata_y`: 网格划分数量
/// - `seed`: 随机种子
pub fn sample_2d(
    width: f32,
    height: f32,
    strata_x: usize,
    strata_y: usize,
    seed: u32,
) -> Vec<(f32, f32)> {
    let mut samples = Vec::new();
    let mut rng = seed;
    let mut rand = || {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (rng as f32) / (u32::MAX as f32)
    };

    let cell_width = width / strata_x as f32;
    let cell_height = height / strata_y as f32;

    for sy in 0..strata_y {
        for sx in 0..strata_x {
            let x = (sx as f32 + rand()) * cell_width;
            let y = (sy as f32 + rand()) * cell_height;
            samples.push((x, y));
        }
    }

    samples
}

/// 3D 分层采样
pub fn sample_3d(
    width: f32,
    height: f32,
    depth: f32,
    strata_x: usize,
    strata_y: usize,
    strata_z: usize,
    seed: u32,
) -> Vec<Vec3> {
    let mut samples = Vec::new();
    let mut rng = seed;
    let mut rand = || {
        rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
        (rng as f32) / (u32::MAX as f32)
    };

    let cell_width = width / strata_x as f32;
    let cell_height = height / strata_y as f32;
    let cell_depth = depth / strata_z as f32;

    for sz in 0..strata_z {
        for sy in 0..strata_y {
            for sx in 0..strata_x {
                let x = (sx as f32 + rand()) * cell_width;
                let y = (sy as f32 + rand()) * cell_height;
                let z = (sz as f32 + rand()) * cell_depth;
                samples.push(Vec3::new(x, y, z));
            }
        }
    }

    samples
}
