//! Scatter（散布系统）
//!
//! 用于在地形上分布物体（草、树、石头等）

use crate::Vec3;
extern crate alloc;
use alloc::vec::Vec;

/// 散布点
#[derive(Debug, Clone, Copy)]
pub struct ScatterPoint {
    pub position: Vec3,
    pub normal: Vec3,
    pub scale: f32,
    pub rotation: f32,
}

/// 密度场
pub struct DensityField {
    pub width: usize,
    pub height: usize,
    pub data: Vec<f32>,
}

impl DensityField {
    /// 创建新密度场
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            data: vec![1.0; width * height],
        }
    }

    /// 从纹理创建（灰度值作为密度）
    pub fn from_texture(texture: &[f32], width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            data: texture.to_vec(),
        }
    }

    /// 获取密度
    pub fn get(&self, x: usize, y: usize) -> f32 {
        if x >= self.width || y >= self.height {
            return 0.0;
        }
        self.data[y * self.width + x]
    }

    /// 应用坡度过滤
    ///
    /// # 参数
    ///
    /// - `slopes`: 坡度数组（0-1）
    /// - `min_slope`: 最小坡度
    /// - `max_slope`: 最大坡度
    pub fn apply_slope_filter(&mut self, slopes: &[f32], min_slope: f32, max_slope: f32) {
        for (i, value) in self.data.iter_mut().enumerate() {
            let slope = slopes[i];
            if slope < min_slope || slope > max_slope {
                *value = 0.0;
            }
        }
    }

    /// 应用高度过滤
    pub fn apply_height_filter(&mut self, heights: &[f32], min_height: f32, max_height: f32) {
        for (i, value) in self.data.iter_mut().enumerate() {
            let height = heights[i];
            if height < min_height || height > max_height {
                *value = 0.0;
            }
        }
    }

    /// 应用避让（避开特定区域）
    ///
    /// # 参数
    ///
    /// - `avoid_positions`: 需要避开的位置列表
    /// - `avoid_radius`: 避让半径
    pub fn apply_avoidance(&mut self, avoid_positions: &[(f32, f32)], avoid_radius: f32) {
        for y in 0..self.height {
            for x in 0..self.width {
                let px = x as f32;
                let py = y as f32;

                for &(ax, ay) in avoid_positions {
                    let dx = px - ax;
                    let dy = py - ay;
                    let dist = (dx * dx + dy * dy).sqrt();

                    if dist < avoid_radius {
                        let falloff = 1.0 - (dist / avoid_radius);
                        self.data[y * self.width + x] *= 1.0 - falloff;
                    }
                }
            }
        }
    }
}

/// 散布器
pub struct Scatterer {
    seed: u32,
}

impl Scatterer {
    pub fn new(seed: u32) -> Self {
        Self { seed }
    }

