# rcmg-stats

统计分析库 - 提供描述性统计、概率分布、假设检验等统计分析功能。

## 功能特性

- **描述性统计** - 均值、方差、标准差、偏度、峰度
- **概率分布** - 正态分布、均匀分布、指数分布、泊松分布
- **假设检验** - t 检验、卡方检验、F 检验
- **相关性分析** - 皮尔逊相关、斯皮尔曼相关
- **回归分析** - 线性回归、多项式回归
- **采样方法** - 随机采样、分层采样、蒙特卡洛
- **no_std 支持** - 可在嵌入式环境使用

## 快速开始

```rust
use rcmg_stats::{mean, variance, std_dev, correlation};

// 描述性统计
let data = vec![1.0, 2.0, 3.0, 4.0, 5.0];
let avg = mean(&data); // 3.0
let var = variance(&data); // 2.5
let std = std_dev(&data); // 1.58...

// 相关性分析
let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
let y = vec![2.0, 4.0, 6.0, 8.0, 10.0];
let corr = correlation(&x, &y); // 1.0（完全正相关）
```

## 核心 API

### 描述性统计

```rust
use rcmg_stats::{mean, median, mode, variance, std_dev, skewness, kurtosis};

let data = vec![1.0, 2.0, 2.0, 3.0, 4.0, 5.0];

// 集中趋势
let avg = mean(&data); // 均值
let med = median(&data); // 中位数
let mod = mode(&data); // 众数

// 离散程度
let var = variance(&data); // 方差
let std = std_dev(&data); // 标准差
let range = max(&data) - min(&data); // 极差

// 分布形状
let skew = skewness(&data); // 偏度
let kurt = kurtosis(&data); // 峰度
```

### 概率分布

```rust
use rcmg_stats::{Normal, Uniform, Exponential, Poisson};

// 正态分布 N(μ, σ²)
let normal = Normal::new(0.0, 1.0); // 标准正态分布
let pdf = normal.pdf(0.0); // 概率密度函数
let cdf = normal.cdf(1.96); // 累积分布函数 ≈ 0.975
let sample = normal.sample(); // 随机采样

// 均匀分布 U(a, b)
let uniform = Uniform::new(0.0, 1.0);
let value = uniform.sample();

// 指数分布 Exp(λ)
let exponential = Exponential::new(1.0);
let value = exponential.sample();

// 泊松分布 Poisson(λ)
let poisson = Poisson::new(3.0);
let pmf = poisson.pmf(2); // 概率质量函数
```

### 假设检验

```rust
use rcmg_stats::{t_test, chi_square_test, f_test};

// t 检验（检验均值是否显著不同）
let sample1 = vec![1.0, 2.0, 3.0, 4.0, 5.0];
let sample2 = vec![2.0, 3.0, 4.0, 5.0, 6.0];
let (t_statistic, p_value) = t_test(&sample1, &sample2);

// 卡方检验（检验分布是否符合预期）
let observed = vec![10, 20, 30, 40];
let expected = vec![15, 15, 30, 40];
let (chi_square, p_value) = chi_square_test(&observed, &expected);

// F 检验（检验方差是否相等）
let (f_statistic, p_value) = f_test(&sample1, &sample2);
```

### 相关性分析

```rust
use rcmg_stats::{pearson_correlation, spearman_correlation, covariance};

let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
let y = vec![2.0, 4.0, 5.0, 4.0, 5.0];

// 皮尔逊相关系数（线性相关）
let pearson = pearson_correlation(&x, &y); // [-1, 1]

// 斯皮尔曼相关系数（秩相关）
let spearman = spearman_correlation(&x, &y);

// 协方差
let cov = covariance(&x, &y);
```

### 回归分析

```rust
use rcmg_stats::{linear_regression, polynomial_regression};

let x = vec![1.0, 2.0, 3.0, 4.0, 5.0];
let y = vec![2.1, 3.9, 6.2, 7.8, 10.1];

// 线性回归：y = a + bx
let (a, b, r_squared) = linear_regression(&x, &y);
// a: 截距, b: 斜率, r_squared: 决定系数

// 多项式回归：y = a₀ + a₁x + a₂x² + ...
let degree = 2;
let coefficients = polynomial_regression(&x, &y, degree);
```

## 使用示例

### 示例 1: 数据质量分析

```rust
use rcmg_stats::{mean, std_dev, skewness, kurtosis, quartiles};

fn analyze_data_quality(data: &[f64]) {
    let avg = mean(data);
    let std = std_dev(data);
    let skew = skewness(data);
    let kurt = kurtosis(data);
    let (q1, q2, q3) = quartiles(data);
    
    println!("均值: {:.2}", avg);
    println!("标准差: {:.2}", std);
    println!("偏度: {:.2} ({})", skew, 
        if skew > 0.0 { "右偏" } else { "左偏" });
    println!("峰度: {:.2} ({})", kurt,
        if kurt > 3.0 { "尖峰" } else { "平峰" });
    println!("四分位数: Q1={:.2}, Q2={:.2}, Q3={:.2}", q1, q2, q3);
    
    // 检测异常值（IQR 方法）
    let iqr = q3 - q1;
    let lower_bound = q1 - 1.5 * iqr;
    let upper_bound = q3 + 1.5 * iqr;
    
    let outliers: Vec<f64> = data.iter()
        .filter(|&&x| x < lower_bound || x > upper_bound)
        .copied()
        .collect();
    
    println!("异常值数量: {}", outliers.len());
}
```

### 示例 2: A/B 测试

