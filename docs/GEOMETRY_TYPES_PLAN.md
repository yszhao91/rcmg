# RCMG 几何类型补充计划

**创建时间**: 2026-04-27  
**状态**: 规划中  
**目标**: 补充 RCMG 缺失的基本几何结构

---

## 当前状态分析

### ✅ 已实现的类型

**rcmg-core (原始坐标)**:
- `XY<T>` - 二维坐标
- `XYZ<T>` - 三维坐标
- `Vec2<T>` - 二维向量 ✅ 新增
- `Vec3<T>` - 三维向量 ✅ 新增

**rcmg-geometry (几何图元)**:
- `Plane` - 平面（点 + 法线）
- `Ray` - 射线
- `AABB` - 轴对齐包围盒
- `Axis` / `Axis2` - 轴
- `Direction2` / `Direction3` - 方向
- `CoordinateSystem` / `CoordinateSystem2` - 坐标系
- `Point3` - 三维点（primitives）
- `Line3` - 三维直线（primitives）
- `Plane3` - 三维平面（primitives）
- `Circle3` - 三维圆（primitives）

### ❌ 缺失的类型

#### P0 - 高优先级（立即补充）

**基础几何图元**:
1. `Point2<T>` - 二维点（区别于 Vec2）
2. `Segment2<T>` / `Segment3<T>` - 线段
3. `Triangle<T>` - 三角形
4. `Sphere<T>` - 球体
5. `Box<T>` - 长方体（轴对齐）
6. `OBB<T>` - 有向包围盒

**二维几何**:
7. `Line2<T>` - 二维直线
8. `Circle2<T>` - 二维圆
9. `Polygon<T>` - 多边形

#### P1 - 中优先级（后续补充）

**二次曲面**:
10. `Cylinder<T>` - 圆柱体
11. `Cone<T>` - 圆锥体
12. `Torus<T>` - 圆环体
13. `Ellipsoid<T>` - 椭球体

**圆锥曲线**:
14. `Ellipse2<T>` / `Ellipse3<T>` - 椭圆
15. `Hyperbola2<T>` / `Hyperbola3<T>` - 双曲线
16. `Parabola2<T>` / `Parabola3<T>` - 抛物线

#### P2 - 低优先级（特殊用途）

**复杂几何**:
17. `Polyline<T>` - 折线
18. `BezierCurve<T>` - 贝塞尔曲线（可能放在 rcmg-curve）
19. `BSplineCurve<T>` - B 样条曲线（可能放在 rcmg-curve）

---

## 实施计划

### 阶段 1: 修复类型系统（P0，当前任务）

**目标**: 建立类型安全的几何类型系统

#### 1.1 修复 Point3 运算符重载

**文件**: `crates/rcmg-geometry/src/primitives.rs`

**当前问题**:
```rust
// ❌ 当前 Point3 可能允许不合理的运算
impl Add for Point3 {
    // Point + Point 应该是编译错误
}
```

**修复方案**:
```rust
use rcmg_core::{Vec3, XYZ};

// ✅ 只允许 Point - Point → Vec3
impl Sub for Point3 {
    type Output = Vec3<f32>;
    fn sub(self, other: Point3) -> Vec3<f32> {
        Vec3::from_xyz(self.position - other.position)
    }
}

// ✅ 只允许 Point + Vec3 → Point
impl Add<Vec3<f32>> for Point3 {
    type Output = Point3;
    fn add(self, v: Vec3<f32>) -> Point3 {
        Point3::from_vec(self.position + v.inner)
    }
}

// ✅ 只允许 Point - Vec3 → Point
impl Sub<Vec3<f32>> for Point3 {
    type Output = Point3;
    fn sub(self, v: Vec3<f32>) -> Point3 {
        Point3::from_vec(self.position - v.inner)
    }
}
```

#### 1.2 添加 Point2 类型

**文件**: `crates/rcmg-geometry/src/point.rs`（新建）

**实现**:
```rust
use rcmg_core::{Vec2, XY};

/// 二维点（表示位置）
#[repr(transparent)]
pub struct Point2<T = f32> {
    pub(crate) inner: XY<T>,
}

impl<T: Scalar> Point2<T> {
    pub fn new(x: T, y: T) -> Self;
    pub fn origin() -> Self;
    pub fn x(&self) -> T;
    pub fn y(&self) -> T;
    pub fn distance_to(&self, other: &Point2<T>) -> T;
    pub fn midpoint(&self, other: &Point2<T>) -> Point2<T>;
}

// Point2 - Point2 → Vec2
impl<T: Scalar> Sub for Point2<T> {
    type Output = Vec2<T>;
}

// Point2 + Vec2 → Point2
impl<T: Scalar> Add<Vec2<T>> for Point2<T> {
    type Output = Point2<T>;
}
```