    /// 基于密度场散布点
    ///
    /// # 参数
    ///
    /// - `density_field`: 密度场
    /// - `density_multiplier`: 密度乘数（控制总数量）
    /// - `min_distance`: 最小距离（Poisson 采样）
    ///
    /// # 返回
    ///
    /// 散布点列表
    pub fn scatter_by_density(
        &self,
        density_field: &DensityField,
        density_multiplier: f32,
        min_distance: f32,
    ) -> Vec<(f32, f32)> {
        let mut points = Vec::new();
        let mut rng = self.seed;
        let mut rand = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng as f32) / (u32::MAX as f32)
        };

        // 简化版：基于密度随机采样
        for y in 0..density_field.height {
            for x in 0..density_field.width {
                let density = density_field.get(x, y);
                let probability = density * density_multiplier;

                if rand() < probability {
                    let px = x as f32 + rand();
                    let py = y as f32 + rand();

                    // 检查最小距离
                    let mut valid = true;
                    for &(ox, oy) in &points {
                        let dx: f32 = px - ox;
                        let dy: f32 = py - oy;
                        if (dx * dx + dy * dy).sqrt() < min_distance {
                            valid = false;
                            break;
                        }
                    }

                    if valid {
                        points.push((px, py));
                    }
                }
            }
        }

        points
    }

    /// 聚类散布（自然聚集效果）
    ///
    /// # 参数
    ///
    /// - `num_clusters`: 聚类数量
    /// - `points_per_cluster`: 每个聚类的点数
    /// - `cluster_radius`: 聚类半径
    pub fn scatter_clustered(
        &self,
        width: f32,
        height: f32,
        num_clusters: usize,
        points_per_cluster: usize,
        cluster_radius: f32,
    ) -> Vec<(f32, f32)> {
        let mut points = Vec::new();
        let mut rng = self.seed;
        let mut rand = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng as f32) / (u32::MAX as f32)
        };

        for _ in 0..num_clusters {
            let center_x = rand() * width;
            let center_y = rand() * height;

            for _ in 0..points_per_cluster {
                let angle = rand() * 2.0 * core::f32::consts::PI;
                let radius = rand() * cluster_radius;

                let px = center_x + radius * angle.cos();
                let py = center_y + radius * angle.sin();

                if px >= 0.0 && px < width && py >= 0.0 && py < height {
                    points.push((px, py));
                }
            }
        }

        points
    }

    /// 分层散布（不同密度的多层）
    ///
    /// 例如：草地（高密度）、灌木（中密度）、树木（低密度）
    pub fn scatter_layered(
        &self,
        density_field: &DensityField,
        layers: &[(f32, f32)], // (密度乘数, 最小距离)
    ) -> Vec<Vec<(f32, f32)>> {
        let mut result = Vec::new();

        for (i, &(density_mult, min_dist)) in layers.iter().enumerate() {
            let scatterer = Scatterer::new(self.seed.wrapping_add(i as u32));
            let points = scatterer.scatter_by_density(density_field, density_mult, min_dist);
            result.push(points);
        }

        result
    }
}

/// 实例化数据生成器
///
/// 为 GPU 实例化渲染准备数据
pub struct InstanceDataGenerator {
    seed: u32,
}

impl InstanceDataGenerator {
    pub fn new(seed: u32) -> Self {
        Self { seed }
    }

    /// 生成实例化数据
    ///
    /// # 参数
    ///
    /// - `points`: 散布点位置
    /// - `scale_range`: 缩放范围 (min, max)
    /// - `rotation_random`: 是否随机旋转
    ///
    /// # 返回
    ///
    /// (位置, 缩放, 旋转) 列表
    pub fn generate_instances(
        &self,
        points: &[(f32, f32)],
        scale_range: (f32, f32),
        rotation_random: bool,
    ) -> Vec<(Vec3, f32, f32)> {
        let mut instances = Vec::new();
        let mut rng = self.seed;
        let mut rand = || {
            rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
            (rng as f32) / (u32::MAX as f32)
        };

        for &(x, y) in points {
            let scale = scale_range.0 + rand() * (scale_range.1 - scale_range.0);
            let rotation = if rotation_random {
                rand() * 2.0 * core::f32::consts::PI
            } else {
                0.0
            };

            instances.push((Vec3::new(x, 0.0, y), scale, rotation));
        }

        instances
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_density_field() {
        let mut field = DensityField::new(10, 10);
        assert_eq!(field.get(5, 5), 1.0);

        let slopes = vec![0.5; 100];
        field.apply_slope_filter(&slopes, 0.0, 0.3);
        assert_eq!(field.get(5, 5), 0.0);
    }

    #[test]
    fn test_scatter_by_density() {
        let field = DensityField::new(50, 50);
        let scatterer = Scatterer::new(42);
        let points = scatterer.scatter_by_density(&field, 0.01, 2.0);
        assert!(!points.is_empty());
    }

    #[test]
    fn test_scatter_clustered() {
        let scatterer = Scatterer::new(42);
        let points = scatterer.scatter_clustered(100.0, 100.0, 5, 10, 5.0);
        assert!(!points.is_empty());
    }

    #[test]
    fn test_instance_data() {
        let points = vec![(10.0, 20.0), (30.0, 40.0)];
        let generator = InstanceDataGenerator::new(42);
        let instances = generator.generate_instances(&points, (0.8, 1.2), true);
        assert_eq!(instances.len(), 2);
    }
}
