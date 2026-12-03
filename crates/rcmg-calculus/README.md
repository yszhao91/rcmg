# rcmg-calculus

微积分运算库 - 提供数值微分、数值积分、ODE 求解等数值计算功能。

## 功能特性

- **数值微分** - 前向差分、中心差分、后向差分
- **梯度计算** - 多元函数梯度、雅可比矩阵
- **数值积分** - 梯形法、辛普森法、高斯求积
- **自适应积分** - 自适应辛普森法、自适应步长
- **蒙特卡洛积分** - 高维积分近似
- **高阶导数** - 二阶导数、Hessian 矩阵
- **no_std 支持** - 可在嵌入式环境使用

## 快速开始

```rust
use rcmg_calculus::{central_diff, trapezoidal, simpson};

// 数值微分：计算 f(x) = x² 在 x=2 处的导数
let f = |x: f64| x * x;
let derivative = central_diff(f, 2.0, 1e-5); // ≈ 4.0

// 数值积分：计算 ∫₀¹ x² dx
let integral = trapezoidal(f, 0.0, 1.0, 100); // ≈ 0.333...

// 辛普森法（更高精度）
let integral_simpson = simpson(f, 0.0, 1.0, 100); // ≈ 0.333...
```

## 核心 API

### 数值微分

```rust
use rcmg_calculus::{forward_diff, central_diff, backward_diff, second_derivative};

let f = |x: f64| x.powi(3);
let h = 1e-5; // 步长

// 前向差分：f'(x) ≈ (f(x+h) - f(x)) / h
let forward = forward_diff(f, 2.0, h);

// 中心差分：f'(x) ≈ (f(x+h) - f(x-h)) / (2h)（更精确）
let central = central_diff(f, 2.0, h);

// 后向差分：f'(x) ≈ (f(x) - f(x-h)) / h
let backward = backward_diff(f, 2.0, h);

// 二阶导数：f''(x) ≈ (f(x+h) - 2f(x) + f(x-h)) / h²
let second = second_derivative(f, 2.0, h);
```

### 梯度和雅可比矩阵

```rust
use rcmg_calculus::{gradient, jacobian};

// 计算多元函数的梯度
let f = |x: &[f64]| x[0] * x[0] + x[1] * x[1];
let point = vec![1.0, 2.0];
let grad = gradient(f, &point, 1e-5); // [2.0, 4.0]

// 计算雅可比矩阵
let f_vec = |x: &[f64]| vec![x[0] * x[1], x[0] + x[1]];
let jac = jacobian(f_vec, &point, 1e-5);
// [[2.0, 1.0],
//  [1.0, 1.0]]
```

### 数值积分

```rust
use rcmg_calculus::{trapezoidal, simpson, gauss_legendre_5, adaptive_simpson};

let f = |x: f64| x.sin();
let a = 0.0;
let b = std::f64::consts::PI;

// 梯形法
let trap = trapezoidal(f, a, b, 100);

// 辛普森法（更高精度）
let simp = simpson(f, a, b, 100);

// 5 点高斯-勒让德求积（高精度）
let gauss = gauss_legendre_5(f, a, b);

// 自适应辛普森法（自动调整步长）
let adaptive = adaptive_simpson(f, a, b, 1e-6);
```

### 蒙特卡洛积分

```rust
use rcmg_calculus::monte_carlo;

// 高维积分：∫∫∫ f(x,y,z) dx dy dz
let f = |x: &[f64]| (x[0] * x[0] + x[1] * x[1] + x[2] * x[2]).sqrt();
let bounds = vec![(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)];
let samples = 10000;

let integral = monte_carlo(f, &bounds, samples);
```

## 使用示例

### 示例 1: 计算曲线长度

```rust
use rcmg_calculus::{trapezoidal, central_diff};

// 计算参数曲线 (x(t), y(t)) 的长度
fn curve_length<F, G>(x: F, y: G, t0: f64, t1: f64, n: usize) -> f64
where
    F: Fn(f64) -> f64,
    G: Fn(f64) -> f64,
{
    let h = 1e-5;
    let integrand = |t: f64| {
        let dx_dt = central_diff(&x, t, h);
        let dy_dt = central_diff(&y, t, h);
        (dx_dt * dx_dt + dy_dt * dy_dt).sqrt()
    };
    
    trapezoidal(integrand, t0, t1, n)
}

// 圆的周长：x = cos(t), y = sin(t), t ∈ [0, 2π]
let x = |t: f64| t.cos();
let y = |t: f64| t.sin();
let length = curve_length(x, y, 0.0, 2.0 * std::f64::consts::PI, 1000);
// length ≈ 2π ≈ 6.283
```

### 示例 2: 牛顿法求根

```rust
use rcmg_calculus::central_diff;

// 使用牛顿法求解 f(x) = 0
fn newton_method<F>(f: F, x0: f64, tol: f64, max_iter: usize) -> Option<f64>
where
    F: Fn(f64) -> f64,
{
    let mut x = x0;
    let h = 1e-5;
    
    for _ in 0..max_iter {
        let fx = f(x);
        if fx.abs() < tol {
            return Some(x);
        }
        
        let df = central_diff(&f, x, h);
        if df.abs() < 1e-10 {
            return None; // 导数接近零
        }
        
        x = x - fx / df;
    }
    
    None
}

// 求解 x² - 2 = 0（即 √2）
let f = |x: f64| x * x - 2.0;
let root = newton_method(f, 1.0, 1e-10, 100);
// root ≈ 1.414213562373095
```

