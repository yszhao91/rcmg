# rcmg-surface 模块规格

> 层级：L3 - 几何描述层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供参数曲面的表示、求值、微分、拟合，支持 Bezier、B-Spline、NURBS 曲面，以及细分曲面。

### 要实现的功能

#### 3.1 Bezier 曲面 [P1]
```rust
pub struct BezierSurface<T: Scalar> {
    pub control_points: Vec<Vec<Point3<T>>>,
    pub degree_u: usize,
    pub degree_v: usize,
}

impl<T: Scalar> BezierSurface<T> {
    pub fn new(control_points: Vec<Vec<Point3<T>>>) -> Self;
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn derivative(&self, u: T, v: T, order_u: usize, order_v: usize) -> Vector3<T>;
    pub fn normal(&self, u: T, v: T) -> Vector3<T>;
    pub fn split_u(&self, u: T) -> (BezierSurface<T>, BezierSurface<T>);
    pub fn split_v(&self, v: T) -> (BezierSurface<T>, BezierSurface<T>);
}
```

#### 3.2 B-Spline 曲面 [P0]

```rust
// src/bspline.rs

pub struct BSplineSurface<T: Scalar> {
    pub control_points: Vec<Vec<Point3<T>>>,
    pub knots_u: Vec<T>,
    pub knots_v: Vec<T>,
    pub degree_u: usize,
    pub degree_v: usize,
}

impl<T: Scalar> BSplineSurface<T> {
    pub fn new(control_points: Vec<Vec<Point3<T>>>, knots_u: Vec<T>, knots_v: Vec<T>, degree_u: usize, degree_v: usize) -> Self;
    pub fn uniform(control_points: Vec<Vec<Point3<T>>>, degree_u: usize, degree_v: usize) -> Self;
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn derivative(&self, u: T, v: T, order_u: usize, order_v: usize) -> Vector3<T>;
    pub fn normal(&self, u: T, v: T) -> Vector3<T>;
    pub fn insert_knot_u(&mut self, u: T);
    pub fn insert_knot_v(&mut self, v: T);
}
```

#### 3.3 NURBS 曲面 [P0]

```rust
// src/nurbs.rs

pub struct NurbsSurface<T: Scalar> {
    pub control_points: Vec<Vec<Point3<T>>>,
    pub weights: Vec<Vec<T>>,
    pub knots_u: Vec<T>,
    pub knots_v: Vec<T>,
    pub degree_u: usize,
    pub degree_v: usize,
}

impl<T: Scalar> NurbsSurface<T> {
    pub fn new(control_points: Vec<Vec<Point3<T>>>, weights: Vec<Vec<T>>, knots_u: Vec<T>, knots_v: Vec<T>, degree_u: usize, degree_v: usize) -> Self;
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn derivative(&self, u: T, v: T, order_u: usize, order_v: usize) -> Vector3<T>;
    pub fn normal(&self, u: T, v: T) -> Vector3<T>;
}
```

#### 3.4 解析曲面 [P1]

```rust
// src/elementary.rs

/// 圆柱面
///
/// # 参考
/// - OCCT: `gp_Cylinder`, `Geom_CylindricalSurface`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cylinder<T = f64> {
    pub axis: Axis<T>,
    pub radius: T,
}

impl<T: Float> Cylinder<T> {
    pub fn new(axis: Axis<T>, radius: T) -> Self;
    pub fn from_coordinate_system(cs: CoordinateSystem<T>, radius: T) -> Self;
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn normal(&self, u: T, v: T) -> Direction3<T>;
    pub fn derivative_u(&self, u: T, v: T) -> Vec3<T>;
    pub fn derivative_v(&self, u: T, v: T) -> Vec3<T>;
}

/// 圆锥面
///
/// # 参考
/// - OCCT: `gp_Cone`, `Geom_ConicalSurface`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cone<T = f64> {
    pub apex: Point3<T>,
    pub axis: Direction3<T>,
    pub semi_angle: T,
    pub reference_radius: T,
}

impl<T: Float> Cone<T> {
    pub fn new(apex: Point3<T>, axis: Direction3<T>, semi_angle: T) -> Self;
    pub fn with_reference_radius(apex: Point3<T>, axis: Direction3<T>, semi_angle: T, reference_radius: T) -> Self;
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn normal(&self, u: T, v: T) -> Direction3<T>;
}

/// 球面
///
/// # 参考
/// - OCCT: `gp_Sphere`, `Geom_SphericalSurface`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sphere<T = f64> {
    pub center: Point3<T>,
    pub radius: T,
}

impl<T: Float> Sphere<T> {
    pub fn new(center: Point3<T>, radius: T) -> Self;
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn normal(&self, u: T, v: T) -> Direction3<T>;
    pub fn area(&self) -> T;
    pub fn volume(&self) -> T;
}

/// 环面
///
/// # 参考
/// - OCCT: `gp_Torus`, `Geom_ToroidalSurface`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Torus<T = f64> {
    pub center: Point3<T>,
    pub axis: Direction3<T>,
    pub major_radius: T,
    pub minor_radius: T,
}

impl<T: Float> Torus<T> {
    pub fn new(center: Point3<T>, axis: Direction3<T>, major_radius: T, minor_radius: T) -> Self;
    pub fn from_coordinate_system(cs: CoordinateSystem<T>, major_radius: T, minor_radius: T) -> Self;
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn normal(&self, u: T, v: T) -> Direction3<T>;
    pub fn area(&self) -> T;
    pub fn volume(&self) -> T;
}
```

