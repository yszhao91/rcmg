# rcmg-optim

数值优化算法库，提供梯度下降、BFGS、Levenberg-Marquardt 等经典优化算法。

## 功能特性

- **梯度下降**: 基础优化算法，支持动量和自适应学习率
- **牛顿法**: 二阶优化算法，使用 Hessian 矩阵加速收敛
- **BFGS**: 拟牛顿法，避免直接计算 Hessian 矩阵
- **Levenberg-Marquardt**: 非线性最小二乘优化，结合梯度下降和高斯-牛顿法
- **线搜索**: 回溯线搜索、Wolfe 条件
- **no_std 支持**: 可在嵌入式环境使用

## 快速开始

```rust
use rcmg_optim::GradientDescent;
use rcmg_core::XYZ;

// 创建优化器
let optimizer = GradientDescent::new(
    0.1,   // 学习率
    100,   // 最大迭代次数
    1e-6,  // 收敛阈值
);

// 最小化 f(x,y,z) = x² + y² + z²
let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);

let initial = XYZ::new(1.0, 1.0, 1.0);
let result = optimizer.minimize(initial, gradient);

println!("最优解: {:?}", result); // 接近 (0, 0, 0)
```

## 核心 API

### 梯度下降

梯度下降是最基础的优化算法，沿负梯度方向迭代更新参数。

```rust
use rcmg_optim::GradientDescent;
use rcmg_core::XYZ;

let optimizer = GradientDescent::new(0.1, 100, 1e-6);

// 最小化 Rosenbrock 函数
let gradient = |p: XYZ<f32>| {
    let x = p.x;
    let y = p.y;
    XYZ::new(
        -2.0 * (1.0 - x) + 400.0 * x * (x * x - y),
        200.0 * (y - x * x),
        0.0,
    )
};

let result = optimizer.minimize(XYZ::new(0.0, 0.0, 0.0), gradient);
```

#### 带动量的梯度下降

动量法通过累积历史梯度来加速收敛。

```rust
let result = optimizer.minimize_with_momentum(
    XYZ::new(0.0, 0.0, 0.0),
    gradient,
    0.9, // 动量系数
);
```

### 牛顿法

牛顿法使用二阶导数（Hessian 矩阵）来加速收敛。

```rust
use rcmg_optim::NewtonMethod;
use rcmg_core::XYZ;

let optimizer = NewtonMethod::new(100, 1e-6);

// 梯度函数
let gradient = |p: XYZ<f32>| XYZ::new(2.0 * p.x, 2.0 * p.y, 2.0 * p.z);

// Hessian 矩阵函数
let hessian = |_p: XYZ<f32>| {
    // 返回 3x3 Hessian 矩阵
    vec![
        vec![2.0, 0.0, 0.0],
        vec![0.0, 2.0, 0.0],
        vec![0.0, 0.0, 2.0],
    ]
};

let result = optimizer.minimize(XYZ::new(1.0, 1.0, 1.0), gradient, hessian);
```

### BFGS 拟牛顿法

BFGS 通过迭代更新 Hessian 矩阵的近似来避免直接计算 Hessian。

```rust
use rcmg_optim::BFGS;

let optimizer = BFGS::new(100, 1e-6);

// 最小化 f(x) = x₁² + x₂²
let gradient = |x: &[f64]| vec![2.0 * x[0], 2.0 * x[1]];

let initial = vec![1.0, 1.0];
let result = optimizer.minimize(&initial, gradient);

println!("最优解: {:?}", result); // 接近 [0, 0]
```

### Levenberg-Marquardt 算法

LM 算法用于非线性最小二乘问题，特别适合曲线拟合。

```rust
use rcmg_optim::LevenbergMarquardt;

let optimizer = LevenbergMarquardt::new(100, 1e-6);

// 拟合数据到模型 y = a*x + b
let data = vec![
    (1.0, 2.1),
    (2.0, 4.0),
    (3.0, 5.9),
    (4.0, 8.1),
];

// 残差函数
let residual = |params: &[f64]| {
    data.iter()
        .map(|(x, y)| params[0] * x + params[1] - y)
        .collect()
};

// Jacobian 矩阵
let jacobian = |_params: &[f64]| {
    data.iter()
        .map(|(x, _y)| vec![*x, 1.0])
        .collect()
};

let initial = vec![1.0, 0.0];
let result = optimizer.minimize(&initial, residual, jacobian);

println!("拟合参数: a={}, b={}", result[0], result[1]);
```

## 算法原理

### 梯度下降

梯度下降通过沿负梯度方向迭代更新参数：

```
x_{k+1} = x_k - α ∇f(x_k)
```

- α: 学习率（步长）
- ∇f(x): 梯度

收敛速度：线性收敛  
时间复杂度：O(n) 每次迭代，n 为参数数量

### 牛顿法

牛顿法使用二阶泰勒展开：

