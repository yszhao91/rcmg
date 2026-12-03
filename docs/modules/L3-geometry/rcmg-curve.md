# rcmg-curve 模块规格

> 层级：L3 - 几何描述层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供参数曲线的表示、求值、微分、拟合，支持 Bezier、B-Spline、NURBS 等曲线类型。

### 要实现的功能

#### 2.1 Bezier 曲线 [P0]
```rust
pub struct BezierCurve<T: Scalar> {
    pub control_points: Vec<Point3<T>>,
    pub degree: usize,
}

impl<T: Scalar> BezierCurve<T> {
    pub fn new(control_points: Vec<Point3<T>>) -> Self;
    pub fn evaluate(&self, t: T) -> Point3<T>;
    pub fn derivative(&self, t: T, order: usize) -> Vector3<T>;
    pub fn tangent(&self, t: T) -> Vector3<T>;
    pub fn normal(&self, t: T) -> Vector3<T>;
    pub fn binormal(&self, t: T) -> Vector3<T>;
    pub fn curvature(&self, t: T) -> T;
    pub fn split(&self, t: T) -> (BezierCurve<T>, BezierCurve<T>);
    pub fn elevate_degree(&self) -> BezierCurve<T>;
}
```

#### 2.2 B-Spline 曲线 [P0]
```rust
pub struct BSplineCurve<T: Scalar> {
    pub control_points: Vec<Point3<T>>,
    pub knots: Vec<T>,
    pub degree: usize,
}

impl<T: Scalar> BSplineCurve<T> {
    pub fn new(control_points: Vec<Point3<T>>, knots: Vec<T>, degree: usize) -> Self;
    pub fn uniform(control_points: Vec<Point3<T>>, degree: usize) -> Self;
    pub fn evaluate(&self, t: T) -> Point3<T>;
    pub fn derivative(&self, t: T, order: usize) -> Vector3<T>;
    pub fn insert_knot(&mut self, t: T);
    pub fn refine(&mut self, knots: &[T]);
}
```

#### 2.3 NURBS 曲线 [P0]
```rust
pub struct NurbsCurve<T: Scalar> {
    pub control_points: Vec<Point3<T>>,
    pub weights: Vec<T>,
    pub knots: Vec<T>,
    pub degree: usize,
}

impl<T: Scalar> NurbsCurve<T> {
    pub fn new(control_points: Vec<Point3<T>>, weights: Vec<T>, knots: Vec<T>, degree: usize) -> Self;
    pub fn evaluate(&self, t: T) -> Point3<T>;
    pub fn derivative(&self, t: T, order: usize) -> Vector3<T>;
    pub fn to_bspline(&self) -> BSplineCurve<T>;
}
```

#### 2.4 圆弧 [P0]

```rust
// src/arc.rs

/// 2D 圆弧
///
/// # 参考
/// - OCCT: `GC_MakeArcOfCircle`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc2<T = f64> {
    pub circle: Circle2<T>,
    pub start_angle: T,
    pub end_angle: T,
}

impl<T: Float> Arc2<T> {
    pub fn new(circle: Circle2<T>, start_angle: T, end_angle: T) -> Self;
    pub fn from_three_points(p1: Point2<T>, p2: Point2<T>, p3: Point2<T>) -> Self;
    pub fn from_center_start_end(center: Point2<T>, start: Point2<T>, end: Point2<T>) -> Self;
    pub fn start_point(&self) -> Point2<T>;
    pub fn end_point(&self) -> Point2<T>;
    pub fn midpoint(&self) -> Point2<T>;
    pub fn length(&self) -> T;
    pub fn evaluate(&self, t: T) -> Point2<T>;
    pub fn tangent(&self, t: T) -> Direction2<T>;
}

/// 3D 圆弧
///
/// # 参考
/// - OCCT: `GC_MakeArcOfCircle`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arc3<T = f64> {
    pub circle: Circle3<T>,
    pub start_angle: T,
    pub end_angle: T,
}

impl<T: Float> Arc3<T> {
    pub fn new(circle: Circle3<T>, start_angle: T, end_angle: T) -> Self;
    pub fn from_three_points(p1: Point3<T>, p2: Point3<T>, p3: Point3<T>) -> Self;
    pub fn start_point(&self) -> Point3<T>;
    pub fn end_point(&self) -> Point3<T>;
    pub fn midpoint(&self) -> Point3<T>;
    pub fn length(&self) -> T;
    pub fn evaluate(&self, t: T) -> Point3<T>;
    pub fn tangent(&self, t: T) -> Direction3<T>;
}
```

