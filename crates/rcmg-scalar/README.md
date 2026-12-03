# rcmg-scalar

标量数学函数库 - 提供统一的标量类型接口和丰富的数学函数，支持 no_std 环境。

## 功能特性

- **统一标量接口** - `Scalar` trait 组合所有数学函数
- **三角函数** - sin, cos, tan, asin, acos, atan, atan2
- **指数对数** - exp, ln, log2, log10, pow
- **根函数** - sqrt, cbrt
- **舍入函数** - floor, ceil, round, trunc
- **符号函数** - abs, signum, copysign
- **近似比较** - 基于容差的浮点数相等判断
- **工具函数** - clamp, lerp, remap 等
- **no_std 支持** - 使用 libm 提供数学函数

## 快速开始

```rust
use rcmg_scalar::{Scalar, ApproxEq};

// 使用统一的 Scalar trait 编写泛型函数
fn compute<T: Scalar>(x: T) -> T {
    x.sin() + x.sqrt()
}

let result = compute(2.0_f64);

// 使用近似相等比较避免浮点数精度问题
let a = 0.1 + 0.2;
let b = 0.3;
assert!(a.approx_eq(&b, 1e-10));
```

## 核心 API

### Scalar Trait

统一的标量接口，组合了所有数学函数：

```rust
use rcmg_scalar::Scalar;

fn quadratic_formula<T: Scalar>(a: T, b: T, c: T) -> (T, T) {
    let discriminant = b * b - T::from_f64(4.0) * a * c;
    let sqrt_d = discriminant.sqrt();
    let two_a = T::TWO * a;
    
    let x1 = (-b + sqrt_d) / two_a;
    let x2 = (-b - sqrt_d) / two_a;
    (x1, x2)
}
```

### 近似相等比较

```rust
use rcmg_scalar::ApproxEq;

let a = 0.1 + 0.2;
let b = 0.3;

// 绝对容差比较
assert!(a.approx_eq(&b, 1e-10));

// 相对容差比较
let x = 1000.0;
let y = 1000.1;
assert!(x.approx_eq_relative(&y, 1e-3));

// 使用默认容差（1e-10）
assert!(a.approx_eq_default(&b));
```

### 工具函数

```rust
use rcmg_scalar::{clamp, lerp, inverse_lerp, remap, is_zero};

// 限制值在范围内
let clamped = clamp(15.0, 0.0, 10.0); // 10.0

// 线性插值
let mid = lerp(0.0, 10.0, 0.5); // 5.0

// 反向插值
let t = inverse_lerp(0.0, 10.0, 5.0); // 0.5

// 范围映射
let mapped = remap(5.0, 0.0, 10.0, 0.0, 100.0); // 50.0

// 判断是否接近零
assert!(is_zero(1e-11, 1e-10));
```

## 使用示例

### 示例 1: 向量归一化

```rust
use rcmg_scalar::Scalar;

fn normalize<T: Scalar>(x: T, y: T, z: T) -> (T, T, T) {
    let length = (x * x + y * y + z * z).sqrt();
    
    if length > T::from_f64(1e-10) {
        (x / length, y / length, z / length)
    } else {
        (T::ZERO, T::ZERO, T::ZERO)
    }
}

let (nx, ny, nz) = normalize(3.0, 4.0, 0.0);
assert!((nx * nx + ny * ny + nz * nz - 1.0).abs() < 1e-10);
```

### 示例 2: 角度转换

```rust
use rcmg_scalar::Scalar;

fn degrees_to_radians<T: Scalar>(degrees: T) -> T {
    degrees * T::PI / T::from_f64(180.0)
}

fn radians_to_degrees<T: Scalar>(radians: T) -> T {
    radians * T::from_f64(180.0) / T::PI
}

let rad = degrees_to_radians(90.0_f64);
assert!((rad - std::f64::consts::FRAC_PI_2).abs() < 1e-10);
```

### 示例 3: 平滑插值

```rust
use rcmg_scalar::Scalar;

// Smoothstep 插值（三次 Hermite 插值）
fn smoothstep<T: Scalar>(edge0: T, edge1: T, x: T) -> T {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(T::ZERO, T::ONE);
    t * t * (T::from_f64(3.0) - T::TWO * t)
}

let smooth = smoothstep(0.0, 1.0, 0.5);
```

### 示例 4: 数值稳定的距离计算

```rust
use rcmg_scalar::{Scalar, ApproxEq};

fn safe_distance<T: Scalar>(x1: T, y1: T, x2: T, y2: T) -> T {
    let dx = x2 - x1;
    let dy = y2 - y1;
    let dist_sq = dx * dx + dy * dy;
    
    // 避免对接近零的值开方
    if dist_sq.to_f64().approx_eq(&0.0, 1e-10) {
        T::ZERO
    } else {
        dist_sq.sqrt()
    }
}
```

## 数学函数模块

### Trig - 三角函数

```rust
pub trait Trig {
    fn sin(self) -> Self;
    fn cos(self) -> Self;
    fn tan(self) -> Self;
    fn asin(self) -> Self;
    fn acos(self) -> Self;
    fn atan(self) -> Self;
    fn atan2(self, x: Self) -> Self;
    fn sinh(self) -> Self;
    fn cosh(self) -> Self;
    fn tanh(self) -> Self;
}
```

### ExpLog - 指数和对数

```rust
pub trait ExpLog {
    fn exp(self) -> Self;
    fn exp2(self) -> Self;
    fn ln(self) -> Self;
    fn log2(self) -> Self;
    fn log10(self) -> Self;
    fn pow(self, n: Self) -> Self;
}
```

### Root - 根函数

```rust
pub trait Root {
    fn sqrt(self) -> Self;
    fn cbrt(self) -> Self;
}
```

### Round - 舍入函数

```rust
pub trait Round {
    fn floor(self) -> Self;
    fn ceil(self) -> Self;
    fn round(self) -> Self;
    fn trunc(self) -> Self;
    fn fract(self) -> Self;
}
```

### Sign - 符号函数

```rust
pub trait Sign {
    fn abs(self) -> Self;
    fn signum(self) -> Self;
    fn copysign(self, sign: Self) -> Self;
}
```

## 性能特性

- **零成本抽象** - Trait 方法内联，无运行时开销
- **SIMD 友好** - 标量操作可向量化
- **no_std 兼容** - 使用 libm 提供数学函数
- **时间复杂度** - 所有操作 O(1)

## 依赖关系

### 直接依赖
- `libm` (0.2) - no_std 环境的数学函数实现

### 被依赖模块
- `rcmg-core` - 核心数学类型使用标量函数
- `rcmg-geometry` - 几何计算使用标量函数
- `rcmg-curve` - 曲线计算使用标量函数
- 几乎所有需要数学计算的模块

## 设计原则

1. **统一接口** - `Scalar` trait 提供一致的 API
2. **精度控制** - 提供容差比较避免浮点数陷阱
3. **类型安全** - 编译时类型检查
4. **可移植性** - no_std 支持嵌入式环境

## 参考资料

- [libm](https://docs.rs/libm/) - no_std 数学函数库
- [Comparing Floating Point Numbers](https://randomascii.wordpress.com/2012/02/25/comparing-floating-point-numbers-2012-edition/) - 浮点数比较最佳实践
- [Fast Inverse Square Root](https://en.wikipedia.org/wiki/Fast_inverse_square_root) - 快速平方根倒数算法
