//! 采样算法模块
//!
//! 提供各种高级采样算法

extern crate alloc;
use crate::Vec3;
use alloc::vec::Vec;

/// 分层采样（Stratified Sampling）
pub mod stratified {
    use super::*;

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
}

/// 蓝噪声采样（Blue Noise）
pub mod blue_noise {
    use super::*;

    /// Mitchell's Best Candidate 算法
    ///
    /// 生成蓝噪声分布的点
    ///
    /// # 参数
    ///
    /// - `width`, `height`: 区域尺寸
    /// - `num_samples`: 采样数量
    /// - `num_candidates`: 每次尝试的候选点数量（越大质量越好，但越慢）
    /// - `seed`: 随机种子
    pub fn mitchell_best_candidate(
        width: f32,
        height: f32,
        num_samples: usize,
        num_candidates: usize,
        seed: u32,
    ) -> Vec<(f32, f32)> {
        let mut samples = Vec::new();
        let mut rng = seed;
        let mut rand = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng as f32) / (u32::MAX as f32)
        };

        // 第一个点随机放置
        samples.push((rand() * width, rand() * height));

        for _ in 1..num_samples {
            let mut best_candidate = (0.0, 0.0);
            let mut best_distance = 0.0;

            // 生成多个候选点，选择距离现有点最远的
            for _ in 0..num_candidates {
                let candidate = (rand() * width, rand() * height);

                // 计算到最近点的距离
                let mut min_dist = f32::INFINITY;
                for &sample in &samples {
                    let dx = candidate.0 - sample.0;
                    let dy = candidate.1 - sample.1;
                    let dist = (dx * dx + dy * dy).sqrt();
                    min_dist = min_dist.min(dist);
                }

                if min_dist > best_distance {
                    best_distance = min_dist;
                    best_candidate = candidate;
                }
            }

            samples.push(best_candidate);
        }

        samples
    }
}

/// Halton 序列
pub mod halton {
    use super::*;

    /// 计算 Halton 序列的第 n 项
    ///
    /// # 参数
    ///
    /// - `index`: 序列索引
    /// - `base`: 基数（通常使用质数：2, 3, 5, 7...）
    pub fn halton(index: usize, base: usize) -> f32 {
        let mut result = 0.0;
        let mut f = 1.0 / base as f32;
        let mut i = index;

        while i > 0 {
            result += f * (i % base) as f32;
            i /= base;
            f /= base as f32;
        }

        result
    }

    /// 生成 2D Halton 序列
    ///
    /// 使用基数 2 和 3
    pub fn sequence_2d(num_samples: usize) -> Vec<(f32, f32)> {
        (0..num_samples)
            .map(|i| (halton(i, 2), halton(i, 3)))
            .collect()
    }

    /// 生成 3D Halton 序列
    ///
    /// 使用基数 2, 3, 5
    pub fn sequence_3d(num_samples: usize) -> Vec<Vec3> {
        (0..num_samples)
            .map(|i| Vec3::new(halton(i, 2), halton(i, 3), halton(i, 5)))
            .collect()
    }
}

/// Hammersley 序列
pub mod hammersley {
    use super::*;

    /// 计算 Van der Corput 序列（基数 2）
    fn van_der_corput(mut n: usize) -> f32 {
        let mut result = 0.0;
        let mut denom = 2.0;

        while n > 0 {
            if n & 1 == 1 {
                result += 1.0 / denom;
            }
            n >>= 1;
            denom *= 2.0;
        }

        result
    }

    /// 生成 2D Hammersley 序列
    pub fn sequence_2d(num_samples: usize) -> Vec<(f32, f32)> {
        (0..num_samples)
            .map(|i| {
                let x = i as f32 / num_samples as f32;
                let y = van_der_corput(i);
                (x, y)
            })
            .collect()
    }

    /// 半球面 Hammersley 采样（用于重要性采样）
    pub fn hemisphere_samples(num_samples: usize) -> Vec<Vec3> {
        (0..num_samples)
            .map(|i| {
                let u = i as f32 / num_samples as f32;
                let v = van_der_corput(i);

                // 转换到半球面
                let phi = v * 2.0 * core::f32::consts::PI;
                let cos_theta = 1.0 - u;
                let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

                Vec3::new(sin_theta * phi.cos(), sin_theta * phi.sin(), cos_theta)
            })
            .collect()
    }
}

/// 重要性采样（Importance Sampling）
pub mod importance {
    use super::*;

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
}

/// 低差异序列（Low-Discrepancy Sequences）
pub mod low_discrepancy {
    /// Sobol 序列（简化版）
    ///
    /// 完整实现需要方向数表
    pub struct SobolSequence {
        index: usize,
    }

    impl SobolSequence {
        pub fn new() -> Self {
            Self { index: 0 }
        }

        /// 获取下一个 2D 样本
        pub fn next_2d(&mut self) -> (f32, f32) {
            self.index += 1;
            // 简化版：使用 Halton 序列代替
            let x = super::halton::halton(self.index, 2);
            let y = super::halton::halton(self.index, 3);
            (x, y)
        }
    }

    impl Default for SobolSequence {
        fn default() -> Self {
            Self::new()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stratified_2d() {
        let samples = stratified::sample_2d(10.0, 10.0, 4, 4, 42);
        assert_eq!(samples.len(), 16);

        // 验证所有点都在范围内
        for &(x, y) in &samples {
            assert!((0.0..=10.0).contains(&x));
            assert!((0.0..=10.0).contains(&y));
        }
    }

    #[test]
    fn test_blue_noise() {
        let samples = blue_noise::mitchell_best_candidate(10.0, 10.0, 20, 10, 42);
        assert_eq!(samples.len(), 20);
    }

    #[test]
    fn test_halton_sequence() {
        let samples = halton::sequence_2d(10);
        assert_eq!(samples.len(), 10);

        // Halton 序列应该在 [0, 1] 范围内
        for &(x, y) in &samples {
            assert!((0.0..=1.0).contains(&x));
            assert!((0.0..=1.0).contains(&y));
        }
    }

    #[test]
    fn test_hammersley_sequence() {
        let samples = hammersley::sequence_2d(10);
        assert_eq!(samples.len(), 10);
    }

    #[test]
    fn test_hemisphere_sampling() {
        let samples = hammersley::hemisphere_samples(100);
        assert_eq!(samples.len(), 100);

        // 验证所有点都在单位半球上
        for sample in &samples {
            assert!((sample.length() - 1.0).abs() < 1e-5);
            assert!(sample.z >= 0.0); // 半球
        }
    }

    #[test]
    fn test_importance_sampling() {
        let sample = importance::cosine_weighted_hemisphere(0.5, 0.5);
        assert!((sample.length() - 1.0).abs() < 1e-5);
    }
}