```rust
use rcmg_stats::{mean, t_test};

fn ab_test(control: &[f64], treatment: &[f64], alpha: f64) -> bool {
    let mean_control = mean(control);
    let mean_treatment = mean(treatment);
    
    let (t_stat, p_value) = t_test(control, treatment);
    
    println!("对照组均值: {:.2}", mean_control);
    println!("实验组均值: {:.2}", mean_treatment);
    println!("提升: {:.2}%", (mean_treatment / mean_control - 1.0) * 100.0);
    println!("t 统计量: {:.4}", t_stat);
    println!("p 值: {:.4}", p_value);
    
    // 判断是否显著
    if p_value < alpha {
        println!("结果显著（p < {}）", alpha);
        true
    } else {
        println!("结果不显著（p >= {}）", alpha);
        false
    }
}

// 使用示例
let control = vec![10.2, 11.5, 9.8, 10.7, 11.2];
let treatment = vec![12.1, 13.4, 11.9, 12.8, 13.2];
let is_significant = ab_test(&control, &treatment, 0.05);
```

### 示例 3: 蒙特卡洛模拟

```rust
use rcmg_stats::{Normal, mean, std_dev, percentile};

// 模拟股票价格（几何布朗运动）
fn monte_carlo_stock_price(
    s0: f64,        // 初始价格
    mu: f64,        // 预期收益率
    sigma: f64,     // 波动率
    t: f64,         // 时间（年）
    n_sims: usize,  // 模拟次数
) -> Vec<f64> {
    let normal = Normal::new(0.0, 1.0);
    let dt = t;
    
    (0..n_sims).map(|_| {
        let z = normal.sample();
        s0 * ((mu - 0.5 * sigma * sigma) * dt + sigma * dt.sqrt() * z).exp()
    }).collect()
}

// 分析模拟结果
fn analyze_simulation(prices: &[f64]) {
    let avg = mean(prices);
    let std = std_dev(prices);
    let p5 = percentile(prices, 0.05);
    let p50 = percentile(prices, 0.50);
    let p95 = percentile(prices, 0.95);
    
    println!("预期价格: {:.2}", avg);
    println!("标准差: {:.2}", std);
    println!("5% 分位数: {:.2}", p5);
    println!("中位数: {:.2}", p50);
    println!("95% 分位数: {:.2}", p95);
}

// 运行模拟
let prices = monte_carlo_stock_price(100.0, 0.1, 0.2, 1.0, 10000);
analyze_simulation(&prices);
```

### 示例 4: 时间序列分析

```rust
use rcmg_stats::{mean, moving_average, exponential_smoothing};

// 移动平均
fn simple_moving_average(data: &[f64], window: usize) -> Vec<f64> {
    data.windows(window)
        .map(|w| mean(w))
        .collect()
}

// 指数平滑
fn exponential_moving_average(data: &[f64], alpha: f64) -> Vec<f64> {
    let mut ema = Vec::with_capacity(data.len());
    ema.push(data[0]);
    
    for i in 1..data.len() {
        let value = alpha * data[i] + (1.0 - alpha) * ema[i - 1];
        ema.push(value);
    }
    
    ema
}

// 趋势检测
fn detect_trend(data: &[f64]) -> &'static str {
    let n = data.len();
    let x: Vec<f64> = (0..n).map(|i| i as f64).collect();
    
    let (_, slope, _) = linear_regression(&x, data);
    
    if slope > 0.01 {
        "上升趋势"
    } else if slope < -0.01 {
        "下降趋势"
    } else {
        "平稳"
    }
}
```

## 算法复杂度

| 操作 | 时间复杂度 | 空间复杂度 | 备注 |
|------|-----------|-----------|------|
| 均值/方差 | O(n) | O(1) | 单次遍历 |
| 中位数 | O(n log n) | O(n) | 需要排序 |
| 相关系数 | O(n) | O(1) | 单次遍历 |
| 线性回归 | O(n) | O(1) | 最小二乘法 |
| t 检验 | O(n) | O(1) | 基于均值和方差 |
| 蒙特卡洛 | O(n·m) | O(n) | n 次模拟，m 步 |

## 性能特性

- **数值稳定性** - 使用 Welford 算法计算方差
- **内存效率** - 流式计算，无需存储全部数据
- **并行化潜力** - 蒙特卡洛模拟天然支持并行
- **精度控制** - 提供高精度和快速两种模式

## 依赖关系

### 直接依赖
- `rcmg-core` - 核心数学类型
- `rcmg-traits` - Trait 定义
- `rcmg-linalg` - 线性代数（回归分析）

### 被依赖模块
- `rcmg-ai` - 机器学习使用统计分析
- `rcmg-game` - 游戏引擎使用随机分布

## 设计原则

1. **数值稳定性** - 使用稳定的算法避免精度损失
2. **易用性** - 简洁的函数式 API
3. **可扩展性** - 易于添加新的统计方法
4. **性能优化** - 流式计算减少内存占用

## 已知限制

- 不支持缺失值处理（需要预处理）
- 大样本假设检验可能需要渐近方法
- 多元统计分析功能有限
- 时间序列分析功能基础

## 参考资料

- [Statistics for Engineers](https://www.springer.com/gp/book/9780387402727) - 工程统计学
- [Numerical Recipes](http://numerical.recipes/) - 数值统计方法
- [Monte Carlo Methods](https://en.wikipedia.org/wiki/Monte_Carlo_method) - 蒙特卡洛方法
- [Hypothesis Testing](https://en.wikipedia.org/wiki/Statistical_hypothesis_testing) - 假设检验
- [scipy.stats](https://docs.scipy.org/doc/scipy/reference/stats.html) - SciPy 统计模块参考
