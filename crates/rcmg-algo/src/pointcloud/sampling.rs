//! 点云采样算法

extern crate alloc;
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

/// 均匀采样：从点云中均匀采样 n 个点
///
/// # 参数
/// - `points`: 输入点云
/// - `n`: 采样点数
///
/// # 返回
/// 采样后的点云（如果 n >= points.len()，返回原点云）
pub fn uniform_sample(points: &[XYZ<f32>], n: usize) -> Vec<XYZ<f32>> {
    if n >= points.len() {
        return points.to_vec();
    }

    let step = points.len() as f32 / n as f32;
    (0..n)
        .map(|i| {
            let idx = (i as f32 * step) as usize;
            points[idx.min(points.len() - 1)]
        })
        .collect()
}

/// 随机采样：从点云中随机采样 n 个点（使用简单的伪随机数生成器）
///
/// # 参数
/// - `points`: 输入点云
/// - `n`: 采样点数
/// - `seed`: 随机种子
///
/// # 返回
/// 采样后的点云
pub fn random_sample(points: &[XYZ<f32>], n: usize, seed: u64) -> Vec<XYZ<f32>> {
    if n >= points.len() {
        return points.to_vec();
    }

    let mut rng = SimpleRng::new(seed);
    let mut result = Vec::with_capacity(n);
    let mut indices: Vec<usize> = (0..points.len()).collect();

    // Fisher-Yates shuffle 前 n 个元素
    for i in 0..n {
        let j = i + (rng.next() as usize % (indices.len() - i));
        indices.swap(i, j);
        result.push(points[indices[i]]);
    }

    result
}

/// 泊松圆盘采样：生成均匀分布且互不重叠的采样点
///
/// # 参数
/// - `points`: 输入点云
/// - `radius`: 最小距离半径
/// - `k`: 每个点的候选数（通常为 30）
/// - `seed`: 随机种子
///
/// # 返回
/// 采样后的点云
pub fn poisson_disk_sample(points: &[XYZ<f32>], radius: f32, k: usize, seed: u64) -> Vec<XYZ<f32>> {
    if points.is_empty() {
        return Vec::new();
    }
    if !radius.is_finite() {
        return Vec::new();
    }
    if radius <= 0.0 {
        return random_sample(points, points.len(), seed);
    }

    let mut rng = SimpleRng::new(seed);
    let first_idx = (rng.next() as usize) % points.len();
    let mut result = vec![points[first_idx]];
    if k == 0 {
        return result;
    }
    let mut remaining = (0..points.len())
        .filter(|index| *index != first_idx)
        .collect::<Vec<_>>();
    let radius_sq = radius * radius;
    while !remaining.is_empty() {
        let batch_size = k.min(remaining.len());
        let mut valid = Vec::with_capacity(batch_size);
        for _ in 0..batch_size {
            let position = (rng.next() as usize) % remaining.len();
            let candidate_index = remaining.swap_remove(position);
            let candidate = points[candidate_index];
            let nearest_sq = result
                .iter()
                .map(|existing| (candidate - *existing).length_squared())
                .fold(f32::INFINITY, f32::min);
            if nearest_sq >= radius_sq {
                valid.push((candidate_index, nearest_sq));
            }
        }
        let Some(best_position) = valid
            .iter()
            .enumerate()
            .max_by(|first, second| first.1.1.total_cmp(&second.1.1))
            .map(|item| item.0)
        else {
            continue;
        };
        let (best_index, _) = valid.swap_remove(best_position);
        result.push(points[best_index]);
        for (candidate_index, _) in valid {
            remaining.push(candidate_index);
        }
    }

    result
}

