//! f32 概率分布与采样估计。
//!
//! [`Normal`]、[`Uniform`]、[`Poisson`] 提供分布计算和外部样本转换；
//! [`MonteCarlo`]、[`ImportanceSampling`] 消费调用方提供的样本/权重。
//! 本库没有随机数发生器、t/卡方检验或通用协方差接口。
//! 现有便捷入口未统一校验全部有限性、空样本与权重长度，
//! 调用方须遵守具体方法的输入和数值范围合同。

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

/// 正态分布（高斯分布）
#[derive(Debug, Clone, Copy)]
pub struct Normal {
    /// 均值
    pub mean: f32,
    /// 标准差
    pub std_dev: f32,
}

impl Normal {
    /// 创建正态分布
    pub fn new(mean: f32, std_dev: f32) -> Option<Self> {
        if std_dev <= 0.0 {
            return None;
        }
        Some(Self { mean, std_dev })
    }

    /// 标准正态分布（均值 0，标准差 1）
    pub fn standard() -> Self {
        Self {
            mean: 0.0,
            std_dev: 1.0,
        }
    }

    /// 概率密度函数（PDF）
    pub fn pdf(&self, x: f32) -> f32 {
        let z = (x - self.mean) / self.std_dev;
        let exp_term = (-0.5 * z * z).exp();
        exp_term / (self.std_dev * (2.0 * core::f32::consts::PI).sqrt())
    }

    /// Box-Muller 变换生成正态分布随机数
    pub fn sample(&self, u1: f32, u2: f32) -> f32 {
        let z = (-2.0 * u1.ln()).sqrt() * (2.0 * core::f32::consts::PI * u2).cos();
        self.mean + self.std_dev * z
    }
}

/// 均匀分布
#[derive(Debug, Clone, Copy)]
pub struct Uniform {
    /// 下界
    pub min: f32,
    /// 上界
    pub max: f32,
}

impl Uniform {
    /// 创建均匀分布
    pub fn new(min: f32, max: f32) -> Option<Self> {
        if min >= max {
            return None;
        }
        Some(Self { min, max })
    }

    /// 标准均匀分布 [0, 1)
    pub fn standard() -> Self {
        Self { min: 0.0, max: 1.0 }
    }

    /// 概率密度函数（PDF）
    pub fn pdf(&self, x: f32) -> f32 {
        if x >= self.min && x < self.max {
            1.0 / (self.max - self.min)
        } else {
            0.0
        }
    }

    /// 从标准均匀分布采样
    pub fn sample(&self, u: f32) -> f32 {
        self.min + u * (self.max - self.min)
    }
}

/// 泊松分布
#[derive(Debug, Clone, Copy)]
pub struct Poisson {
    /// 期望值（λ）
    pub lambda: f32,
}

impl Poisson {
    /// 创建泊松分布
    pub fn new(lambda: f32) -> Option<Self> {
        if lambda <= 0.0 {
            return None;
        }
        Some(Self { lambda })
    }

    /// 概率质量函数（PMF）
    pub fn pmf(&self, k: u32) -> f32 {
        let k_f = k as f32;
        let exp_term = (-self.lambda).exp();
        let lambda_k = self.lambda.powf(k_f);
        let k_factorial = Self::factorial(k);
        exp_term * lambda_k / k_factorial
    }

    /// 使用 Knuth 算法采样
    pub fn sample(&self, uniform_samples: &[f32]) -> u32 {
        let l = (-self.lambda).exp();
        let mut k = 0;
        let mut p = 1.0;

        for &u in uniform_samples {
            p *= u;
            if p <= l {
                break;
            }
            k += 1;
        }
        k
    }

    fn factorial(n: u32) -> f32 {
        (1..=n).map(|x| x as f32).product()
    }
}

/// 蒙特卡洛采样
pub struct MonteCarlo;

impl MonteCarlo {
    /// 估计积分 ∫f(x)dx over [a, b]
    pub fn integrate<F>(f: F, a: f32, b: f32, samples: &[f32]) -> f32
    where
        F: Fn(f32) -> f32,
    {
        let n = samples.len() as f32;
        let sum: f32 = samples.iter().map(|&u| f(a + u * (b - a))).sum();
        (b - a) * sum / n
    }

    /// 估计圆周率（通过单位圆采样）
    pub fn estimate_pi(samples: &[(f32, f32)]) -> f32 {
        let inside = samples
            .iter()
            .filter(|&&(x, y)| x * x + y * y <= 1.0)
            .count();
        4.0 * inside as f32 / samples.len() as f32
    }
}

