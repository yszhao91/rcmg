# rcmg-calculus 模块规格

> 层级：L2 - 数学基础层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供微积分核心算法，包括数值微分、数值积分、常微分方程求解，支持多元函数和向量场。

### 要实现的功能

#### 数值微分
```rust
pub fn derivative<F>(f: F, x: f64, h: f64) -> f64
where
    F: Fn(f64) -> f64;

pub fn derivative_forward<F>(f: F, x: f64, h: f64) -> f64
where
    F: Fn(f64) -> f64;

pub fn derivative_backward<F>(f: F, x: f64, h: f64) -> f64
where
    F: Fn(f64) -> f64;

pub fn derivative_central<F>(f: F, x: f64, h: f64) -> f64
where
    F: Fn(f64) -> f64;

pub fn derivative_second<F>(f: F, x: f64, h: f64) -> f64
where
    F: Fn(f64) -> f64;

pub fn gradient<F>(f: F, x: &[f64], h: f64) -> Vec<f64>
where
    F: Fn(&[f64]) -> f64;

pub fn jacobian<F>(f: F, x: &[f64], h: f64) -> Matrix
where
    F: Fn(&[f64]) -> Vec<f64>;

pub fn hessian<F>(f: F, x: &[f64], h: f64) -> Matrix
where
    F: Fn(&[f64]) -> f64;
```

#### 数值积分
```rust
pub fn integrate<F>(f: F, a: f64, b: f64, n: usize) -> f64
where
    F: Fn(f64) -> f64;

pub fn integrate_trapezoidal<F>(f: F, a: f64, b: f64, n: usize) -> f64
where
    F: Fn(f64) -> f64;

pub fn integrate_simpson<F>(f: F, a: f64, b: f64, n: usize) -> f64
where
    F: Fn(f64) -> f64;

pub fn integrate_romberg<F>(f: F, a: f64, b: f64, max_iter: usize, tol: f64) -> f64
where
    F: Fn(f64) -> f64;

pub fn integrate_adaptive<F>(f: F, a: f64, b: f64, tol: f64) -> f64
where
    F: Fn(f64) -> f64;

pub fn integrate_gauss_legendre<F>(f: F, a: f64, b: f64, n: usize) -> f64
where
    F: Fn(f64) -> f64;
```

#### 多重积分
```rust
pub fn integrate_2d<F>(f: F, x_range: (f64, f64), y_range: (f64, f64), nx: usize, ny: usize) -> f64
where
    F: Fn(f64, f64) -> f64;

pub fn integrate_3d<F>(
    f: F,
    x_range: (f64, f64),
    y_range: (f64, f64),
    z_range: (f64, f64),
    nx: usize,
    ny: usize,
    nz: usize,
) -> f64
where
    F: Fn(f64, f64, f64) -> f64;
```

#### 常微分方程
```rust
pub struct ODESolver<F>
where
    F: Fn(f64, &[f64]) -> Vec<f64>,
{
    f: F,
    t0: f64,
    y0: Vec<f64>,
}

impl<F> ODESolver<F>
where
    F: Fn(f64, &[f64]) -> Vec<f64>,
{
    pub fn new(f: F, t0: f64, y0: Vec<f64>) -> Self;
    
    pub fn euler(&self, t_end: f64, dt: f64) -> Vec<(f64, Vec<f64>)>;
    pub fn runge_kutta_4(&self, t_end: f64, dt: f64) -> Vec<(f64, Vec<f64>)>;
    pub fn runge_kutta_45(&self, t_end: f64, tol: f64) -> Vec<(f64, Vec<f64>)>;
    pub fn adams_bashforth(&self, t_end: f64, dt: f64) -> Vec<(f64, Vec<f64>)>;
}
```

#### 偏微分方程
```rust
pub struct PDESolver {
    domain: Domain,
    boundary: BoundaryCondition,
}

impl PDESolver {
    pub fn new(domain: Domain, boundary: BoundaryCondition) -> Self;
    
    pub fn solve_laplace(&self) -> Field;
    pub fn solve_poisson(&self, source: &Field) -> Field;
    pub fn solve_heat(&self, initial: &Field, t_end: f64, dt: f64) -> Vec<Field>;
    pub fn solve_wave(&self, initial: &Field, velocity: &Field, t_end: f64, dt: f64) -> Vec<Field>;
}
```

#### 向量场
```rust
pub fn divergence<F>(f: F, x: &[f64], h: f64) -> f64
where
    F: Fn(&[f64]) -> Vec<f64>;

pub fn curl<F>(f: F, x: &[f64], h: f64) -> Vec<f64>
where
    F: Fn(&[f64]) -> Vec<f64>;

pub fn laplacian<F>(f: F, x: &[f64], h: f64) -> f64
where
    F: Fn(&[f64]) -> f64;
```

### 拥有的能力
- 数值微分：一阶、二阶导数，梯度、Jacobian、Hessian
- 数值积分：多种积分方法，自适应步长
- 多重积分：2D、3D 积分
- ODE 求解：Euler、Runge-Kutta、Adams-Bashforth
- PDE 求解：Laplace、Poisson、热传导、波动方程
- 向量场：散度、旋度、Laplacian

### 边界

**做什么**：
- 实现数值微积分算法
- 求解常微分方程和偏微分方程
- 处理向量场运算

**不做什么**：
- 不实现符号微积分（仅数值）
- 不支持刚性 ODE（需要专门的求解器）
- 不处理高维 PDE（> 3D）

**依赖**：
- rcmg-core（向量、矩阵）
- rcmg-scalar（标量运算）
- rcmg-linalg（线性代数）

**被依赖**：
- rcmg-optim（优化算法）
- rcmg-physics（物理模拟）
- rcmg-curve（曲线微分）
- rcmg-surface（曲面微分）

### 文件结构

```
rcmg-calculus/
├── Cargo.toml
├── src/
│   ├── lib.rs              # 模块入口
│   ├── diff/
│   │   ├── mod.rs          # 数值微分
│   │   ├── derivative.rs   # 一阶导数
│   │   ├── second.rs       # 二阶导数
│   │   ├── gradient.rs     # 梯度
│   │   ├── jacobian.rs     # Jacobian
│   │   └── hessian.rs      # Hessian
│   ├── integrate/
│   │   ├── mod.rs          # 数值积分
│   │   ├── trapezoidal.rs  # 梯形法
│   │   ├── simpson.rs      # Simpson 法
│   │   ├── romberg.rs      # Romberg 法
│   │   ├── adaptive.rs     # 自适应积分
│   │   ├── gauss.rs        # Gauss 积分
│   │   └── multi.rs        # 多重积分
│   ├── ode/
│   │   ├── mod.rs          # ODE 求解
│   │   ├── euler.rs        # Euler 法
│   │   ├── rk4.rs          # Runge-Kutta 4
│   │   ├── rk45.rs         # Runge-Kutta 45
│   │   └── adams.rs        # Adams-Bashforth
│   ├── pde/
│   │   ├── mod.rs          # PDE 求解
│   │   ├── laplace.rs      # Laplace 方程
│   │   ├── poisson.rs      # Poisson 方程
│   │   ├── heat.rs         # 热传导方程
│   │   └── wave.rs         # 波动方程
│   └── field/
│       ├── mod.rs          # 向量场
│       ├── divergence.rs   # 散度
│       ├── curl.rs         # 旋度
│       └── laplacian.rs    # Laplacian
├── tests/
│   ├── diff_test.rs
│   ├── integrate_test.rs
│   ├── ode_test.rs
│   └── pde_test.rs
└── benches/
    └── calculus_bench.rs
```


