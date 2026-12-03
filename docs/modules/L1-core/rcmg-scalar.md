# rcmg-scalar 模块规格

> 层级：L1 - 核心原语层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供标量数值类型的高精度运算、特殊函数、数值稳定性保证，是所有数学计算的基础。

### 要实现的功能

#### 标量类型
```rust
pub trait Scalar: Copy + Clone + PartialEq + PartialOrd {
    const ZERO: Self;
    const ONE: Self;
    const EPSILON: Self;
    
    fn abs(self) -> Self;
    fn sqrt(self) -> Self;
    fn powi(self, n: i32) -> Self;
    fn powf(self, n: Self) -> Self;
}

impl Scalar for f32 { /* ... */ }
impl Scalar for f64 { /* ... */ }
```

#### 特殊函数
```rust
pub fn sin(x: f64) -> f64;
pub fn cos(x: f64) -> f64;
pub fn tan(x: f64) -> f64;
pub fn asin(x: f64) -> f64;
pub fn acos(x: f64) -> f64;
pub fn atan(x: f64) -> f64;
pub fn atan2(y: f64, x: f64) -> f64;

pub fn sinh(x: f64) -> f64;
pub fn cosh(x: f64) -> f64;
pub fn tanh(x: f64) -> f64;

pub fn exp(x: f64) -> f64;
pub fn ln(x: f64) -> f64;
pub fn log2(x: f64) -> f64;
pub fn log10(x: f64) -> f64;
```

#### 数值稳定性
```rust
pub fn approx_eq(a: f64, b: f64, epsilon: f64) -> bool;
pub fn approx_zero(x: f64, epsilon: f64) -> bool;

pub fn safe_div(a: f64, b: f64) -> Option<f64>;
pub fn safe_sqrt(x: f64) -> Option<f64>;
pub fn safe_asin(x: f64) -> Option<f64>;

pub fn clamp(x: f64, min: f64, max: f64) -> f64;
pub fn lerp(a: f64, b: f64, t: f64) -> f64;
pub fn smoothstep(edge0: f64, edge1: f64, x: f64) -> f64;
```

#### 高精度运算
```rust
pub struct Quad {
    hi: f64,
    lo: f64,
}

impl Quad {
    pub fn new(hi: f64, lo: f64) -> Self;
    pub fn from_f64(x: f64) -> Self;
    pub fn to_f64(&self) -> f64;
    
    pub fn add(&self, other: &Quad) -> Quad;
    pub fn sub(&self, other: &Quad) -> Quad;
    pub fn mul(&self, other: &Quad) -> Quad;
    pub fn div(&self, other: &Quad) -> Quad;
}
```

#### 常数
```rust
pub mod consts {
    pub const PI: f64 = 3.14159265358979323846;
    pub const TAU: f64 = 6.28318530717958647692;
    pub const E: f64 = 2.71828182845904523536;
    pub const SQRT_2: f64 = 1.41421356237309504880;
    pub const SQRT_3: f64 = 1.73205080756887729352;
    pub const PHI: f64 = 1.61803398874989484820;
}
```

### 拥有的能力
- 标量运算：高精度、数值稳定的基础运算
- 特殊函数：三角函数、指数对数、双曲函数
- 数值比较：浮点数近似相等判断
- 安全运算：避免除零、开方负数等异常
- 高精度：Quad 双精度扩展

### 边界

**做什么**：
- 提供标量数值运算
- 保证数值稳定性
- 实现特殊数学函数

**不做什么**：
- 不处理向量、矩阵运算（由 rcmg-linalg 处理）
- 不实现任意精度运算（仅 f32/f64/Quad）
- 不处理复数运算（可能在未来扩展）

**依赖**：
- 无（零依赖）

**被依赖**：
- rcmg-core（向量、矩阵）
- rcmg-linalg（线性代数）
- rcmg-geometry（几何计算）
- 所有上层模块

### 文件结构

```
rcmg-scalar/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 模块入口
│   ├── scalar.rs           # 标量 trait
│   ├── special.rs          # 特殊函数
│   ├── stability.rs        # 数值稳定性
│   ├── quad.rs             # 高精度运算
│   ├── consts.rs           # 数学常数
│   └── approx.rs           # 近似比较
├── tests/
│   ├── scalar_test.rs
│   ├── special_test.rs
│   └── quad_test.rs
└── benches/
    └── scalar_bench.rs
```


