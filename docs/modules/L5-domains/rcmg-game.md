# rcmg-game 模块规格

> 层级：L5 - 领域适配层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供游戏开发所需的数学和几何功能，包括变换、插值、路径、相机、视锥体剔除。

## 类型系统

rcmg-game 直接使用 rcmg-core 的基础数学类型，不重复实现：

```rust
// src/lib.rs

// ✅ 重导出 rcmg-core 的基础类型
pub use rcmg_core::{
    Vec2, Vec3, Vec4,
    Mat2, Mat3, Mat4,
    Quat,
    Transform,
};
```

**设计原则**：
- ✅ 直接使用 rcmg-core 的类型
- ✅ 提供领域专用的高层抽象（Camera, Frustum, Easing）
- ❌ 不重复定义基础数学类型
- ❌ 不包装基础类型

详见：[类型系统分析](../../TYPE_SYSTEM_ANALYSIS.md)

### 要实现的功能

#### 变换与插值
```rust
pub fn lerp<T: Scalar>(a: T, b: T, t: T) -> T;
pub fn slerp(q1: &Quat<f64>, q2: &Quat<f64>, t: f64) -> Quat<f64>;
pub fn cubic_bezier(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64;
pub fn ease_in_out(t: f64) -> f64;
```

#### 相机
```rust
use rcmg_core::{Vec3, Mat4};

pub struct Camera {
    pub position: Vec3<f64>,
    pub target: Vec3<f64>,
    pub up: Vec3<f64>,
    pub fov: f64,
    pub aspect: f64,
    pub near: f64,
    pub far: f64,
}

impl Camera {
    pub fn view_matrix(&self) -> Mat4<f64>;
    pub fn projection_matrix(&self) -> Mat4<f64>;
    pub fn frustum(&self) -> Frustum;
}
```

**使用示例**：

```rust
use rcmg_game::{Camera, Vec3, Mat4};

let camera = Camera {
    position: Vec3::new(0.0, 5.0, 10.0),
    target: Vec3::zero(),
    up: Vec3::unit_y(),
    fov: 60.0,
    aspect: 16.0 / 9.0,
    near: 0.1,
    far: 1000.0,
};

let view_matrix: Mat4<f64> = camera.view_matrix();
let proj_matrix: Mat4<f64> = camera.projection_matrix();
```

#### 视锥体剔除
```rust
use rcmg_core::Vec3;
use rcmg_geometry::{Plane, Sphere, AABB};

pub struct Frustum {
    pub planes: [Plane; 6],
}

impl Frustum {
    pub fn contains_point(&self, p: &Vec3<f64>) -> bool;
    pub fn contains_sphere(&self, sphere: &Sphere) -> bool;
    pub fn contains_aabb(&self, aabb: &AABB) -> bool;
}
```

#### 路径与样条
```rust
use rcmg_core::Vec3;
use rcmg_curve::Curve;

pub struct Path {
    pub points: Vec<Vec3<f64>>,
    pub curve: Box<dyn Curve<f64>>,
}

impl Path {
    pub fn evaluate(&self, t: f64) -> Vec3<f64>;
    pub fn tangent(&self, t: f64) -> Vec3<f64>;
    pub fn length(&self) -> f64;
}
```

### 拥有的能力
- 变换与插值：线性插值、球面插值、贝塞尔曲线、缓动函数
- 相机：视图矩阵、投影矩阵、视锥体
- 视锥体剔除：点、球体、AABB 剔除
- 路径与样条：路径求值、切线、长度
- 碰撞检测：射线投射、形状相交

### 边界

**做什么**：
- 提供游戏开发所需的数学功能
- 实现相机和视锥体剔除
- 支持路径和样条

**不做什么**：
- 不实现渲染（由游戏引擎实现）
- 不处理输入（由游戏引擎实现）
- 不实现物理模拟（由 rcmg-physics 实现）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-curve、rcmg-collision

**被依赖**：
- 游戏引擎、图形应用

### 文件结构

```
rcmg-game/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── transform.rs
│   ├── interpolation.rs
│   ├── camera.rs
│   ├── frustum.rs
│   ├── path.rs
│   └── easing.rs
└── tests/
    └── game_test.rs
```


