//! 既有分布与采样估计正文，行为与公开路径保持。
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