#### 2.5 圆锥曲线 [P1]

```rust
// src/conic.rs

/// 2D 椭圆
///
/// # 参考
/// - OCCT: `gp_Elips2d`
/// - CGAL: `Conic_2<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipse2<T = f64> {
    pub center: Point2<T>,
    pub major_axis: Direction2<T>,
    pub major_radius: T,
    pub minor_radius: T,
}

impl<T: Float> Ellipse2<T> {
    pub fn new(center: Point2<T>, major_axis: Direction2<T>, major_radius: T, minor_radius: T) -> Self;
    pub fn from_foci(f1: Point2<T>, f2: Point2<T>, sum_distances: T) -> Self;
    pub fn area(&self) -> T;
    pub fn perimeter(&self) -> T;
    pub fn eccentricity(&self) -> T;
    pub fn evaluate(&self, t: T) -> Point2<T>;
    pub fn tangent(&self, t: T) -> Direction2<T>;
}

/// 3D 椭圆
///
/// # 参考
/// - OCCT: `gp_Elips`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ellipse3<T = f64> {
    pub center: Point3<T>,
    pub normal: Direction3<T>,
    pub major_axis: Direction3<T>,
    pub major_radius: T,
    pub minor_radius: T,
}

impl<T: Float> Ellipse3<T> {
    pub fn new(center: Point3<T>, normal: Direction3<T>, major_axis: Direction3<T>, major_radius: T, minor_radius: T) -> Self;
    pub fn from_coordinate_system(cs: CoordinateSystem<T>, major_radius: T, minor_radius: T) -> Self;
    pub fn area(&self) -> T;
    pub fn perimeter(&self) -> T;
    pub fn evaluate(&self, t: T) -> Point3<T>;
    pub fn tangent(&self, t: T) -> Direction3<T>;
}

/// 2D 抛物线
///
/// # 参考
/// - OCCT: `gp_Parab2d`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parabola2<T = f64> {
    pub focus: Point2<T>,
    pub directrix: Line2<T>,
    pub axis: Axis2<T>,
}

impl<T: Float> Parabola2<T> {
    pub fn new(focus: Point2<T>, directrix: Line2<T>) -> Self;
    pub fn from_axis_focal_length(axis: Axis2<T>, focal_length: T) -> Self;
    pub fn evaluate(&self, t: T) -> Point2<T>;
    pub fn tangent(&self, t: T) -> Direction2<T>;
    pub fn focal_length(&self) -> T;
}

/// 3D 抛物线
///
/// # 参考
/// - OCCT: `gp_Parab`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Parabola<T = f64> {
    pub axis: Axis<T>,
    pub focal_length: T,
}

impl<T: Float> Parabola<T> {
    pub fn new(axis: Axis<T>, focal_length: T) -> Self;
    pub fn evaluate(&self, t: T) -> Point3<T>;
    pub fn tangent(&self, t: T) -> Direction3<T>;
}

/// 2D 双曲线
///
/// # 参考
/// - OCCT: `gp_Hypr2d`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hyperbola2<T = f64> {
    pub center: Point2<T>,
    pub major_axis: Direction2<T>,
    pub major_radius: T,
    pub minor_radius: T,
}

impl<T: Float> Hyperbola2<T> {
    pub fn new(center: Point2<T>, major_axis: Direction2<T>, major_radius: T, minor_radius: T) -> Self;
    pub fn from_foci(f1: Point2<T>, f2: Point2<T>, difference_distances: T) -> Self;
    pub fn eccentricity(&self) -> T;
    pub fn evaluate(&self, t: T) -> Point2<T>;
    pub fn tangent(&self, t: T) -> Direction2<T>;
}

