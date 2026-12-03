# rcmg-optim 模块规格

> 层级：L4 - 高级算法层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供优化算法，包括无约束优化、约束优化、全局优化，支持数值优化和几何优化。

### 要实现的功能

#### 无约束优化
```rust
pub fn gradient_descent<F>(f: F, x0: &[f64], lr: f64, max_iter: usize) -> Vec<f64>
where F: Fn(&[f64]) -> f64;

pub fn conjugate_gradient<F>(f: F, x0: &[f64], max_iter: usize) -> Vec<f64>
where F: Fn(&[f64]) -> f64;

pub fn bfgs<F>(f: F, x0: &[f64], max_iter: usize) -> Vec<f64>
where F: Fn(&[f64]) -> f64;

pub fn lbfgs<F>(f: F, x0: &[f64], m: usize, max_iter: usize) -> Vec<f64>
where F: Fn(&[f64]) -> f64;

pub fn newton_method<F>(f: F, x0: &[f64], max_iter: usize) -> Vec<f64>
where F: Fn(&[f64]) -> f64;
```

#### 约束优化
```rust
pub fn lagrange_multiplier<F, G>(f: F, g: G, x0: &[f64]) -> Vec<f64>
where
    F: Fn(&[f64]) -> f64,
    G: Fn(&[f64]) -> Vec<f64>;

pub fn penalty_method<F, G>(f: F, g: G, x0: &[f64], penalty: f64) -> Vec<f64>
where
    F: Fn(&[f64]) -> f64,
    G: Fn(&[f64]) -> Vec<f64>;

pub fn augmented_lagrangian<F, G>(f: F, g: G, x0: &[f64]) -> Vec<f64>
where
    F: Fn(&[f64]) -> f64,
    G: Fn(&[f64]) -> Vec<f64>;

pub fn sqp<F, G>(f: F, g: G, x0: &[f64]) -> Vec<f64>
where
    F: Fn(&[f64]) -> f64,
    G: Fn(&[f64]) -> Vec<f64>;
```

#### 全局优化
```rust
pub fn simulated_annealing<F>(f: F, x0: &[f64], temp: f64, cooling: f64) -> Vec<f64>
where F: Fn(&[f64]) -> f64;

pub fn genetic_algorithm<F>(f: F, bounds: &[(f64, f64)], pop: usize, gen: usize) -> Vec<f64>
where F: Fn(&[f64]) -> f64;

pub fn particle_swarm<F>(f: F, bounds: &[(f64, f64)], particles: usize, iter: usize) -> Vec<f64>
where F: Fn(&[f64]) -> f64;

pub fn differential_evolution<F>(f: F, bounds: &[(f64, f64)], pop: usize, gen: usize) -> Vec<f64>
where F: Fn(&[f64]) -> f64;
```

#### 线搜索
```rust
pub fn backtracking_line_search<F>(f: F, x: &[f64], d: &[f64], alpha: f64) -> f64
where F: Fn(&[f64]) -> f64;

pub fn wolfe_line_search<F>(f: F, x: &[f64], d: &[f64]) -> f64
where F: Fn(&[f64]) -> f64;
```

### 拥有的能力
- 无约束优化：梯度下降、共轭梯度、BFGS、L-BFGS、牛顿法
- 约束优化：拉格朗日乘子法、罚函数法、增广拉格朗日法、SQP
- 全局优化：模拟退火、遗传算法、粒子群、差分进化
- 线搜索：回溯线搜索、Wolfe 条件
- 信赖域方法：Levenberg-Marquardt

### 边界

**做什么**：
- 实现优化算法
- 提供数值优化和几何优化
- 支持约束和无约束优化

**不做什么**：
- 不实现机器学习算法（由 rcmg-ai 实现）
- 不处理大规模优化（单机为主）
- 不实现并行优化（可能在未来扩展）

**依赖**：
- rcmg-core、rcmg-linalg、rcmg-calculus

**被依赖**：
- rcmg-constraints、rcmg-physics、rcmg-ai、rcmg-robot

### 文件结构

```
rcmg-optim/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── unconstrained/
│   │   ├── mod.rs
│   │   ├── gradient.rs
│   │   ├── conjugate.rs
│   │   ├── bfgs.rs
│   │   └── newton.rs
│   ├── constrained/
│   │   ├── mod.rs
│   │   ├── lagrange.rs
│   │   ├── penalty.rs
│   │   └── sqp.rs
│   ├── global/
│   │   ├── mod.rs
│   │   ├── sa.rs
│   │   ├── ga.rs
│   │   └── pso.rs
│   └── line_search.rs
└── tests/
    └── optim_test.rs
```


