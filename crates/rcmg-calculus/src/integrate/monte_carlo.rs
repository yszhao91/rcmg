//! 既有采样入口，Owner/随机源归集仍待收口，不冒充本次固定规则已验。
/// 蒙特卡洛积分
///
/// 使用随机采样估计积分值
pub fn monte_carlo<F>(f: F, a: f64, b: f64, n: usize) -> f64
where
    F: Fn(f64) -> f64,
{
    let mut sum = 0.0;
    let range = b - a;

    // 简单的伪随机数生成器（LCG）
    let mut seed = 12345u64;
    for _ in 0..n {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        let rand = seed as f64 / u64::MAX as f64;
        let x = a + range * rand;
        sum += f(x);
    }

    (sum / n as f64) * range
}
