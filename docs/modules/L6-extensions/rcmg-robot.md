# rcmg-robot 模块规格

> 层级：L6 - 领域扩展层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供机器人学功能，包括运动学、动力学、轨迹规划、碰撞检测，支持机械臂和移动机器人。

### 要实现的功能

#### 运动学
```rust
pub struct Robot {
    pub links: Vec<Link>,
    pub joints: Vec<Joint>,
}

pub struct Link {
    pub length: f64,
    pub mass: f64,
    pub inertia: Matrix3<f64>,
}

pub enum Joint {
    Revolute { axis: Vector3<f64>, limits: (f64, f64) },
    Prismatic { axis: Vector3<f64>, limits: (f64, f64) },
}

impl Robot {
    pub fn forward_kinematics(&self, joint_angles: &[f64]) -> Transform3<f64>;
    pub fn inverse_kinematics(&self, target: &Transform3<f64>) -> Result<Vec<f64>, IKError>;
    pub fn jacobian(&self, joint_angles: &[f64]) -> Matrix<f64>;
}
```

#### 动力学
```rust
impl Robot {
    pub fn compute_mass_matrix(&self, q: &[f64]) -> Matrix<f64>;
    pub fn compute_coriolis(&self, q: &[f64], qd: &[f64]) -> Vector<f64>;
    pub fn compute_gravity(&self, q: &[f64]) -> Vector<f64>;
    pub fn inverse_dynamics(&self, q: &[f64], qd: &[f64], qdd: &[f64]) -> Vector<f64>;
}
```

#### 轨迹规划
```rust
pub fn plan_trajectory(start: &[f64], goal: &[f64], duration: f64) -> Trajectory;
pub fn plan_cartesian_path(robot: &Robot, waypoints: &[Transform3<f64>]) -> Result<Trajectory, PlanError>;
pub fn plan_with_obstacles(robot: &Robot, start: &[f64], goal: &[f64], obstacles: &[Shape]) -> Result<Trajectory, PlanError>;

pub struct Trajectory {
    pub waypoints: Vec<Vec<f64>>,
    pub times: Vec<f64>,
}

impl Trajectory {
    pub fn evaluate(&self, t: f64) -> Vec<f64>;
    pub fn velocity(&self, t: f64) -> Vec<f64>;
}
```

#### 碰撞检测
```rust
pub fn check_self_collision(robot: &Robot, q: &[f64]) -> bool;
pub fn check_environment_collision(robot: &Robot, q: &[f64], obstacles: &[Shape]) -> bool;
```

### 拥有的能力
- 运动学：正运动学、逆运动学、雅可比矩阵
- 动力学：质量矩阵、科氏力、重力、逆动力学
- 轨迹规划：关节空间规划、笛卡尔空间规划、避障规划
- 碰撞检测：自碰撞检测、环境碰撞检测
- 控制：PID控制、力控制、阻抗控制

### 边界

**做什么**：
- 实现机器人运动学和动力学
- 提供轨迹规划和碰撞检测
- 支持机械臂和移动机器人

**不做什么**：
- 不实现机器人控制器（由上层实现）
- 不处理传感器数据（由上层实现）
- 不实现机器人仿真（由专门软件实现）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-constraints、rcmg-collision、rcmg-optim

**被依赖**：
- 机器人控制系统、机器人仿真软件

### 文件结构

```
rcmg-robot/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── kinematics/
│   │   ├── mod.rs
│   │   ├── forward.rs
│   │   ├── inverse.rs
│   │   └── jacobian.rs
│   ├── dynamics/
│   │   ├── mod.rs
│   │   ├── mass_matrix.rs
│   │   └── inverse.rs
│   ├── planning/
│   │   ├── mod.rs
│   │   ├── trajectory.rs
│   │   └── rrt.rs
│   └── collision.rs
└── tests/
    └── robot_test.rs
```