#### 3.5 拉伸曲面 [P1]

```rust
// src/extrusion.rs

/// 拉伸曲面
///
/// 将曲线沿方向拉伸形成的曲面
///
/// # 参考
/// - OCCT: `Geom_SurfaceOfLinearExtrusion`
#[derive(Debug, Clone)]
pub struct ExtrusionSurface<T = f64> {
    pub profile: Box<dyn Curve<T>>,
    pub direction: Direction3<T>,
}

impl<T: Float> ExtrusionSurface<T> {
    pub fn new(profile: Box<dyn Curve<T>>, direction: Direction3<T>) -> Self;
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn normal(&self, u: T, v: T) -> Direction3<T>;
}

impl<T: Float> Surface<T> for ExtrusionSurface<T> {
    fn evaluate(&self, u: T, v: T) -> Point3<T>;
    fn derivative(&self, u: T, v: T, order_u: usize, order_v: usize) -> Vec3<T>;
    fn normal(&self, u: T, v: T) -> Direction3<T>;
}
```

#### 3.6 旋转曲面 [P1]

```rust
// src/revolution.rs

/// 旋转曲面
///
/// 将曲线绕轴旋转形成的曲面
///
/// # 参考
/// - OCCT: `Geom_SurfaceOfRevolution`
#[derive(Debug, Clone)]
pub struct RevolutionSurface<T = f64> {
    pub profile: Box<dyn Curve<T>>,
    pub axis: Axis<T>,
}

impl<T: Float> RevolutionSurface<T> {
    pub fn new(profile: Box<dyn Curve<T>>, axis: Axis<T>) -> Self;
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn normal(&self, u: T, v: T) -> Direction3<T>;
}

impl<T: Float> Surface<T> for RevolutionSurface<T> {
    fn evaluate(&self, u: T, v: T) -> Point3<T>;
    fn derivative(&self, u: T, v: T, order_u: usize, order_v: usize) -> Vec3<T>;
    fn normal(&self, u: T, v: T) -> Direction3<T>;
}
```

#### 3.7 直纹面 [P1]

```rust
// src/ruled.rs

/// 直纹面
///
/// 由两条曲线之间的直线段形成的曲面
///
/// # 参考
/// - OCCT: `Geom_RuledSurface`
#[derive(Debug, Clone)]
pub struct RuledSurface<T = f64> {
    pub curve1: Box<dyn Curve<T>>,
    pub curve2: Box<dyn Curve<T>>,
}

impl<T: Float> RuledSurface<T> {
    pub fn new(curve1: Box<dyn Curve<T>>, curve2: Box<dyn Curve<T>>) -> Self;
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn normal(&self, u: T, v: T) -> Direction3<T>;
}

impl<T: Float> Surface<T> for RuledSurface<T> {
    fn evaluate(&self, u: T, v: T) -> Point3<T>;
    fn derivative(&self, u: T, v: T, order_u: usize, order_v: usize) -> Vec3<T>;
    fn normal(&self, u: T, v: T) -> Direction3<T>;
}
```

#### 3.8 偏移曲面 [P1]

```rust
// src/offset.rs

/// 偏移曲面
///
/// 将曲面沿法向偏移指定距离
///
/// # 参考
/// - OCCT: `Geom_OffsetSurface`
#[derive(Debug, Clone)]
pub struct OffsetSurface<T = f64> {
    pub base_surface: Box<dyn Surface<T>>,
    pub offset_distance: T,
}

impl<T: Float> OffsetSurface<T> {
    pub fn new(base_surface: Box<dyn Surface<T>>, offset_distance: T) -> Self;
    pub fn basis_surface(&self) -> &dyn Surface<T>;
}

impl<T: Float> Surface<T> for OffsetSurface<T> {
    fn evaluate(&self, u: T, v: T) -> Point3<T>;
    fn derivative(&self, u: T, v: T, order_u: usize, order_v: usize) -> Vec3<T>;
    fn normal(&self, u: T, v: T) -> Direction3<T>;
}
```

#### 3.9 裁剪曲面 [P1]