```
x_{k+1} = x_k - H⁻¹(x_k) ∇f(x_k)
```

- H: Hessian 矩阵（二阶导数）
- H⁻¹: Hessian 逆矩阵

收敛速度：二次收敛（接近最优解时）  
时间复杂度：O(n³) 每次迭代（求逆矩阵）

### BFGS 拟牛顿法

BFGS 通过迭代更新 Hessian 逆矩阵的近似 B_k：

```
x_{k+1} = x_k - α_k B_k ∇f(x_k)
```

BFGS 更新公式：

```
B_{k+1} = B_k + (1 + y_k^T B_k y_k / s_k^T y_k) (s_k s_k^T / s_k^T y_k) 
          - (B_k y_k s_k^T + s_k y_k^T B_k) / s_k^T y_k
```

- s_k = x_{k+1} - x_k
- y_k = ∇f(x_{k+1}) - ∇f(x_k)

收敛速度：超线性收敛  
时间复杂度：O(n²) 每次迭代

### Levenberg-Marquardt 算法

LM 算法求解非线性最小二乘问题 min ||f(x)||²：

```
x_{k+1} = x_k - (J^T J + λ I)⁻¹ J^T f(x_k)
```

- J: Jacobian 矩阵
- λ: 阻尼因子（自适应调整）
- λ → 0: 接近高斯-牛顿法
- λ → ∞: 接近梯度下降

收敛速度：二次收敛（接近最优解时）  
时间复杂度：O(n³) 每次迭代

## 性能特性

### 收敛速度

- 梯度下降: 线性收敛，O(1/k)
- 动量梯度下降: 加速线性收敛
- 牛顿法: 二次收敛，O(1/k²)
- BFGS: 超线性收敛
- LM: 二次收敛（接近最优解时）

### 时间复杂度（每次迭代）

- 梯度下降: O(n)
- 牛顿法: O(n³)（求逆矩阵）
- BFGS: O(n²)（矩阵更新）
- LM: O(mn² + n³)，m 为残差数量

### 空间复杂度

- 梯度下降: O(n)
- 牛顿法: O(n²)（存储 Hessian）
- BFGS: O(n²)（存储 Hessian 近似）
- LM: O(mn + n²)（存储 Jacobian 和 Hessian）

### 适用场景

- **梯度下降**: 大规模问题、简单函数
- **牛顿法**: 小规模问题、二次函数
- **BFGS**: 中等规模问题、一般非线性函数
- **LM**: 非线性最小二乘、曲线拟合

## 使用示例

### 示例 1: 曲线拟合

```rust
use rcmg_optim::LevenbergMarquardt;

// 拟合数据到高斯函数 y = a * exp(-((x-b)/c)²)
let data = vec![
    (0.0, 0.1),
    (1.0, 0.5),
    (2.0, 1.0),
    (3.0, 0.5),
    (4.0, 0.1),
];

let residual = |params: &[f64]| {
    let (a, b, c) = (params[0], params[1], params[2]);
    data.iter()
        .map(|(x, y)| {
            let model = a * (-((*x - b) / c).powi(2)).exp();
            model - y
        })
        .collect()
};

let jacobian = |params: &[f64]| {
    let (a, b, c) = (params[0], params[1], params[2]);
    data.iter()
        .map(|(x, _y)| {
            let exp_term = (-((*x - b) / c).powi(2)).exp();
            let da = exp_term;
            let db = 2.0 * a * (*x - b) / (c * c) * exp_term;
            let dc = 2.0 * a * (*x - b).powi(2) / (c * c * c) * exp_term;
            vec![da, db, dc]
        })
        .collect()
};

let optimizer = LevenbergMarquardt::new(100, 1e-6);
let initial = vec![1.0, 2.0, 1.0];
let result = optimizer.minimize(&initial, residual, jacobian);

println!("拟合参数: a={}, b={}, c={}", result[0], result[1], result[2]);
```

### 示例 2: 逆运动学求解

```rust
use rcmg_optim::BFGS;

// 2 自由度机械臂逆运动学
// 目标: 末端到达 (target_x, target_y)
fn forward_kinematics(theta1: f64, theta2: f64, l1: f64, l2: f64) -> (f64, f64) {
    let x = l1 * theta1.cos() + l2 * (theta1 + theta2).cos();
    let y = l1 * theta1.sin() + l2 * (theta1 + theta2).sin();
    (x, y)
}

let target = (1.5, 1.0);
let (l1, l2) = (1.0, 1.0);

let gradient = |angles: &[f64]| {
    let (theta1, theta2) = (angles[0], angles[1]);
    let (x, y) = forward_kinematics(theta1, theta2, l1, l2);
    
    // 误差梯度
    let dx = x - target.0;
    let dy = y - target.1;
    
    // Jacobian 转置
    let j11 = -l1 * theta1.sin() - l2 * (theta1 + theta2).sin();
    let j12 = -l2 * (theta1 + theta2).sin();
    let j21 = l1 * theta1.cos() + l2 * (theta1 + theta2).cos();
    let j22 = l2 * (theta1 + theta2).cos();
    
    vec![
        2.0 * (j11 * dx + j21 * dy),
        2.0 * (j12 * dx + j22 * dy),
    ]
};

let optimizer = BFGS::new(100, 1e-6);
let initial = vec![0.5, 0.5];
let result = optimizer.minimize(&initial, gradient);

println!("关节角度: θ1={}, θ2={}", result[0], result[1]);
```