---

### 阶段 2: 补充基础几何图元（P0）

#### 2.1 线段类型

**文件**: `crates/rcmg-geometry/src/segment.rs`（新建）

```rust
/// 二维线段
pub struct Segment2<T = f32> {
    pub start: Point2<T>,
    pub end: Point2<T>,
}

impl<T: FloatScalar> Segment2<T> {
    pub fn new(start: Point2<T>, end: Point2<T>) -> Self;
    pub fn length(&self) -> T;
    pub fn direction(&self) -> Vec2<T>;
    pub fn midpoint(&self) -> Point2<T>;
    pub fn point_at(&self, t: T) -> Point2<T>;
    pub fn closest_point(&self, p: &Point2<T>) -> Point2<T>;
    pub fn distance_to_point(&self, p: &Point2<T>) -> T;
}

/// 三维线段
pub struct Segment3<T = f32> {
    pub start: Point3<T>,
    pub end: Point3<T>,
}

impl<T: FloatScalar> Segment3<T> {
    pub fn new(start: Point3<T>, end: Point3<T>) -> Self;
    pub fn length(&self) -> T;
    pub fn direction(&self) -> Vec3<T>;
    pub fn midpoint(&self) -> Point3<T>;
    pub fn point_at(&self, t: T) -> Point3<T>;
    pub fn closest_point(&self, p: &Point3<T>) -> Point3<T>;
    pub fn distance_to_point(&self, p: &Point3<T>) -> T;
    pub fn distance_to_segment(&self, other: &Segment3<T>) -> T;
}
```

#### 2.2 三角形类型

**文件**: `crates/rcmg-geometry/src/triangle.rs`（新建）

```rust
/// 三维三角形
pub struct Triangle<T = f32> {
    pub v0: Point3<T>,
    pub v1: Point3<T>,
    pub v2: Point3<T>,
}

impl<T: FloatScalar> Triangle<T> {
    pub fn new(v0: Point3<T>, v1: Point3<T>, v2: Point3<T>) -> Self;
    pub fn area(&self) -> T;
    pub fn normal(&self) -> Vec3<T>;
    pub fn centroid(&self) -> Point3<T>;
    pub fn barycentric(&self, p: &Point3<T>) -> (T, T, T);
    pub fn contains_point(&self, p: &Point3<T>) -> bool;
    pub fn closest_point(&self, p: &Point3<T>) -> Point3<T>;
}
```

#### 2.3 球体类型

**文件**: `crates/rcmg-geometry/src/sphere.rs`（新建）

```rust
/// 球体
pub struct Sphere<T = f32> {
    pub center: Point3<T>,
    pub radius: T,
}

impl<T: FloatScalar> Sphere<T> {
    pub fn new(center: Point3<T>, radius: T) -> Self;
    pub fn volume(&self) -> T;
    pub fn surface_area(&self) -> T;
    pub fn contains_point(&self, p: &Point3<T>) -> bool;
    pub fn distance_to_point(&self, p: &Point3<T>) -> T;
    pub fn intersect_ray(&self, ray: &Ray<T>) -> Option<(T, T)>;
    pub fn intersect_sphere(&self, other: &Sphere<T>) -> bool;
}
```

#### 2.4 长方体类型

**文件**: `crates/rcmg-geometry/src/box3.rs`（新建）

```rust
/// 轴对齐长方体（Box）
pub struct Box3<T = f32> {
    pub min: Point3<T>,
    pub max: Point3<T>,
}

impl<T: Scalar> Box3<T> {
    pub fn new(min: Point3<T>, max: Point3<T>) -> Self;
    pub fn from_center_half_extents(center: Point3<T>, half_extents: Vec3<T>) -> Self;
    pub fn center(&self) -> Point3<T>;
    pub fn size(&self) -> Vec3<T>;
    pub fn volume(&self) -> T;
    pub fn contains_point(&self, p: &Point3<T>) -> bool;
    pub fn intersects(&self, other: &Box3<T>) -> bool;
    pub fn union(&self, other: &Box3<T>) -> Box3<T>;
    pub fn intersection(&self, other: &Box3<T>) -> Option<Box3<T>>;
}
```

#### 2.5 有向包围盒类型

**文件**: `crates/rcmg-geometry/src/obb.rs`（新建）