/// 3D 双曲线
///
/// # 参考
/// - OCCT: `gp_Hypr`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hyperbola<T = f64> {
    pub center: Point3<T>,
    pub axis: Axis<T>,
    pub major_radius: T,
    pub minor_radius: T,
}

impl<T: Float> Hyperbola<T> {
    pub fn new(center: Point3<T>, axis: Axis<T>, major_radius: T, minor_radius: T) -> Self;
    pub fn evaluate(&self, t: T) -> Point3<T>;
    pub fn tangent(&self, t: T) -> Direction3<T>;
}
```

#### 2.6 裁剪曲线 [P1]

```rust
// src/trimmed.rs

/// 裁剪曲线
///
/// 将任意曲线限制在参数区间 [u_min, u_max] 内
///
/// # 参考
/// - OCCT: `Geom_TrimmedCurve`
#[derive(Debug, Clone)]
pub struct TrimmedCurve<T = f64> {
    pub base_curve: Box<dyn Curve<T>>,
    pub u_min: T,
    pub u_max: T,
}

impl<T: Float> TrimmedCurve<T> {
    pub fn new(base_curve: Box<dyn Curve<T>>, u_min: T, u_max: T) -> Self;
    pub fn trim(curve: Box<dyn Curve<T>>, u_min: T, u_max: T) -> Self;
    pub fn basis_curve(&self) -> &dyn Curve<T>;
    pub fn parameter_range(&self) -> (T, T);
}

impl<T: Float> Curve<T> for TrimmedCurve<T> {
    fn evaluate(&self, t: T) -> Point3<T>;
    fn derivative(&self, t: T, order: usize) -> Vec3<T>;
    fn tangent(&self, t: T) -> Direction3<T>;
}
```

#### 2.7 偏移曲线 [P1]

```rust
// src/offset.rs

/// 偏移曲线
///
/// 将曲线沿法向偏移指定距离
///
/// # 参考
/// - OCCT: `Geom_OffsetCurve`
#[derive(Debug, Clone)]
pub struct OffsetCurve<T = f64> {
    pub base_curve: Box<dyn Curve<T>>,
    pub offset_distance: T,
    pub offset_direction: Direction3<T>,
}

impl<T: Float> OffsetCurve<T> {
    pub fn new(base_curve: Box<dyn Curve<T>>, offset_distance: T) -> Self;
    pub fn with_direction(base_curve: Box<dyn Curve<T>>, offset_distance: T, direction: Direction3<T>) -> Self;
    pub fn basis_curve(&self) -> &dyn Curve<T>;
}

impl<T: Float> Curve<T> for OffsetCurve<T> {
    fn evaluate(&self, t: T) -> Point3<T>;
    fn derivative(&self, t: T, order: usize) -> Vec3<T>;
    fn tangent(&self, t: T) -> Direction3<T>;
}
```

#### 2.8 复合曲线 [P1]

```rust
// src/composite.rs

