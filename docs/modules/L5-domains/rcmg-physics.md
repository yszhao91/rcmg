# rcmg-physics 模块规格

> 层级：L5 - 领域适配层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供物理模拟功能，包括刚体动力学、软体模拟、流体模拟、约束求解。

## 类型系统

rcmg-physics 直接使用 rcmg-core 的基础数学类型：

```rust
// src/lib.rs
pub use rcmg_core::{Vec2, Vec3, Vec4, Mat3, Mat4, Quat, Transform};
```

**设计原则**：
- ✅ 直接使用 rcmg-core 的类型
- ✅ 提供领域专用的高层抽象（RigidBody, Constraint, SoftBody）
- ❌ 不重复定义基础数学类型
- ❌ 不包装基础类型

详见：[类型系统分析](../../TYPE_SYSTEM_ANALYSIS.md)

### 要实现的功能

#### 刚体动力学
```rust
use rcmg_core::{Vec3, Quat, Mat3};

pub struct RigidBody {
    pub position: Vec3<f64>,
    pub rotation: Quat<f64>,
    pub velocity: Vec3<f64>,
    pub angular_velocity: Vec3<f64>,
    pub mass: f64,
    pub inertia: Mat3<f64>,
}

impl RigidBody {
    pub fn apply_force(&mut self, force: Vec3<f64>, point: Vec3<f64>);
    pub fn apply_impulse(&mut self, impulse: Vec3<f64>, point: Vec3<f64>);
    pub fn integrate(&mut self, dt: f64);
}
```

**使用示例**：

```rust
use rcmg_physics::{RigidBody, Vec3, Quat, Mat3};

let mut body = RigidBody {
    position: Vec3::new(0.0, 10.0, 0.0),
    rotation: Quat::identity(),
    velocity: Vec3::zero(),
    angular_velocity: Vec3::zero(),
    mass: 1.0,
    inertia: Mat3::identity(),
};

// 应用重力
let gravity = Vec3::new(0.0, -9.8, 0.0);
body.apply_force(gravity * body.mass, Vec3::zero());
```

#### 约束求解
```rust
use rcmg_core::Vec3;

pub enum Constraint {
    Distance(usize, usize, f64),
    Hinge(usize, usize, Vec3<f64>),
    Slider(usize, usize, Vec3<f64>),
    Fixed(usize, usize),
}

pub struct ConstraintSolver {
    pub constraints: Vec<Constraint>,
}

impl ConstraintSolver {
    pub fn solve(&mut self, bodies: &mut [RigidBody], dt: f64);
}
```

#### 软体模拟
```rust
use rcmg_core::Vec3;

pub struct SoftBody {
    pub particles: Vec<Particle>,
    pub springs: Vec<Spring>,
}

pub struct Particle {
    pub position: Vec3<f64>,
    pub velocity: Vec3<f64>,
    pub mass: f64,
}

impl SoftBody {
    pub fn simulate(&mut self, dt: f64);
}
```

#### 流体模拟
```rust
pub struct FluidSimulator {
    pub particles: Vec<FluidParticle>,
    pub density: f64,
    pub viscosity: f64,
}

impl FluidSimulator {
    pub fn step(&mut self, dt: f64);
    pub fn compute_density(&mut self);
    pub fn compute_pressure(&mut self);
}
```

### 拥有的能力
- 刚体动力学：位置、速度、加速度、力、冲量
- 约束求解：距离约束、铰链约束、滑块约束
- 软体模拟：质点弹簧系统、布料模拟
- 流体模拟：SPH、FLIP、PIC
- 碰撞响应：冲量法、约束法

### 边界

**做什么**：
- 实现物理模拟
- 提供刚体和软体动力学
- 支持约束求解

**不做什么**：
- 不实现渲染（由上层实现）
- 不处理大规模模拟（单机为主）
- 不实现GPU加速（可能在未来扩展）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-collision、rcmg-optim

**被依赖**：
- 游戏引擎、物理仿真应用

### 文件结构

```
rcmg-physics/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── rigidbody/
│   │   ├── mod.rs
│   │   ├── body.rs
│   │   └── integrator.rs
│   ├── constraint/
│   │   ├── mod.rs
│   │   ├── distance.rs
│   │   └── hinge.rs
│   ├── softbody/
│   │   ├── mod.rs
│   │   ├── particle.rs
│   │   └── spring.rs
│   └── fluid/
│       ├── mod.rs
│       ├── sph.rs
│       └── flip.rs
└── tests/
    └── physics_test.rs
```


