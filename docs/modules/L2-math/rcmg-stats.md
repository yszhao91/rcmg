# rcmg-stats 模块规格

> 层级：L2 - 数学基础层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供统计学核心算法，包括描述统计、概率分布、假设检验、回归分析，支持数据分析和机器学习。

### 要实现的功能

#### 描述统计
```rust
pub fn mean(data: &[f64]) -> f64;
pub fn median(data: &[f64]) -> f64;
pub fn mode(data: &[f64]) -> Vec<f64>;
pub fn variance(data: &[f64]) -> f64;
pub fn std_dev(data: &[f64]) -> f64;
pub fn skewness(data: &[f64]) -> f64;
pub fn kurtosis(data: &[f64]) -> f64;

pub fn quantile(data: &[f64], q: f64) -> f64;
pub fn percentile(data: &[f64], p: f64) -> f64;
pub fn iqr(data: &[f64]) -> f64;

pub fn covariance(x: &[f64], y: &[f64]) -> f64;
pub fn correlation(x: &[f64], y: &[f64]) -> f64;
pub fn correlation_matrix(data: &[Vec<f64>]) -> Matrix;
```

#### 概率分布
```rust
pub trait Distribution {
    fn pdf(&self, x: f64) -> f64;
    fn cdf(&self, x: f64) -> f64;
    fn quantile(&self, p: f64) -> f64;
    fn mean(&self) -> f64;
    fn variance(&self) -> f64;
    fn sample(&self, rng: &mut impl Rng) -> f64;
}

pub struct Normal {
    pub mu: f64,
    pub sigma: f64,
}

impl Distribution for Normal {
    fn pdf(&self, x: f64) -> f64;
    fn cdf(&self, x: f64) -> f64;
    fn quantile(&self, p: f64) -> f64;
    fn mean(&self) -> f64;
    fn variance(&self) -> f64;
    fn sample(&self, rng: &mut impl Rng) -> f64;
}

pub struct Uniform {
    pub a: f64,
    pub b: f64,
}

pub struct Exponential {
    pub lambda: f64,
}

pub struct Gamma {
    pub alpha: f64,
    pub beta: f64,
}

pub struct Beta {
    pub alpha: f64,
    pub beta: f64,
}

pub struct ChiSquared {
    pub k: usize,
}

pub struct StudentT {
    pub df: usize,
}

pub struct Poisson {
    pub lambda: f64,
}

pub struct Binomial {
    pub n: usize,
    pub p: f64,
}
```

#### 假设检验
```rust
pub struct TTest {
    pub statistic: f64,
    pub p_value: f64,
    pub df: usize,
}

pub fn t_test_one_sample(data: &[f64], mu0: f64) -> TTest;
pub fn t_test_two_sample(x: &[f64], y: &[f64]) -> TTest;
pub fn t_test_paired(x: &[f64], y: &[f64]) -> TTest;

pub struct ChiSquaredTest {
    pub statistic: f64,
    pub p_value: f64,
    pub df: usize,
}

pub fn chi_squared_test(observed: &[f64], expected: &[f64]) -> ChiSquaredTest;

pub struct FTest {
    pub statistic: f64,
    pub p_value: f64,
    pub df1: usize,
    pub df2: usize,
}

pub fn f_test(x: &[f64], y: &[f64]) -> FTest;

pub struct KSTest {
    pub statistic: f64,
    pub p_value: f64,
}

pub fn ks_test(data: &[f64], dist: &dyn Distribution) -> KSTest;
```

#### 回归分析
```rust
pub struct LinearRegression {
    pub coefficients: Vec<f64>,
    pub intercept: f64,
    pub r_squared: f64,
    pub residuals: Vec<f64>,
}

impl LinearRegression {
    pub fn fit(x: &[Vec<f64>], y: &[f64]) -> Self;
    pub fn predict(&self, x: &[Vec<f64>]) -> Vec<f64>;
    pub fn score(&self, x: &[Vec<f64>], y: &[f64]) -> f64;
}

pub struct PolynomialRegression {
    pub coefficients: Vec<f64>,
    pub degree: usize,
    pub r_squared: f64,
}

impl PolynomialRegression {
    pub fn fit(x: &[f64], y: &[f64], degree: usize) -> Self;
    pub fn predict(&self, x: &[f64]) -> Vec<f64>;
}

pub struct LogisticRegression {
    pub coefficients: Vec<f64>,
    pub intercept: f64,
}

impl LogisticRegression {
    pub fn fit(x: &[Vec<f64>], y: &[bool]) -> Self;
    pub fn predict(&self, x: &[Vec<f64>]) -> Vec<f64>;
    pub fn predict_class(&self, x: &[Vec<f64>]) -> Vec<bool>;
}
```

