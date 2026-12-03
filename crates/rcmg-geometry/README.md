# rcmg-geometry

**RCMG 几何基础库** - 统一几何图元定义

[![Crates.io](https://img.shields.io/crates/v/rcmg-geometry.svg)](https://crates.io/crates/rcmg-geometry)
[![Documentation](https://docs.rs/rcmg-geometry/badge.svg)](https://docs.rs/rcmg-geometry)
[![License](https://img.shields.io/crates/l/rcmg-geometry.svg)](../LICENSE)

## 概述

`rcmg-geometry` 是 RCMG 项目的几何基础库，提供所有几何图元的**唯一定义**。所有其他模块（rcmg-game、rcmg-spatial、rcmg-algo、rcmg-cad）必须使用本模块的几何类型，避免重复定义。

### 核心特性

- **统一管理** - 所有几何图元只定义一次
- **类型丰富** - 18+ 种几何图元
- **CAD 专用** - CoordinateSystem 刚体变换系统
- **精确谓词** - 鲁棒的几何判定
- **no_std 支持** - 可用于嵌入式环境

## 快速开始

### 安装

```toml
[dependencies]
rcmg-geometry = "0.1.0"
```

### 基础示例

```rust
use rcmg_geometry::{Point3, Plane, Ray, Sphere, AABB};
use rcmg_core::XYZ;

// 创建点
let p = Point3::new(1.0, 2.0, 3.0);

// 创建平面（XY 平面）
let plane = Plane::xy();
let dist = plane.distance_to_point(XYZ::new(0.0, 0.0, 5.0)); // 5.0

// 创建射线
let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));

// 创建球体
let sphere = Sphere::new(XYZ::ZERO, 1.0);

// 创建 AABB
let aabb = AABB::from_center_half_extents(
    XYZ::ZERO,
    XYZ::new(1.0, 1.0, 1.0)
);
```

## 核心类型

### 基础几何图元

#### Point2 / Point3 - 点

表示二维或三维空间中的位置。

```rust
use rcmg_geometry::{Point2, Point3};

let p2 = Point2::new(1.0, 2.0);
let p3 = Point3::new(1.0, 2.0, 3.0);

// 距离计算
let dist = p3.distance_to(&Point3::ORIGIN);
```

#### Segment2 / Segment3 - 线段

有限长度的直线段。

```rust
use rcmg_geometry::Segment3;
use rcmg_core::XYZ;

let seg = Segment3::new(
    XYZ::new(0.0, 0.0, 0.0),
    XYZ::new(1.0, 0.0, 0.0)
);

let length = seg.length();
let midpoint = seg.midpoint();
```

#### Triangle2 / Triangle3 - 三角形

三个顶点定义的三角形。

```rust
use rcmg_geometry::Triangle3;
use rcmg_core::XYZ;

let tri = Triangle3::new(
    XYZ::new(0.0, 0.0, 0.0),
    XYZ::new(1.0, 0.0, 0.0),
    XYZ::new(0.0, 1.0, 0.0),
);

let area = tri.area();
let normal = tri.normal();
let centroid = tri.centroid();
```

#### Sphere - 球体

中心点和半径定义的球体。

```rust
use rcmg_geometry::Sphere;
use rcmg_core::XYZ;

let sphere = Sphere::new(XYZ::ZERO, 1.0);

let volume = sphere.volume();
let surface_area = sphere.surface_area();

// 点是否在球内
let inside = sphere.contains_point(XYZ::new(0.5, 0.0, 0.0));
```

#### AABB / Box3 - 轴对齐包围盒

轴对齐的矩形包围盒（Axis-Aligned Bounding Box）。

```rust
use rcmg_geometry::{AABB, Box3};
use rcmg_core::XYZ;

// 方式 1: 从最小点和最大点创建
let aabb = AABB::new(
    XYZ::new(-1.0, -1.0, -1.0),
    XYZ::new(1.0, 1.0, 1.0)
);

// 方式 2: 从中心和半轴长度创建
let aabb = AABB::from_center_half_extents(
    XYZ::ZERO,
    XYZ::new(1.0, 1.0, 1.0)
);

// 包围盒操作
let center = aabb.center();
let size = aabb.size();
let volume = aabb.volume();

// 相交测试
let intersects = aabb.intersects(&other_aabb);

// 合并包围盒
let merged = aabb.merge(&other_aabb);
```

#### OBB - 有向包围盒

带旋转的包围盒（Oriented Bounding Box）。

```rust
use rcmg_geometry::OBB;
use rcmg_core::{XYZ, Quat};

let obb = OBB::new(
    XYZ::ZERO,                    // 中心
    Quat::IDENTITY,               // 旋转
    XYZ::new(1.0, 2.0, 3.0)      // 半轴长度
);

// 点是否在 OBB 内
let inside = obb.contains_point(XYZ::new(0.5, 0.0, 0.0));
```

#### Plane - 平面

位置和法线定义的无限平面。

```rust
use rcmg_geometry::Plane;
use rcmg_core::XYZ;

// 预定义平面
let xy_plane = Plane::xy();
let xz_plane = Plane::xz();
let yz_plane = Plane::yz();

// 自定义平面
let plane = Plane::new(XYZ::new(0.0, 0.0, 1.0), 5.0);

// 点到平面的距离
let dist = plane.distance_to_point(XYZ::new(0.0, 0.0, 10.0));

// 点在平面的哪一侧
let side = plane.side_of_point(XYZ::new(0.0, 0.0, 10.0));

// 投影点到平面
let projected = plane.project_point(XYZ::new(1.0, 2.0, 10.0));
```

#### Ray - 射线

起点和方向定义的半无限直线。

```rust
use rcmg_geometry::Ray;
use rcmg_core::XYZ;

let ray = Ray::new(
    XYZ::ZERO,                    // 起点
    XYZ::new(1.0, 0.0, 0.0)      // 方向（会自动归一化）
);

// 获取射线上的点
let point = ray.point_at(5.0);  // 距离起点 5.0 的点

// 最近点
let closest = ray.closest_point_to(XYZ::new(5.0, 5.0, 0.0));
```

#### Cylinder - 圆柱体

轴线和半径定义的圆柱体。

```rust
use rcmg_geometry::Cylinder;
use rcmg_core::XYZ;

let cylinder = Cylinder::new(
    XYZ::ZERO,                    // 底面中心
    XYZ::new(0.0, 0.0, 10.0),    // 顶面中心
    1.0                           // 半径
);

let volume = cylinder.volume();
let surface_area = cylinder.surface_area();
```

### CAD 专用类型

#### CoordinateSystem - 坐标系

CAD 系统的刚体变换（平移 + 旋转，无缩放）。

```rust
use rcmg_geometry::CoordinateSystem;
use rcmg_core::{XYZ, Quat};

// 创建坐标系
let cs = CoordinateSystem::new(
    XYZ::new(10.0, 0.0, 0.0),    // 原点
    Quat::IDENTITY                // 旋转
);

// 变换点
let local_point = XYZ::new(1.0, 0.0, 0.0);
let world_point = cs.transform_point(local_point);

// 逆变换
let cs_inv = cs.inverse();
let back_to_local = cs_inv.transform_point(world_point);

// 组合变换
let cs1 = CoordinateSystem::new(XYZ::new(5.0, 0.0, 0.0), Quat::IDENTITY);
let cs2 = CoordinateSystem::new(XYZ::new(0.0, 5.0, 0.0), Quat::IDENTITY);
let cs_combined = cs1.compose(&cs2);
```

**使用场景**:
- 零件定位和装配
- 坐标系转换
- CAD 特征定位（孔、槽、圆角等）
- 对应 OCCT 的 `gp_Ax2` / `gp_Ax3`

#### Axis - 轴

位置和方向定义的轴线。

```rust
use rcmg_geometry::Axis;
use rcmg_core::XYZ;

let axis = Axis::new(
    XYZ::ZERO,                    // 位置
    XYZ::new(0.0, 0.0, 1.0)      // 方向
);

// 预定义轴
let x_axis = Axis::x();
let y_axis = Axis::y();
let z_axis = Axis::z();
```

### 工具模块

#### distance - 距离计算

统一的距离计算接口。

```rust
use rcmg_geometry::{distance, Point3, Plane, Segment3};
use rcmg_core::XYZ;

// 点到平面
let d1 = distance::point_to_plane(
    XYZ::new(0.0, 0.0, 5.0),
    &Plane::xy()
);

// 点到线段
let d2 = distance::point_to_segment(
    XYZ::new(5.0, 5.0, 0.0),
    &Segment3::new(XYZ::ZERO, XYZ::new(10.0, 0.0, 0.0))
);

// 点到三角形
let d3 = distance::point_to_triangle(
    XYZ::new(0.5, 0.5, 5.0),
    &Triangle3::new(
        XYZ::ZERO,
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0)
    )
);
```

#### intersection - 相交测试

统一的相交测试接口。

```rust
use rcmg_geometry::{intersection, Ray, Plane, Sphere, AABB};
use rcmg_core::XYZ;

// 射线-平面相交
let ray = Ray::new(XYZ::ZERO, XYZ::new(0.0, 0.0, 1.0));
let plane = Plane::new(XYZ::new(0.0, 0.0, 1.0), 5.0);
if let Some(t) = intersection::ray_plane(&ray, &plane) {
    let hit_point = ray.point_at(t);
}

// 射线-球体相交
let sphere = Sphere::new(XYZ::new(0.0, 0.0, 10.0), 1.0);
if let Some((t_near, t_far)) = intersection::ray_sphere(&ray, &sphere) {
    let entry_point = ray.point_at(t_near);
}

// 射线-AABB 相交
let aabb = AABB::from_center_half_extents(
    XYZ::new(0.0, 0.0, 10.0),
    XYZ::new(1.0, 1.0, 1.0)
);
if let Some((t_near, t_far)) = intersection::ray_aabb(&ray, &aabb) {
    let entry_point = ray.point_at(t_near);
}
```

#### predicates - 精确几何谓词

鲁棒的几何判定（避免浮点误差）。

```rust
use rcmg_geometry::predicates;
use rcmg_core::XYZ;

// 点的方向测试（2D）
let orientation = predicates::orient2d(
    [0.0, 0.0],
    [1.0, 0.0],
    [0.5, 0.5]
);

// 点在圆内测试（2D）
let in_circle = predicates::in_circle(
    [0.0, 0.0],
    [1.0, 0.0],
    [0.0, 1.0],
    [0.5, 0.5]
);

// 点的方向测试（3D）
let orientation_3d = predicates::orient3d(
    [0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0],
    [0.0, 1.0, 0.0],
    [0.0, 0.0, 1.0]
);
```

## 使用示例

### 示例 1: 射线投射

```rust
use rcmg_geometry::{Ray, Sphere, intersection};
use rcmg_core::XYZ;

let ray = Ray::new(XYZ::ZERO, XYZ::new(0.0, 0.0, 1.0));
let sphere = Sphere::new(XYZ::new(0.0, 0.0, 10.0), 2.0);

if let Some((t_near, t_far)) = intersection::ray_sphere(&ray, &sphere) {
    let entry = ray.point_at(t_near);
    let exit = ray.point_at(t_far);
    println!("Ray enters at {:?}, exits at {:?}", entry, exit);
}
```

### 示例 2: 包围盒层次结构

```rust
use rcmg_geometry::AABB;
use rcmg_core::XYZ;

let aabb1 = AABB::from_center_half_extents(
    XYZ::new(0.0, 0.0, 0.0),
    XYZ::new(1.0, 1.0, 1.0)
);

let aabb2 = AABB::from_center_half_extents(
    XYZ::new(1.5, 0.0, 0.0),
    XYZ::new(1.0, 1.0, 1.0)
);

// 合并包围盒
let merged = aabb1.merge(&aabb2);

// 相交测试
if aabb1.intersects(&aabb2) {
    println!("AABBs intersect!");
}
```

### 示例 3: CAD 坐标系变换

```rust
use rcmg_geometry::CoordinateSystem;
use rcmg_core::{XYZ, Quat};

// 零件坐标系（相对于世界坐标系）
let part_cs = CoordinateSystem::new(
    XYZ::new(100.0, 0.0, 0.0),
    Quat::from_axis_angle(XYZ::new(0.0, 0.0, 1.0), 45.0_f32.to_radians())
);

// 特征坐标系（相对于零件坐标系）
let feature_cs = CoordinateSystem::new(
    XYZ::new(10.0, 0.0, 0.0),
    Quat::IDENTITY
);

// 组合变换：特征在世界坐标系中的位置
let world_cs = part_cs.compose(&feature_cs);

// 变换点
let local_point = XYZ::new(5.0, 0.0, 0.0);
let world_point = world_cs.transform_point(local_point);
```

### 示例 4: 平面投影

```rust
use rcmg_geometry::Plane;
use rcmg_core::XYZ;

let plane = Plane::xy();

// 投影点到平面
let point = XYZ::new(1.0, 2.0, 5.0);
let projected = plane.project_point(point);

println!("Projected: {:?}", projected);  // (1.0, 2.0, 0.0)
```

## 设计理念

### 统一管理原则

所有几何图元只在 `rcmg-geometry` 中定义一次，其他模块必须使用本模块的定义：

- ✅ **正确**: `use rcmg_geometry::Plane;`
- ❌ **错误**: 在 `rcmg-algo` 中重新定义 `Plane`

### 变换系统的使用场景

| 场景 | 使用类型 | 特性 |
|------|---------|------|
| CAD 系统 | `CoordinateSystem` | 刚体变换（平移+旋转） |
| 游戏引擎 | `rcmg_game::Transform` | TRS 变换（平移+旋转+缩放） |
| 通用仿射变换 | `rcmg_core::Mat4` | 任意仿射变换（包括剪切） |

## 性能特性

- 所有类型都是 `Copy` 的（小对象）
- 零成本抽象（编译时优化）
- SIMD 优化（通过 rcmg-core）
- no_std 支持（可用于嵌入式）

## 测试覆盖

- 单元测试: 192+ 个
- 集成测试: 47+ 个
- 边界条件测试: 零尺寸、退化几何、数值稳定性

运行测试：

```bash
cargo test -p rcmg-geometry
```

## 依赖关系

```
rcmg-geometry
├── rcmg-core (核心数学类型)
└── rcmg-traits (通用 trait)
```

## 与其他库对比

| 特性 | rcmg-geometry | parry3d | ncollide3d |
|------|---------------|---------|------------|
| 几何图元 | ✓ | ✓ | ✓ |
| CAD 坐标系 | ✓ | ✗ | ✗ |
| 精确谓词 | ✓ | ✗ | ✗ |
| no_std | ✓ | ✓ | ✓ |
| 统一管理 | ✓ | ✗ | ✗ |

## 参考资料

- [Real-Time Collision Detection](https://realtimecollisiondetection.net/) - Christer Ericson
- [Geometric Tools](https://www.geometrictools.com/) - David Eberly
- [CGAL](https://www.cgal.org/) - Computational Geometry Algorithms Library

## 许可证

MIT OR Apache-2.0