```rust
// src/trimmed.rs

/// 裁剪曲面
///
/// 将曲面限制在参数域内
///
/// # 参考
/// - OCCT: `Geom_RectangularTrimmedSurface`
#[derive(Debug, Clone)]
pub struct TrimmedSurface<T = f64> {
    pub base_surface: Box<dyn Surface<T>>,
    pub u_min: T,
    pub u_max: T,
    pub v_min: T,
    pub v_max: T,
}

impl<T: Float> TrimmedSurface<T> {
    pub fn new(base_surface: Box<dyn Surface<T>>, u_min: T, u_max: T, v_min: T, v_max: T) -> Self;
    pub fn basis_surface(&self) -> &dyn Surface<T>;
    pub fn parameter_range(&self) -> ((T, T), (T, T));
}

impl<T: Float> Surface<T> for TrimmedSurface<T> {
    fn evaluate(&self, u: T, v: T) -> Point3<T>;
    fn derivative(&self, u: T, v: T, order_u: usize, order_v: usize) -> Vec3<T>;
    fn normal(&self, u: T, v: T) -> Direction3<T>;
}
```

#### 3.10 细分曲面 [P2]

```rust
// src/subdivision.rs

pub enum SubdivisionScheme {
    CatmullClark,
    Loop,
    Butterfly,
    Doo_Sabin,
}

pub struct SubdivisionSurface<T: Scalar> {
    pub control_mesh: PolyMesh<T>,
    pub scheme: SubdivisionScheme,
    pub level: usize,
}

impl<T: Scalar> SubdivisionSurface<T> {
    pub fn new(control_mesh: PolyMesh<T>, scheme: SubdivisionScheme) -> Self;
    pub fn subdivide(&mut self);
    pub fn evaluate(&self, u: T, v: T) -> Point3<T>;
    pub fn to_mesh(&self, resolution: usize) -> TriMesh<T>;
}
```

### 拥有的能力
- Bezier 曲面：双参数曲面求值 [P1]
- B-Spline 曲面：灵活的曲面表示 [P0]
- NURBS 曲面：有理曲面，精确表示 [P0]
- 解析曲面：圆柱、圆锥、球、环面 [P1]
- 拉伸曲面：曲线拉伸 [P1]
- 旋转曲面：曲线旋转 [P1]
- 直纹面：双曲线插值 [P1]
- 偏移曲面：法向偏移 [P1]
- 裁剪曲面：参数域裁剪 [P1]
- 细分曲面：Catmull-Clark、Loop、Butterfly [P2]
- 曲面分析：曲率、最近点、面积 [P1]

### 边界

**做什么**：
- 实现参数曲面
- 提供曲面求值和微分
- 支持细分曲面

**不做什么**：
- 不实现隐式曲面（可能在未来扩展）
- 不处理曲面布尔运算（由 rcmg-algo 实现）
- 不实现曲面渲染（由上层实现）

**依赖**：
- rcmg-core（向量、点）
- rcmg-geometry（基础几何）
- rcmg-curve（曲线）
- rcmg-mesh（网格）

**被依赖**：
- rcmg-cad（CAD 建模）
- rcmg-bim（BIM 建模）

### 文件结构

```
rcmg-surface/
├── Cargo.toml
├── src/
│   ├── lib.rs                  # 模块入口
│   ├── traits.rs               # 曲面 trait 定义
│   ├── bezier.rs               # Bezier 曲面 [P1]
│   ├── bspline.rs              # B-Spline 曲面 [P0]
│   ├── nurbs.rs                # NURBS 曲面 [P0]
│   ├── elementary.rs           # 解析曲面 [P1]
│   │   ├── cylinder.rs         # 圆柱面
│   │   ├── cone.rs             # 圆锥面
│   │   ├── sphere.rs           # 球面
│   │   └── torus.rs            # 环面
│   ├── extrusion.rs            # 拉伸曲面 [P1]
│   ├── revolution.rs           # 旋转曲面 [P1]
│   ├── ruled.rs                # 直纹面 [P1]
│   ├── offset.rs               # 偏移曲面 [P1]
│   ├── trimmed.rs              # 裁剪曲面 [P1]
│   ├── subdivision.rs          # 细分曲面 [P2]
│   └── analysis.rs             # 曲面分析 [P1]
├── tests/
│   ├── bezier_test.rs
│   ├── bspline_test.rs
│   ├── nurbs_test.rs
│   ├── elementary_test.rs
│   └── surface_test.rs
└── benches/
    └── surface_bench.rs
```

### 参考资料

- [OCCT Geom Package](https://dev.opencascade.org/doc/refman/html/package_geom.html) - 几何曲面
- [The NURBS Book](https://www.springer.com/gp/book/9783642973857) - NURBS 理论
- [OCCT gp_ 包分析](../../OCCT_GP_COMPARISON.md) - 解析曲面参考