#### 时间序列
```rust
pub struct TimeSeries {
    pub data: Vec<f64>,
    pub timestamps: Vec<f64>,
}

impl TimeSeries {
    pub fn new(data: Vec<f64>, timestamps: Vec<f64>) -> Self;
    
    pub fn moving_average(&self, window: usize) -> Vec<f64>;
    pub fn exponential_smoothing(&self, alpha: f64) -> Vec<f64>;
    pub fn autocorrelation(&self, lag: usize) -> f64;
    pub fn partial_autocorrelation(&self, lag: usize) -> f64;
    
    pub fn trend(&self) -> Vec<f64>;
    pub fn seasonal(&self, period: usize) -> Vec<f64>;
    pub fn residual(&self) -> Vec<f64>;
}
```

#### 采样
```rust
pub fn sample_uniform(n: usize, a: f64, b: f64, rng: &mut impl Rng) -> Vec<f64>;
pub fn sample_normal(n: usize, mu: f64, sigma: f64, rng: &mut impl Rng) -> Vec<f64>;
pub fn sample_bootstrap(data: &[f64], n: usize, rng: &mut impl Rng) -> Vec<Vec<f64>>;
pub fn sample_stratified(data: &[f64], strata: &[usize], n: usize, rng: &mut impl Rng) -> Vec<f64>;
```

### 拥有的能力
- 描述统计：均值、方差、相关性等
- 概率分布：正态、均匀、指数、Gamma、Beta 等
- 假设检验：t 检验、卡方检验、F 检验、KS 检验
- 回归分析：线性回归、多项式回归、逻辑回归
- 时间序列：移动平均、自相关、趋势分解
- 采样：均匀采样、正态采样、Bootstrap、分层采样

### 边界

**做什么**：
- 实现统计学核心算法
- 提供概率分布和假设检验
- 支持回归分析和时间序列

**不做什么**：
- 不实现机器学习算法（由 rcmg-ai 实现）
- 不支持大数据处理（单机内存）
- 不处理缺失值（需要预处理）

**依赖**：
- rcmg-core（向量、矩阵）
- rcmg-scalar（标量运算）
- rcmg-linalg（线性代数）

**被依赖**：
- rcmg-ai（机器学习）
- rcmg-optim（优化算法）
- 上层应用模块

### 文件结构

```
rcmg-stats/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 模块入口
│   ├── descriptive/
│   │   ├── mod.rs          # 描述统计
│   │   ├── central.rs      # 集中趋势
│   │   ├── dispersion.rs   # 离散程度
│   │   └── correlation.rs  # 相关性
│   ├── distribution/
│   │   ├── mod.rs          # 概率分布
│   │   ├── normal.rs       # 正态分布
│   │   ├── uniform.rs      # 均匀分布
│   │   ├── exponential.rs  # 指数分布
│   │   ├── gamma.rs        # Gamma 分布
│   │   ├── beta.rs         # Beta 分布
│   │   ├── chi_squared.rs  # 卡方分布
│   │   ├── student_t.rs    # t 分布
│   │   ├── poisson.rs      # Poisson 分布
│   │   └── binomial.rs     # 二项分布
│   ├── test/
│   │   ├── mod.rs          # 假设检验
│   │   ├── t_test.rs       # t 检验
│   │   ├── chi_squared.rs  # 卡方检验
│   │   ├── f_test.rs       # F 检验
│   │   └── ks_test.rs      # KS 检验
│   ├── regression/
│   │   ├── mod.rs          # 回归分析
│   │   ├── linear.rs       # 线性回归
│   │   ├── polynomial.rs   # 多项式回归
│   │   └── logistic.rs     # 逻辑回归
│   ├── timeseries/
│   │   ├── mod.rs          # 时间序列
│   │   ├── smoothing.rs    # 平滑
│   │   ├── autocorr.rs     # 自相关
│   │   └── decompose.rs    # 分解
│   └── sampling/
│       ├── mod.rs          # 采样
│       ├── uniform.rs      # 均匀采样
│       ├── normal.rs       # 正态采样
│       └── bootstrap.rs    # Bootstrap
├── tests/
│   ├── descriptive_test.rs
│   ├── distribution_test.rs
│   ├── test_test.rs
│   └── regression_test.rs
└── benches/
    └── stats_bench.rs
```