/// 复合曲线
///
/// 由多条曲线首尾相连组成的连续曲线
///
/// # 参考
/// - OCCT: `GeomConvert_CompCurveToBSplineCurve`
#[derive(Debug, Clone)]
pub struct CompositeCurve<T = f64> {
    pub segments: Vec<Box<dyn Curve<T>>>,
    pub continuity: Continuity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Continuity {
    C0, // 位置连续
    C1, // 切向连续
    C2, // 曲率连续
    G1, // 几何切向连续
    G2, // 几何曲率连续
}

impl<T: Float> CompositeCurve<T> {
    pub fn new(segments: Vec<Box<dyn Curve<T>>>, continuity: Continuity) -> Result<Self, CurveError>;
    pub fn add_segment(&mut self, segment: Box<dyn Curve<T>>) -> Result<(), CurveError>;
    pub fn segment_count(&self) -> usize;
    pub fn segment(&self, index: usize) -> &dyn Curve<T>;
    pub fn check_continuity(&self) -> bool;
}

impl<T: Float> Curve<T> for CompositeCurve<T> {
    fn evaluate(&self, t: T) -> Point3<T>;
    fn derivative(&self, t: T, order: usize) -> Vec3<T>;
    fn tangent(&self, t: T) -> Direction3<T>;
}
```

#### 2.9 曲线拟合 [P1]
```rust
pub fn fit_bezier<T: Scalar>(points: &[Point3<T>], degree: usize) -> BezierCurve<T>;
pub fn fit_bspline<T: Scalar>(points: &[Point3<T>], degree: usize, num_control_points: usize) -> BSplineCurve<T>;
pub fn interpolate_cubic<T: Scalar>(points: &[Point3<T>]) -> BSplineCurve<T>;
```

#### 2.10 曲线分析 [P1]
```rust
pub fn arc_length<T: Scalar>(curve: &dyn Curve<T>, t0: T, t1: T) -> T;
pub fn reparametrize_by_arc_length<T: Scalar>(curve: &dyn Curve<T>) -> impl Curve<T>;
pub fn find_closest_point<T: Scalar>(curve: &dyn Curve<T>, p: &Point3<T>) -> T;
```

### 拥有的能力
- Bezier 曲线：求值、微分、分割、升阶 [P0]
- B-Spline 曲线：求值、微分、节点插入、细化 [P0]
- NURBS 曲线：有理曲线，支持精确圆弧 [P0]
- 圆弧：2D/3D 圆弧，精确表示 [P0]
- 圆锥曲线：椭圆、抛物线、双曲线 [P1]
- 裁剪曲线：参数域裁剪 [P1]
- 偏移曲线：法向偏移 [P1]
- 复合曲线：多段曲线连接 [P1]
- 曲线拟合：从点集拟合曲线 [P1]
- 曲线分析：弧长、曲率、最近点 [P1]

### 边界

**做什么**：
- 实现参数曲线
- 提供曲线求值和微分
- 支持曲线拟合和分析

**不做什么**：
- 不实现曲面（由 rcmg-surface 实现）
- 不处理曲线布尔运算（由 rcmg-algo 实现）
- 不实现曲线渲染（由上层实现）

**依赖**：
- rcmg-core（向量、点）
- rcmg-geometry（基础几何）
- rcmg-linalg（线性代数）
- rcmg-calculus（数值微分）

**被依赖**：
- rcmg-surface（曲面）
- rcmg-cad（CAD 建模）
- rcmg-game（游戏路径）

### 文件结构

```
rcmg-curve/
├── Cargo.toml
├── src/
│   ├── lib.rs                  # 模块入口
│   ├── traits.rs               # 曲线 trait 定义
│   ├── bezier.rs               # Bezier 曲线 [P0]
│   ├── bspline.rs              # B-Spline 曲线 [P0]
│   ├── nurbs.rs                # NURBS 曲线 [P0]
│   ├── arc.rs                  # 圆弧 [P0]
│   ├── conic.rs                # 圆锥曲线 [P1]
│   │   ├── ellipse.rs          # 椭圆
│   │   ├── parabola.rs         # 抛物线
│   │   └── hyperbola.rs        # 双曲线
│   ├── trimmed.rs              # 裁剪曲线 [P1]
│   ├── offset.rs               # 偏移曲线 [P1]
│   ├── composite.rs            # 复合曲线 [P1]
│   ├── fit.rs                  # 曲线拟合 [P1]
│   └── analysis.rs             # 曲线分析 [P1]
├── tests/
│   ├── bezier_test.rs
│   ├── bspline_test.rs
│   ├── nurbs_test.rs
│   ├── arc_test.rs
│   ├── conic_test.rs
│   └── curve_test.rs
└── benches/
    └── curve_bench.rs
```

### 参考资料

- [OCCT Geom Package](https://dev.opencascade.org/doc/refman/html/package_geom.html) - 几何曲线
- [The NURBS Book](https://www.springer.com/gp/book/9783642973857) - NURBS 理论
- [OCCT gp_ 包分析](../../OCCT_GP_COMPARISON.md) - 圆锥曲线参考