```rust
/// 有向包围盒（Oriented Bounding Box）
pub struct OBB<T = f32> {
    pub center: Point3<T>,
    pub axes: [Vec3<T>; 3],  // 三个正交轴
    pub extents: Vec3<T>,     // 半长度
}

impl<T: FloatScalar> OBB<T> {
    pub fn new(center: Point3<T>, axes: [Vec3<T>; 3], extents: Vec3<T>) -> Self;
    pub fn from_box_transform(box3: &Box3<T>, transform: &Mat4<T>) -> Self;
    pub fn contains_point(&self, p: &Point3<T>) -> bool;
    pub fn intersects(&self, other: &OBB<T>) -> bool;
    pub fn corners(&self) -> [Point3<T>; 8];
}
```

#### 2.6 二维几何类型

**文件**: `crates/rcmg-geometry/src/line2.rs`（新建）

```rust
/// 二维直线
pub struct Line2<T = f32> {
    pub origin: Point2<T>,
    pub direction: Vec2<T>,
}

impl<T: FloatScalar> Line2<T> {
    pub fn new(origin: Point2<T>, direction: Vec2<T>) -> Self;
    pub fn from_points(p1: Point2<T>, p2: Point2<T>) -> Self;
    pub fn point_at(&self, t: T) -> Point2<T>;
    pub fn distance_to_point(&self, p: &Point2<T>) -> T;
    pub fn intersect(&self, other: &Line2<T>) -> Option<Point2<T>>;
}
```

**文件**: `crates/rcmg-geometry/src/circle2.rs`（新建）

```rust
/// 二维圆
pub struct Circle2<T = f32> {
    pub center: Point2<T>,
    pub radius: T,
}

impl<T: FloatScalar> Circle2<T> {
    pub fn new(center: Point2<T>, radius: T) -> Self;
    pub fn area(&self) -> T;
    pub fn circumference(&self) -> T;
    pub fn contains_point(&self, p: &Point2<T>) -> bool;
    pub fn point_at(&self, angle: T) -> Point2<T>;
    pub fn intersect(&self, other: &Circle2<T>) -> Vec<Point2<T>>;
}
```

**文件**: `crates/rcmg-geometry/src/polygon.rs`（新建）

```rust
/// 二维多边形
pub struct Polygon<T = f32> {
    pub vertices: Vec<Point2<T>>,
}

impl<T: FloatScalar> Polygon<T> {
    pub fn new(vertices: Vec<Point2<T>>) -> Self;
    pub fn vertex_count(&self) -> usize;
    pub fn area(&self) -> T;
    pub fn perimeter(&self) -> T;
    pub fn centroid(&self) -> Point2<T>;
    pub fn is_convex(&self) -> bool;
    pub fn contains_point(&self, p: &Point2<T>) -> bool;
}
```

---

### 阶段 3: 补充二次曲面（P1）

#### 3.1 圆柱体

**文件**: `crates/rcmg-geometry/src/cylinder.rs`（新建）

```rust
/// 圆柱体
pub struct Cylinder<T = f32> {
    pub base_center: Point3<T>,
    pub axis: Vec3<T>,
    pub radius: T,
    pub height: T,
}

impl<T: FloatScalar> Cylinder<T> {
    pub fn new(base_center: Point3<T>, axis: Vec3<T>, radius: T, height: T) -> Self;
    pub fn volume(&self) -> T;
    pub fn surface_area(&self) -> T;
    pub fn contains_point(&self, p: &Point3<T>) -> bool;
    pub fn intersect_ray(&self, ray: &Ray<T>) -> Option<(T, T)>;
}
```

#### 3.2 圆锥体

**文件**: `crates/rcmg-geometry/src/cone.rs`（新建）

```rust
/// 圆锥体
pub struct Cone<T = f32> {
    pub apex: Point3<T>,
    pub axis: Vec3<T>,
    pub base_radius: T,
    pub height: T,
}

impl<T: FloatScalar> Cone<T> {
    pub fn new(apex: Point3<T>, axis: Vec3<T>, base_radius: T, height: T) -> Self;
    pub fn volume(&self) -> T;
    pub fn surface_area(&self) -> T;
    pub fn contains_point(&self, p: &Point3<T>) -> bool;
}
```

#### 3.3 圆环体

**文件**: `crates/rcmg-geometry/src/torus.rs`（新建）

```rust
/// 圆环体
pub struct Torus<T = f32> {
    pub center: Point3<T>,
    pub axis: Vec3<T>,
    pub major_radius: T,  // 大半径（圆心到管中心）
    pub minor_radius: T,  // 小半径（管半径）
}

impl<T: FloatScalar> Torus<T> {
    pub fn new(center: Point3<T>, axis: Vec3<T>, major_radius: T, minor_radius: T) -> Self;
    pub fn volume(&self) -> T;
    pub fn surface_area(&self) -> T;
    pub fn contains_point(&self, p: &Point3<T>) -> bool;
}
```

