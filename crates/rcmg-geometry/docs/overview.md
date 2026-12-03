RCMG Geometry - 统一几何基础库

提供所有几何图元的唯一定义，用于 CAD、工程建模、游戏引擎等领域。

# 核心类型

## 基础几何图元
- [`Point2`] - 二维点（位置）
- [`Point3`] - 三维点（位置）
- [`Segment2`] - 二维线段
- [`Segment3`] - 三维线段
- [`Triangle2`] - 二维三角形
- [`Triangle3`] - 三维三角形
- [`Sphere`] - 球体（中心 + 半径）
- [`Box3`] - 轴对齐包围盒（最小点 + 最大点）
- [`OBB`] - 有向包围盒（中心 + 旋转轴 + 半轴长度）
- [`Plane`] - 平面（位置 + 法线）
- [`Ray`] - 射线（起点 + 方向）
- [`AABB`] - 轴对齐包围盒（旧版，推荐使用 Box3）

## CAD 专用类型
- [`Axis`] - 轴（位置 + 方向）
- [`CoordinateSystem`] - 坐标系（原点 + 三轴）
  - **用于 CAD 系统的刚体变换**（无缩放、无剪切）
  - 支持变换组合（compose）、逆变换（inverse）
  - 对应 OCCT 的 `gp_Ax2`/`gp_Ax3`

## 原语类型（向后兼容）
- [`Line3`] - 三维直线
- [`Plane3`] - [`Plane<f32>`] 的兼容名称
- [`Circle3`] - 三维圆

# 工具模块

- [`distance`] - 统一的距离计算
- [`intersection`] - 统一的相交测试

# 设计理念

**统一管理原则**：所有几何图元只在 rcmg-geometry 中定义一次。
其他模块（rcmg-game、rcmg-spatial、rcmg-algo）必须使用本模块的定义。

## 变换系统的使用场景

- **CAD 系统**：使用 [`CoordinateSystem`]
  - 刚体变换（平移 + 旋转，无缩放）
  - 适用于 rcmg-algo、rcmg-cad、rcmg-curve、rcmg-surface
  - 示例：零件定位、装配约束、坐标系转换

- **游戏引擎**：使用 `rcmg_game::Transform`
  - TRS 变换（平移 + 旋转 + 缩放）
  - 支持插值（lerp/slerp）
  - 适用于游戏对象、动画、场景图

- **通用仿射变换**：直接使用 `rcmg_core::Mat4`
  - 支持任意仿射变换（包括剪切）
  - 适用于图形渲染、投影变换

# 使用示例

```
use rcmg_geometry::{Plane, Ray, AABB, CoordinateSystem, distance, intersection};
use rcmg_core::XYZ;

// 创建平面
let plane = Plane::xy();
let dist = plane.distance_to_point(XYZ::new(1.0, 2.0, 3.0));

// 创建射线
let ray = Ray::new(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0));

// 创建 AABB
let aabb = AABB::from_center_half_extents(XYZ::ZERO, XYZ::new(1.0, 1.0, 1.0));

// 距离计算
let d = distance::point_to_plane(XYZ::new(0.0, 0.0, 5.0), &plane);

// 相交测试
if let Some(t) = intersection::ray_plane(&ray, &plane) {
    let hit_point = ray.point_at(t);
}

// CAD 变换示例
let cs1 = CoordinateSystem::identity().translated(XYZ::new(10.0, 0.0, 0.0));
let cs2 = CoordinateSystem::identity().translated(XYZ::new(0.0, 5.0, 0.0));
let composed = cs1.compose(&cs2);
let point = composed.transform_point(XYZ::new(1.0, 1.0, 1.0));
```