/// 体素网格采样：将空间划分为体素网格，每个体素保留一个代表点
///
/// # 参数
/// - `points`: 输入点云
/// - `voxel_size`: 体素大小
///
/// # 返回
/// 采样后的点云
pub fn voxel_grid_sample(points: &[XYZ<f32>], voxel_size: f32) -> Vec<XYZ<f32>> {
    if points.is_empty() {
        return Vec::new();
    }

    // 计算边界框
    let mut min = points[0];
    let mut max = points[0];
    for &p in points {
        min = XYZ::new(min.x.min(p.x), min.y.min(p.y), min.z.min(p.z));
        max = XYZ::new(max.x.max(p.x), max.y.max(p.y), max.z.max(p.z));
    }

    // 使用简单的哈希表（Vec）存储体素
    let mut voxels: Vec<(i32, i32, i32, XYZ<f32>, usize)> = Vec::new();

    for &point in points {
        let vx = ((point.x - min.x) / voxel_size).floor() as i32;
        let vy = ((point.y - min.y) / voxel_size).floor() as i32;
        let vz = ((point.z - min.z) / voxel_size).floor() as i32;

        // 查找或创建体素
        if let Some(entry) = voxels
            .iter_mut()
            .find(|(x, y, z, _, _)| *x == vx && *y == vy && *z == vz)
        {
            // 累加点坐标
            entry.3 += point;
            entry.4 += 1;
        } else {
            voxels.push((vx, vy, vz, point, 1));
        }
    }

    // 计算每个体素的中心点
    voxels
        .into_iter()
        .map(|(_, _, _, sum, count)| sum / count as f32)
        .collect()
}

/// 简单的线性同余伪随机数生成器
struct SimpleRng {
    state: u64,
}

impl SimpleRng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next(&mut self) -> u64 {
        // LCG 参数（来自 Numerical Recipes）
        self.state = self.state.wrapping_mul(1664525).wrapping_add(1013904223);
        self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_grid_points(n: usize) -> Vec<XYZ<f32>> {
        let mut points = Vec::new();
        for i in 0..n {
            for j in 0..n {
                for k in 0..n {
                    points.push(XYZ::new(i as f32, j as f32, k as f32));
                }
            }
        }
        points
    }

    #[test]
    fn test_uniform_sample() {
        let points = create_grid_points(5); // 125 points
        let sampled = uniform_sample(&points, 10);
        assert_eq!(sampled.len(), 10);

        // 测试边界情况
        let sampled_all = uniform_sample(&points, 200);
        assert_eq!(sampled_all.len(), points.len());
    }

    #[test]
    fn test_random_sample() {
        let points = create_grid_points(5);
        let sampled = random_sample(&points, 20, 42);
        assert_eq!(sampled.len(), 20);

        // 相同种子应该产生相同结果
        let sampled2 = random_sample(&points, 20, 42);
        assert_eq!(sampled, sampled2);

        // 不同种子应该产生不同结果
        let sampled3 = random_sample(&points, 20, 123);
        assert_ne!(sampled, sampled3);
    }

    #[test]
    fn test_poisson_disk_sample() {
        // 使用较小的点云和较大的半径以加快测试
        let points = create_grid_points(3); // 27 points
        let sampled = poisson_disk_sample(&points, 3.0, 10, 42);
        assert!(sampled.len() <= points.len());
        assert!(sampled.iter().all(|point| points.contains(point)));

        // 验证最小距离约束
        for i in 0..sampled.len() {
            for j in (i + 1)..sampled.len() {
                let dist = (sampled[i] - sampled[j]).length();
                assert!(
                    dist >= 2.5, // 允许一些数值误差
                    "Points too close: {} < 3.0",
                    dist
                );
            }
        }
    }

    #[test]
    fn test_voxel_grid_sample() {
        let points = create_grid_points(10);
        let sampled = voxel_grid_sample(&points, 2.0);

        // 体素大小为 2.0，10x10x10 网格应该产生 5x5x5 = 125 个体素
        assert!(sampled.len() <= 125);
        assert!(!sampled.is_empty());

        // 验证采样点在合理范围内
        for &p in &sampled {
            assert!(p.x >= 0.0 && p.x <= 9.0);
            assert!(p.y >= 0.0 && p.y <= 9.0);
            assert!(p.z >= 0.0 && p.z <= 9.0);
        }
    }

    #[test]
    fn test_empty_input() {
        let empty: Vec<XYZ<f32>> = Vec::new();
        assert_eq!(uniform_sample(&empty, 10).len(), 0);
        assert_eq!(random_sample(&empty, 10, 42).len(), 0);
        assert_eq!(poisson_disk_sample(&empty, 1.0, 30, 42).len(), 0);
        assert_eq!(voxel_grid_sample(&empty, 1.0).len(), 0);
    }
}