---

## 实施优先级

### 立即执行（本次任务）

1. ✅ 添加 Vec3 和 Vec2 类型
2. ⚠️ **修复 Point3 运算符重载**（当前）
3. ⚠️ **添加 Point2 类型**（当前）
4. ⚠️ **添加 Segment2/Segment3**（当前）
5. ⚠️ **添加 Triangle**（当前）

### 近期执行（本周）

6. 添加 Sphere
7. 添加 Box3（统一 Box 定义）
8. 添加 OBB
9. 添加 Line2
10. 添加 Circle2
11. 添加 Polygon

### 后续执行（下周）

12. 添加 Cylinder
13. 添加 Cone
14. 添加 Torus
15. 添加 Ellipsoid

---

## 文件组织结构

```
rcmg-geometry/
├── src/
│   ├── lib.rs                  # 模块入口
│   │
│   ├── point.rs                # Point2<T>, Point3<T> ⚠️ 新建
│   ├── segment.rs              # Segment2<T>, Segment3<T> ⚠️ 新建
│   ├── triangle.rs             # Triangle<T> ⚠️ 新建
│   │
│   ├── line2.rs                # Line2<T> ⚠️ 新建
│   ├── circle2.rs              # Circle2<T> ⚠️ 新建
│   ├── polygon.rs              # Polygon<T> ⚠️ 新建
│   │
│   ├── sphere.rs               # Sphere<T> ⚠️ 新建
│   ├── box3.rs                 # Box3<T> ⚠️ 新建
│   ├── obb.rs                  # OBB<T> ⚠️ 新建
│   │
│   ├── cylinder.rs             # Cylinder<T> ⚠️ 新建
│   ├── cone.rs                 # Cone<T> ⚠️ 新建
│   ├── torus.rs                # Torus<T> ⚠️ 新建
│   │
│   ├── axis.rs                 # ✅ 已有
│   ├── direction.rs            # ✅ 已有
│   ├── plane.rs                # ✅ 已有
│   ├── ray.rs                  # ✅ 已有
│   ├── aabb.rs                 # ✅ 已有
│   ├── coordinate_system.rs    # ✅ 已有
│   │
│   ├── primitives.rs           # ✅ 已有（需要更新）
│   ├── distance.rs             # ✅ 已有
│   ├── intersection.rs         # ✅ 已有
│   └── predicates.rs           # ✅ 已有
```

---

## 测试策略

### 单元测试

每个新类型至少包含以下测试：
- 创建和基本属性
- 几何计算（面积、体积、周长等）
- 点包含测试
- 距离计算
- 相交测试

### 集成测试

- 类型转换测试
- 运算符重载测试
- 边界情况测试

---

## 与 OCCT 对应关系

| RCMG | OCCT | 状态 |
|------|------|------|
| `Point2<T>` | `gp_Pnt2d` | ⚠️ 待实现 |
| `Point3<T>` | `gp_Pnt` | ✅ 已有（需修复运算符）|
| `Vec2<T>` | `gp_Vec2d` | ✅ 已实现 |
| `Vec3<T>` | `gp_Vec` | ✅ 已实现 |
| `Direction2<T>` | `gp_Dir2d` | ✅ 已有 |
| `Direction3<T>` | `gp_Dir` | ✅ 已有 |
| `Line2<T>` | `gp_Lin2d` | ⚠️ 待实现 |
| `Line3<T>` | `gp_Lin` | ✅ 已有（primitives）|
| `Circle2<T>` | `gp_Circ2d` | ⚠️ 待实现 |
| `Circle3<T>` | `gp_Circ` | ✅ 已有（primitives）|
| `Plane<T>` | `gp_Pln` | ✅ 已有 |
| `Sphere<T>` | `gp_Sphere` | ⚠️ 待实现 |
| `Cylinder<T>` | `gp_Cylinder` | ⚠️ 待实现 |
| `Cone<T>` | `gp_Cone` | ⚠️ 待实现 |
| `Torus<T>` | `gp_Torus` | ⚠️ 待实现 |
| `Axis<T>` | `gp_Ax1` | ✅ 已有 |
| `Axis2<T>` | `gp_Ax2d` | ✅ 已有 |
| `CoordinateSystem<T>` | `gp_Ax2`/`gp_Ax3` | ✅ 已有 |

---

**创建人**: Claude Opus 4.7  
**下一步**: 修复 Point3 运算符重载，添加 Point2 类型