/// 重要性采样
pub struct ImportanceSampling;

impl ImportanceSampling {
    /// 使用重要性采样估计期望 E[f(x)]
    pub fn estimate<F, G>(f: F, pdf: G, samples: &[f32], weights: &[f32]) -> f32
    where
        F: Fn(f32) -> f32,
        G: Fn(f32) -> f32,
    {
        let mut sum = 0.0;
        let mut weight_sum = 0.0;

        for (&x, &w) in samples.iter().zip(weights.iter()) {
            let p = pdf(x);
            if p > 0.0 {
                let weight = w / p;
                sum += f(x) * weight;
                weight_sum += weight;
            }
        }

        if weight_sum > 0.0 {
            sum / weight_sum
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normal_new() {
        let normal = Normal::new(0.0, 1.0);
        assert!(normal.is_some());
        let normal = normal.unwrap();
        assert_eq!(normal.mean, 0.0);
        assert_eq!(normal.std_dev, 1.0);
    }

    #[test]
    fn test_normal_invalid() {
        let normal = Normal::new(0.0, -1.0);
        assert!(normal.is_none());
    }

    #[test]
    fn test_normal_standard() {
        let normal = Normal::standard();
        assert_eq!(normal.mean, 0.0);
        assert_eq!(normal.std_dev, 1.0);
    }

    #[test]
    fn test_normal_pdf() {
        let normal = Normal::standard();
        let pdf_at_mean = normal.pdf(0.0);
        assert!((pdf_at_mean - 0.3989).abs() < 0.001);
    }

    #[test]
    fn test_normal_sample() {
        let normal = Normal::new(5.0, 2.0).unwrap();
        let sample = normal.sample(0.5, 0.5);
        assert!(sample.is_finite());
    }

    #[test]
    fn test_uniform_new() {
        let uniform = Uniform::new(0.0, 1.0);
        assert!(uniform.is_some());
    }

    #[test]
    fn test_uniform_invalid() {
        let uniform = Uniform::new(1.0, 0.0);
        assert!(uniform.is_none());
    }

    #[test]
    fn test_uniform_pdf() {
        let uniform = Uniform::new(0.0, 2.0).unwrap();
        assert_eq!(uniform.pdf(1.0), 0.5);
        assert_eq!(uniform.pdf(3.0), 0.0);
    }

    #[test]
    fn test_uniform_sample() {
        let uniform = Uniform::new(0.0, 10.0).unwrap();
        let sample = uniform.sample(0.5);
        assert_eq!(sample, 5.0);
    }

    #[test]
    fn test_poisson_new() {
        let poisson = Poisson::new(3.0);
        assert!(poisson.is_some());
    }

    #[test]
    fn test_poisson_invalid() {
        let poisson = Poisson::new(-1.0);
        assert!(poisson.is_none());
    }

    #[test]
    fn test_poisson_pmf() {
        let poisson = Poisson::new(2.0).unwrap();
        let pmf = poisson.pmf(2);
        assert!((pmf - 0.2707).abs() < 0.001);
    }

    #[test]
    fn test_poisson_sample() {
        let poisson = Poisson::new(3.0).unwrap();
        let samples = alloc::vec![0.9, 0.8, 0.7, 0.6, 0.5];
        let k = poisson.sample(&samples);
        assert!(k < 10);
    }

    #[test]
    fn test_monte_carlo_integrate() {
        let samples = alloc::vec![0.1, 0.3, 0.5, 0.7, 0.9];
        let result = MonteCarlo::integrate(|x| x * x, 0.0, 1.0, &samples);
        assert!((result - 0.333).abs() < 0.1);
    }

    #[test]
    fn test_monte_carlo_pi() {
        let samples = alloc::vec![(0.5, 0.5), (0.1, 0.1), (0.9, 0.9), (0.2, 0.8),];
        let pi = MonteCarlo::estimate_pi(&samples);
        assert!(pi > 0.0 && pi < 5.0);
    }

    #[test]
    fn test_importance_sampling() {
        let samples = alloc::vec![0.1, 0.5, 0.9];
        let weights = alloc::vec![1.0, 1.0, 1.0];
        let result = ImportanceSampling::estimate(|x| x * x, |_| 1.0, &samples, &weights);
        assert!(result > 0.0);
    }
}