### 示例 3: 能量最小化

```rust
use rcmg_optim::GradientDescent;
use rcmg_core::XYZ;

// 弹簧-质点系统能量最小化
struct Spring {
    rest_length: f32,
    stiffness: f32,
}

fn spring_energy(p1: XYZ<f32>, p2: XYZ<f32>, spring: &Spring) -> f32 {
    let length = (p2 - p1).length();
    let delta = length - spring.rest_length;
    0.5 * spring.stiffness * delta * delta
}

fn spring_gradient(p: XYZ<f32>, other: XYZ<f32>, spring: &Spring) -> XYZ<f32> {
    let dir = p - other;
    let length = dir.length();
    let delta = length - spring.rest_length;
    dir.normalize() * spring.stiffness * delta
}

let spring = Spring {
    rest_length: 1.0,
    stiffness: 100.0,
};

let fixed_point = XYZ::new(0.0, 0.0, 0.0);
let gradient = |p: XYZ<f32>| spring_gradient(p, fixed_point, &spring);

let optimizer = GradientDescent::new(0.01, 1000, 1e-6);
let initial = XYZ::new(2.0, 0.0, 0.0);
let result = optimizer.minimize(initial, gradient);

println!("平衡位置: {:?}", result); // 接近 (1, 0, 0)
```

### 示例 4: 参数估计

```rust
use rcmg_optim::LevenbergMarquardt;

// 估计圆的参数 (center_x, center_y, radius)
let points = vec![
    (1.0, 0.0),
    (0.707, 0.707),
    (0.0, 1.0),
    (-0.707, 0.707),
    (-1.0, 0.0),
];

let residual = |params: &[f64]| {
    let (cx, cy, r) = (params[0], params[1], params[2]);
    points
        .iter()
        .map(|(x, y)| {
            let dist = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            dist - r
        })
        .collect()
};

let jacobian = |params: &[f64]| {
    let (cx, cy, _r) = (params[0], params[1], params[2]);
    points
        .iter()
        .map(|(x, y)| {
            let dist = ((x - cx).powi(2) + (y - cy).powi(2)).sqrt();
            let dcx = -(x - cx) / dist;
            let dcy = -(y - cy) / dist;
            let dr = -1.0;
            vec![dcx, dcy, dr]
        })
        .collect()
};

let optimizer = LevenbergMarquardt::new(100, 1e-6);
let initial = vec![0.0, 0.0, 1.0];
let result = optimizer.minimize(&initial, residual, jacobian);

println!("圆心: ({}, {}), 半径: {}", result[0], result[1], result[2]);
```

## 依赖关系

### 必需依赖

- `rcmg-core`: 核心数学类型（XYZ、Vec3）
- `rcmg-traits`: Trait 定义（Scalar、FloatScalar）
- `rcmg-linalg`: 线性代数（矩阵运算、求解器）
- `rcmg-calculus`: 微积分（数值微分、积分）

### 被依赖模块

- `rcmg-cad`: CAD 系统（约束求解）
- `rcmg-robot`: 机器人学（逆运动学）
- `rcmg-curve`: 曲线拟合（参数优化）
- `rcmg-constraints`: 约束求解（优化问题）

## 参考资料

### 算法论文

- [BFGS Method](https://en.wikipedia.org/wiki/Broyden%E2%80%93Fletcher%E2%80%93Goldfarb%E2%80%93Shanno_algorithm) - Broyden, Fletcher, Goldfarb, Shanno, 1970
- [Levenberg-Marquardt Algorithm](https://people.duke.edu/~hpgavin/ce281/lm.pdf) - Levenberg, 1944; Marquardt, 1963
- [Numerical Optimization](https://www.csie.ntu.edu.tw/~r97002/temp/num_optimization.pdf) - Nocedal & Wright, 2006

### 实现参考

- [scipy.optimize](https://docs.scipy.org/doc/scipy/reference/optimize.html) - Python 优化库
- [Ceres Solver](http://ceres-solver.org/) - Google 非线性最小二乘求解器
- [NLopt](https://nlopt.readthedocs.io/) - 非线性优化库

## 许可证

MIT OR Apache-2.0

## 贡献

欢迎提交 Issue 和 Pull Request！详见 [CONTRIBUTING.md](../../docs/CONTRIBUTING.md)
