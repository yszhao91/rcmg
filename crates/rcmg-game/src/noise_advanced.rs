//! 高级噪声算法
//!
//! 提供比 Perlin 更多样的噪声类型

extern crate alloc;
use alloc::vec::Vec;

/// Simplex 噪声（比 Perlin 更快，无方向性）
pub struct SimplexNoise {
    perm: [u8; 512],
}

impl SimplexNoise {
    /// 创建新的 Simplex 噪声生成器
    pub fn new(seed: u32) -> Self {
        let mut perm = [0u8; 512];

        for (i, item) in perm.iter_mut().enumerate().take(256) {
            *item = i as u8;
        }

        let mut rng = seed;
        for i in (1..256).rev() {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            let j = (rng % (i as u32 + 1)) as usize;
            perm.swap(i, j);
        }

        for i in 0..256 {
            perm[i + 256] = perm[i];
        }

        Self { perm }
    }

    /// 2D Simplex 噪声
    pub fn noise2d(&self, x: f32, y: f32) -> f32 {
        const F2: f32 = 0.366_025_4; // (sqrt(3)-1)/2
        const G2: f32 = 0.211_324_87; // (3-sqrt(3))/6

        let s = (x + y) * F2;
        let i = (x + s).floor();
        let j = (y + s).floor();

        let t = (i + j) * G2;
        let x0 = x - (i - t);
        let y0 = y - (j - t);

        let (i1, j1) = if x0 > y0 { (1, 0) } else { (0, 1) };

        let x1 = x0 - i1 as f32 + G2;
        let y1 = y0 - j1 as f32 + G2;
        let x2 = x0 - 1.0 + 2.0 * G2;
        let y2 = y0 - 1.0 + 2.0 * G2;

        let ii = (i as i32 & 255) as usize;
        let jj = (j as i32 & 255) as usize;

        let gi0 = self.perm[ii + self.perm[jj] as usize] % 12;
        let gi1 = self.perm[ii + i1 + self.perm[jj + j1] as usize] % 12;
        let gi2 = self.perm[ii + 1 + self.perm[jj + 1] as usize] % 12;

        let t0 = 0.5 - x0 * x0 - y0 * y0;
        let n0 = if t0 < 0.0 {
            0.0
        } else {
            let t0 = t0 * t0;
            t0 * t0 * grad2(gi0, x0, y0)
        };

        let t1 = 0.5 - x1 * x1 - y1 * y1;
        let n1 = if t1 < 0.0 {
            0.0
        } else {
            let t1 = t1 * t1;
            t1 * t1 * grad2(gi1, x1, y1)
        };

        let t2 = 0.5 - x2 * x2 - y2 * y2;
        let n2 = if t2 < 0.0 {
            0.0
        } else {
            let t2 = t2 * t2;
            t2 * t2 * grad2(gi2, x2, y2)
        };

        70.0 * (n0 + n1 + n2)
    }
}

fn grad2(hash: u8, x: f32, y: f32) -> f32 {
    let h = hash & 7;
    let u = if h < 4 { x } else { y };
    let v = if h < 4 { y } else { x };
    (if h & 1 == 0 { u } else { -u }) + (if h & 2 == 0 { v } else { -v })
}

/// Worley/Cellular 噪声（细胞、裂纹效果）
pub struct WorleyNoise {
    seed: u32,
}

impl WorleyNoise {
    pub fn new(seed: u32) -> Self {
        Self { seed }
    }

    /// 2D Worley 噪声
    ///
    /// # 返回
    ///
    /// (最近距离, 第二近距离)
    pub fn noise2d(&self, x: f32, y: f32) -> (f32, f32) {
        let xi = x.floor() as i32;
        let yi = y.floor() as i32;

        let mut min_dist1 = f32::INFINITY;
        let mut min_dist2 = f32::INFINITY;

        for dy in -1..=1 {
            for dx in -1..=1 {
                let cell_x = xi + dx;
                let cell_y = yi + dy;

                let (px, py) = self.cell_point(cell_x, cell_y);

                let dist_x = x - px;
                let dist_y = y - py;
                let dist = (dist_x * dist_x + dist_y * dist_y).sqrt();

                if dist < min_dist1 {
                    min_dist2 = min_dist1;
                    min_dist1 = dist;
                } else if dist < min_dist2 {
                    min_dist2 = dist;
                }
            }
        }

        (min_dist1, min_dist2)
    }

