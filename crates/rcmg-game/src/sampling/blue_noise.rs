//! 保留原Game采样合同；通用策略的进一步Owner/输入审查另列。
extern crate alloc;
use alloc::vec::Vec;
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
