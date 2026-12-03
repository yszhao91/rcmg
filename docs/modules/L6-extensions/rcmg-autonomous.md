# rcmg-autonomous 模块规格

> 层级：L6 - 领域扩展层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供自动驾驶功能，包括路径规划、轨迹跟踪、障碍物检测，支持自动驾驶车辆。

### 要实现的功能

#### 路径规划
```rust
pub fn plan_path(start: Point3<f64>, goal: Point3<f64>, obstacles: &[Shape]) -> Result<Path, PlanError>;
pub fn plan_with_a_star(start: Point3<f64>, goal: Point3<f64>, grid: &OccupancyGrid) -> Result<Path, PlanError>;
pub fn plan_with_rrt(start: Point3<f64>, goal: Point3<f64>, obstacles: &[Shape]) -> Result<Path, PlanError>;
```

#### 轨迹跟踪
```rust
pub struct VehicleModel {
    pub wheelbase: f64,
    pub max_steering_angle: f64,
    pub max_velocity: f64,
}

impl VehicleModel {
    pub fn compute_control(&self, current: &Pose, target: &Pose) -> Control;
    pub fn predict(&self, current: &Pose, control: &Control, dt: f64) -> Pose;
}

pub struct Pose {
    pub position: Point3<f64>,
    pub orientation: f64,
}

pub struct Control {
    pub velocity: f64,
    pub steering_angle: f64,
}
```

#### 障碍物检测
```rust
pub fn detect_obstacles(point_cloud: &[Point3<f64>]) -> Vec<Obstacle>;
pub fn track_obstacles(obstacles: &[Obstacle], dt: f64) -> Vec<Obstacle>;
pub fn predict_collision(vehicle: &VehicleModel, obstacles: &[Obstacle], horizon: f64) -> bool;
```

#### 地图表示
```rust
pub struct OccupancyGrid {
    pub width: usize,
    pub height: usize,
    pub resolution: f64,
    pub data: Vec<u8>,
}

impl OccupancyGrid {
    pub fn is_occupied(&self, x: usize, y: usize) -> bool;
    pub fn set_occupied(&mut self, x: usize, y: usize, occupied: bool);
}
```

### 拥有的能力
- 路径规划：A*、RRT、RRT*、Hybrid A*
- 轨迹跟踪：纯追踪、Stanley、MPC
- 障碍物检测：点云处理、目标跟踪、碰撞预测
- 地图表示：占据栅格、代价地图
- 车辆模型：运动学模型、动力学模型

### 边界

**做什么**：
- 实现路径规划和轨迹跟踪
- 提供障碍物检测和地图表示
- 支持自动驾驶车辆

**不做什么**：
- 不实现传感器融合（由上层实现）
- 不处理感知算法（由专门模块实现）
- 不实现车辆控制（由上层实现）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-collision、rcmg-optim、rcmg-spatial

**被依赖**：
- 自动驾驶系统、机器人导航系统

### 文件结构

```
rcmg-autonomous/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── planning/
│   │   ├── mod.rs
│   │   ├── astar.rs
│   │   ├── rrt.rs
│   │   └── hybrid_astar.rs
│   ├── tracking/
│   │   ├── mod.rs
│   │   ├── pure_pursuit.rs
│   │   └── stanley.rs
│   ├── obstacle/
│   │   ├── mod.rs
│   │   ├── detection.rs
│   │   └── tracking.rs
│   ├── map/
│   │   ├── mod.rs
│   │   ├── occupancy.rs
│   │   └── costmap.rs
│   └── vehicle.rs
└── tests/
    └── autonomous_test.rs
```