    fn cell_point(&self, cell_x: i32, cell_y: i32) -> (f32, f32) {
        let mut hash = self.seed;
        hash = hash.wrapping_add(cell_x as u32);
        hash = hash.wrapping_mul(1664525).wrapping_add(1013904223);
        hash = hash.wrapping_add(cell_y as u32);
        hash = hash.wrapping_mul(1664525).wrapping_add(1013904223);

        let fx = (hash as f32) / (u32::MAX as f32);
        hash = hash.wrapping_mul(1664525).wrapping_add(1013904223);
        let fy = (hash as f32) / (u32::MAX as f32);

        (cell_x as f32 + fx, cell_y as f32 + fy)
    }
}

/// Domain Warping（域扭曲）
pub struct DomainWarp {
    noise1: SimplexNoise,
    noise2: SimplexNoise,
}

impl DomainWarp {
    pub fn new(seed: u32) -> Self {
        Self {
            noise1: SimplexNoise::new(seed),
            noise2: SimplexNoise::new(seed.wrapping_add(1)),
        }
    }

    /// 域扭曲噪声
    ///
    /// # 参数
    ///
    /// - `x`, `y`: 输入坐标
    /// - `warp_strength`: 扭曲强度
    pub fn warp2d(&self, x: f32, y: f32, warp_strength: f32) -> f32 {
        let offset_x = self.noise1.noise2d(x, y) * warp_strength;
        let offset_y = self.noise2.noise2d(x, y) * warp_strength;

        self.noise1.noise2d(x + offset_x, y + offset_y)
    }
}

/// Ridged 噪声（山脊效果）
pub fn ridged_noise(noise_value: f32) -> f32 {
    1.0 - noise_value.abs()
}

/// Billow 噪声（云朵效果）
pub fn billow_noise(noise_value: f32) -> f32 {
    noise_value.abs()
}

/// Turbulence（湍流）
pub fn turbulence(noise: &SimplexNoise, x: f32, y: f32, octaves: u32) -> f32 {
    let mut total = 0.0;
    let mut frequency = 1.0;
    let mut amplitude = 1.0;

    for _ in 0..octaves {
        total += noise.noise2d(x * frequency, y * frequency).abs() * amplitude;
        frequency *= 2.0;
        amplitude *= 0.5;
    }

    total
}

/// 噪声组合器
pub struct NoiseCombiner {
    noises: Vec<(SimplexNoise, f32)>, // (噪声, 权重)
}

impl NoiseCombiner {
    pub fn new() -> Self {
        Self { noises: Vec::new() }
    }

    pub fn add_layer(&mut self, seed: u32, weight: f32) {
        self.noises.push((SimplexNoise::new(seed), weight));
    }

    /// 加法组合
    pub fn combine_add(&self, x: f32, y: f32) -> f32 {
        let mut total = 0.0;
        for (noise, weight) in &self.noises {
            total += noise.noise2d(x, y) * weight;
        }
        total
    }

    /// 乘法组合
    pub fn combine_multiply(&self, x: f32, y: f32) -> f32 {
        let mut total = 1.0;
        for (noise, weight) in &self.noises {
            total *= noise.noise2d(x, y) * weight;
        }
        total
    }

    /// 最大值组合
    pub fn combine_max(&self, x: f32, y: f32) -> f32 {
        let mut max_val = f32::NEG_INFINITY;
        for (noise, weight) in &self.noises {
            max_val = max_val.max(noise.noise2d(x, y) * weight);
        }
        max_val
    }
}

impl Default for NoiseCombiner {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simplex_noise() {
        let noise = SimplexNoise::new(42);
        let value = noise.noise2d(1.5, 2.3);
        assert!((-1.0..=1.0).contains(&value));
    }

    #[test]
    fn test_worley_noise() {
        let noise = WorleyNoise::new(42);
        let (d1, d2) = noise.noise2d(1.5, 2.3);
        assert!(d1 >= 0.0);
        assert!(d2 >= d1);
    }

    #[test]
    fn test_domain_warp() {
        let warp = DomainWarp::new(42);
        let value = warp.warp2d(1.5, 2.3, 0.5);
        assert!((-1.0..=1.0).contains(&value));
    }

    #[test]
    fn test_noise_combiner() {
        let mut combiner = NoiseCombiner::new();
        combiner.add_layer(42, 1.0);
        combiner.add_layer(43, 0.5);

        let value = combiner.combine_add(1.5, 2.3);
        assert!(value.is_finite());
    }
}