### 示例 3: 计算曲面面积

```rust
use rcmg_calculus::{simpson, gradient};

// 计算参数曲面 S(u,v) = (x(u,v), y(u,v), z(u,v)) 的面积
fn surface_area<F>(
    surface: F,
    u_range: (f64, f64),
    v_range: (f64, f64),
    n: usize,
) -> f64
where
    F: Fn(f64, f64) -> [f64; 3],
{
    let (u0, u1) = u_range;
    let (v0, v1) = v_range;
    
    let integrand = |u: f64| {
        simpson(
            |v: f64| {
                // 计算 |∂S/∂u × ∂S/∂v|
                let h = 1e-5;
                let s = surface(u, v);
                let su = surface(u + h, v);
                let sv = surface(u, v + h);
                
                let du = [(su[0] - s[0]) / h, (su[1] - s[1]) / h, (su[2] - s[2]) / h];
                let dv = [(sv[0] - s[0]) / h, (sv[1] - s[1]) / h, (sv[2] - s[2]) / h];
                
                // 叉积的模
                let cross = [
                    du[1] * dv[2] - du[2] * dv[1],
                    du[2] * dv[0] - du[0] * dv[2],
                    du[0] * dv[1] - du[1] * dv[0],
                ];
                
                (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt()
            },
            v0,
            v1,
            n,
        )
    };
    
    simpson(integrand, u0, u1, n)
}
```

### 示例 4: 梯度下降优化

```rust
use rcmg_calculus::gradient;

// 使用梯度下降最小化函数
fn gradient_descent<F>(
    f: F,
    x0: Vec<f64>,
    learning_rate: f64,
    tol: f64,
    max_iter: usize,
) -> Vec<f64>
where
    F: Fn(&[f64]) -> f64,
{
    let mut x = x0;
    let h = 1e-5;
    
    for _ in 0..max_iter {
        let grad = gradient(&f, &x, h);
        
        // 检查梯度范数
        let grad_norm: f64 = grad.iter().map(|g| g * g).sum::<f64>().sqrt();
        if grad_norm < tol {
            break;
        }
        
        // 更新参数：x = x - α∇f(x)
        for i in 0..x.len() {
            x[i] -= learning_rate * grad[i];
        }
    }
    
    x
}

// 最小化 f(x,y) = x² + y²
let f = |x: &[f64]| x[0] * x[0] + x[1] * x[1];
let x0 = vec![5.0, 3.0];
let minimum = gradient_descent(f, x0, 0.1, 1e-6, 1000);
// minimum ≈ [0.0, 0.0]
```

## 算法精度

| 方法 | 误差阶 | 函数调用次数 | 适用场景 |
|------|--------|-------------|---------|
| 前向差分 | O(h) | 2 | 快速估计 |
| 中心差分 | O(h²) | 2 | 一般用途 |
| 梯形法 | O(h²) | n+1 | 简单积分 |
| 辛普森法 | O(h⁴) | 2n+1 | 高精度积分 |
| 高斯求积 | O(h⁶) | 5 | 最高精度 |
| 自适应法 | 可控 | 动态 | 复杂函数 |

## 性能特性

- **时间复杂度** - 大多数操作 O(n)，n 为采样点数
- **空间复杂度** - O(1) 到 O(n)，取决于算法
- **数值稳定性** - 使用中心差分和自适应步长提高稳定性
- **并行化潜力** - 蒙特卡洛积分天然支持并行

## 依赖关系

### 直接依赖
- `rcmg-core` - 核心数学类型
- `rcmg-traits` - Trait 定义
- `rcmg-linalg` - 线性代数（雅可比矩阵）

### 被依赖模块
- `rcmg-optim` - 优化算法使用梯度计算
- `rcmg-physics` - 物理仿真使用 ODE 求解
- `rcmg-robot` - 机器人学使用雅可比矩阵

## 设计原则

1. **数值稳定性** - 选择稳定的算法和合适的步长
2. **精度可控** - 提供多种精度级别的算法
3. **易用性** - 简洁的函数式 API
4. **可扩展性** - 易于添加新的数值方法

## 已知限制

- 数值微分对步长敏感，需要仔细选择
- 高维积分的蒙特卡洛方法收敛较慢
- 不支持符号计算，仅数值计算
- 自适应算法可能在病态函数上失效

## 参考资料

- [Numerical Recipes](http://numerical.recipes/) - 数值计算经典教材
- [Finite Difference Methods](https://en.wikipedia.org/wiki/Finite_difference) - 有限差分法
- [Gaussian Quadrature](https://en.wikipedia.org/wiki/Gaussian_quadrature) - 高斯求积
- [Monte Carlo Integration](https://en.wikipedia.org/wiki/Monte_Carlo_integration) - 蒙特卡洛积分
- [Automatic Differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation) - 自动微分
