# rcmg-geometry 模块规格

> 层级：L3 - 几何描述层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供基础几何图元和变换，包括点、线、面、体的表示和操作，支持 2D/3D 几何计算。

### 要实现的功能

#### 1.1 点类型 [P0]

```rust
// src/primitive/point.rs

/// 2D 点
///
/// # 参考
/// - OCCT: `gp_Pnt2d`
/// - CGAL: `Point_2<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point2<T = f64> {
    pub x: T,
    pub y: T,
}

impl<T: Scalar> Point2<T> {
    pub fn new(x: T, y: T) -> Self;
    pub fn origin() -> Self;
    pub fn from_vec(v: Vec2<T>) -> Self;
    pub fn to_vec(&self) -> Vec2<T>;
    pub fn distance_to(&self, other: &Point2<T>) -> T;
    pub fn distance_squared_to(&self, other: &Point2<T>) -> T;
    pub fn midpoint(&self, other: &Point2<T>) -> Point2<T>;
    pub fn lerp(&self, other: &Point2<T>, t: T) -> Point2<T>;
    pub fn translate(&self, v: Vec2<T>) -> Point2<T>;
}

/// 3D 点
///
/// # 参考
/// - OCCT: `gp_Pnt`
/// - CGAL: `Point_3<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point3<T = f64> {
    pub x: T,
    pub y: T,
    pub z: T,
}

impl<T: Scalar> Point3<T> {
    pub fn new(x: T, y: T, z: T) -> Self;
    pub fn origin() -> Self;
    pub fn from_vec(v: Vec3<T>) -> Self;
    pub fn to_vec(&self) -> Vec3<T>;
    pub fn distance_to(&self, other: &Point3<T>) -> T;
    pub fn distance_squared_to(&self, other: &Point3<T>) -> T;
    pub fn midpoint(&self, other: &Point3<T>) -> Point3<T>;
    pub fn lerp(&self, other: &Point3<T>, t: T) -> Point3<T>;
    pub fn translate(&self, v: Vec3<T>) -> Point3<T>;
    pub fn barycentric(p1: &Point3<T>, p2: &Point3<T>, p3: &Point3<T>, p: &Point3<T>) -> (T, T, T);
}
```

#### 1.2 方向类型 [P0]

```rust
// src/primitive/direction.rs

/// 2D 单位方向向量
///
/// 保证始终归一化，提供类型安全的方向表示
///
/// # 参考
/// - OCCT: `gp_Dir2d`
/// - CGAL: `Direction_2<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Direction2<T = f64> {
    inner: Vec2<T>, // 保证归一化
}

impl<T: Float> Direction2<T> {
    /// 从分量创建方向（自动归一化）
    pub fn new(x: T, y: T) -> Self;
    
    /// 从向量创建方向（自动归一化）
    pub fn from_vec(v: Vec2<T>) -> Self;
    
    /// 尝试从向量创建方向（零向量返回 None）
    pub fn try_from_vec(v: Vec2<T>) -> Option<Self>;
    
    /// X 轴正方向
    pub fn x_axis() -> Self;
    
    /// Y 轴正方向
    pub fn y_axis() -> Self;
    
    /// 获取内部向量
    pub fn as_vec(&self) -> Vec2<T>;
    
    /// 点积
    pub fn dot(&self, other: &Self) -> T;
    
    /// 叉积（2D 返回标量）
    pub fn cross(&self, other: &Self) -> T;
    
    /// 计算夹角
    pub fn angle(&self, other: &Self) -> T;
    
    /// 判断是否平行
    pub fn is_parallel(&self, other: &Self, tolerance: T) -> bool;
    
    /// 判断是否垂直
    pub fn is_perpendicular(&self, other: &Self, tolerance: T) -> bool;
    
    /// 旋转方向
    pub fn rotate(&self, angle: T) -> Self;
    
    /// 反向
    pub fn reverse(&self) -> Self;
}

/// 3D 单位方向向量
///
/// # 参考
/// - OCCT: `gp_Dir`
/// - CGAL: `Direction_3<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Direction3<T = f64> {
    inner: Vec3<T>, // 保证归一化
}

impl<T: Float> Direction3<T> {
    pub fn new(x: T, y: T, z: T) -> Self;
    pub fn from_vec(v: Vec3<T>) -> Self;
    pub fn try_from_vec(v: Vec3<T>) -> Option<Self>;
    pub fn x_axis() -> Self;
    pub fn y_axis() -> Self;
    pub fn z_axis() -> Self;
    pub fn as_vec(&self) -> Vec3<T>;
    pub fn dot(&self, other: &Self) -> T;
    pub fn cross(&self, other: &Self) -> Self;
    pub fn angle(&self, other: &Self) -> T;
    pub fn is_parallel(&self, other: &Self, tolerance: T) -> bool;
    pub fn is_perpendicular(&self, other: &Self, tolerance: T) -> bool;
    pub fn rotate_axis(&self, axis: &Self, angle: T) -> Self;
    pub fn reverse(&self) -> Self;
}
```

#### 1.3 轴类型 [P0]

```rust
// src/primitive/axis.rs

/// 2D 轴（点 + 方向）
///
/// # 参考
/// - OCCT: `gp_Ax2d`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis2<T = f64> {
    pub origin: Point2<T>,
    pub direction: Direction2<T>,
}

impl<T: Float> Axis2<T> {
    pub fn new(origin: Point2<T>, direction: Direction2<T>) -> Self;
    pub fn from_points(p1: Point2<T>, p2: Point2<T>) -> Self;
    pub fn x_axis() -> Self;
    pub fn y_axis() -> Self;
    pub fn point_at(&self, t: T) -> Point2<T>;
    pub fn reverse(&self) -> Self;
    pub fn angle(&self, other: &Self) -> T;
}

/// 3D 轴（点 + 方向）
///
/// 用于定义旋转轴、拉伸方向等
///
/// # 参考
/// - OCCT: `gp_Ax1`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Axis<T = f64> {
    pub origin: Point3<T>,
    pub direction: Direction3<T>,
}

impl<T: Float> Axis<T> {
    pub fn new(origin: Point3<T>, direction: Direction3<T>) -> Self;
    pub fn from_points(p1: Point3<T>, p2: Point3<T>) -> Self;
    pub fn x_axis() -> Self;
    pub fn y_axis() -> Self;
    pub fn z_axis() -> Self;
    pub fn point_at(&self, t: T) -> Point3<T>;
    pub fn reverse(&self) -> Self;
    pub fn angle(&self, other: &Self) -> T;
    pub fn mirror_point(&self, p: &Point3<T>) -> Point3<T>;
    pub fn rotate_point(&self, p: &Point3<T>, angle: T) -> Point3<T>;
}
```

#### 1.4 坐标系类型 [P0]

```rust
// src/primitive/coordinate_system.rs

/// 2D 坐标系（原点 + X轴 + Y轴）
///
/// # 参考
/// - OCCT: `gp_Ax2d`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoordinateSystem2<T = f64> {
    pub origin: Point2<T>,
    pub x_axis: Direction2<T>,
    pub y_axis: Direction2<T>,
}

impl<T: Float> CoordinateSystem2<T> {
    pub fn new(origin: Point2<T>, x_axis: Direction2<T>) -> Self;
    pub fn from_axes(origin: Point2<T>, x_axis: Direction2<T>, y_axis: Direction2<T>) -> Self;
    pub fn identity() -> Self;
    pub fn to_transform(&self) -> Transform2<T>;
    pub fn from_transform(t: &Transform2<T>) -> Self;
    pub fn transform_point(&self, p: &Point2<T>) -> Point2<T>;
    pub fn transform_vector(&self, v: &Vec2<T>) -> Vec2<T>;
}

/// 3D 坐标系（原点 + X轴 + Y轴 + Z轴）
///
/// 用于定义局部坐标系、工作平面等
///
/// # 参考
/// - OCCT: `gp_Ax2`, `gp_Ax3`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CoordinateSystem<T = f64> {
    pub origin: Point3<T>,
    pub x_axis: Direction3<T>,
    pub y_axis: Direction3<T>,
    pub z_axis: Direction3<T>,
}

impl<T: Float> CoordinateSystem<T> {
    /// 从原点和 Z 轴创建右手坐标系
    pub fn new(origin: Point3<T>, z_axis: Direction3<T>) -> Self;
    
    /// 从原点、Z 轴和 X 轴创建坐标系
    pub fn from_axes(origin: Point3<T>, z_axis: Direction3<T>, x_axis: Direction3<T>) -> Self;
    
    /// 从完整的三个轴创建坐标系
    pub fn from_full_axes(origin: Point3<T>, x: Direction3<T>, y: Direction3<T>, z: Direction3<T>) -> Self;
    
    /// 世界坐标系
    pub fn identity() -> Self;
    
    /// 转换为变换矩阵
    pub fn to_transform(&self) -> Transform3<T>;
    
    /// 从变换矩阵创建坐标系
    pub fn from_transform(t: &Transform3<T>) -> Self;
    
    /// 将点从局部坐标系转换到世界坐标系
    pub fn transform_point(&self, p: &Point3<T>) -> Point3<T>;
    
    /// 将向量从局部坐标系转换到世界坐标系
    pub fn transform_vector(&self, v: &Vec3<T>) -> Vec3<T>;
    
    /// 将方向从局部坐标系转换到世界坐标系
    pub fn transform_direction(&self, d: &Direction3<T>) -> Direction3<T>;
}
```

#### 1.5 射线和线段 [P0]

```rust
// src/primitive/ray.rs

/// 2D 射线（原点 + 方向）
///
/// # 参考
/// - CGAL: `Ray_2<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray2<T = f64> {
    pub origin: Point2<T>,
    pub direction: Direction2<T>,
}

impl<T: Float> Ray2<T> {
    pub fn new(origin: Point2<T>, direction: Direction2<T>) -> Self;
    pub fn from_points(p1: Point2<T>, p2: Point2<T>) -> Self;
    pub fn point_at(&self, t: T) -> Point2<T>;
    pub fn closest_point(&self, p: &Point2<T>) -> Point2<T>;
    pub fn distance_to_point(&self, p: &Point2<T>) -> T;
}

/// 3D 射线（原点 + 方向）
///
/// # 参考
/// - CGAL: `Ray_3<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ray3<T = f64> {
    pub origin: Point3<T>,
    pub direction: Direction3<T>,
}

impl<T: Float> Ray3<T> {
    pub fn new(origin: Point3<T>, direction: Direction3<T>) -> Self;
    pub fn from_points(p1: Point3<T>, p2: Point3<T>) -> Self;
    pub fn point_at(&self, t: T) -> Point3<T>;
    pub fn closest_point(&self, p: &Point3<T>) -> Point3<T>;
    pub fn distance_to_point(&self, p: &Point3<T>) -> T;
    pub fn intersect_plane(&self, plane: &Plane<T>) -> Option<T>;
    pub fn intersect_sphere(&self, sphere: &Sphere<T>) -> Option<(T, T)>;
    pub fn intersect_aabb(&self, aabb: &AABB<T>) -> Option<(T, T)>;
    pub fn intersect_triangle(&self, v0: &Point3<T>, v1: &Point3<T>, v2: &Point3<T>) -> Option<T>;
}

/// 2D 线段
///
/// # 参考
/// - CGAL: `Segment_2<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment2<T = f64> {
    pub start: Point2<T>,
    pub end: Point2<T>,
}

impl<T: Float> Segment2<T> {
    pub fn new(start: Point2<T>, end: Point2<T>) -> Self;
    pub fn length(&self) -> T;
    pub fn length_squared(&self) -> T;
    pub fn direction(&self) -> Direction2<T>;
    pub fn midpoint(&self) -> Point2<T>;
    pub fn point_at(&self, t: T) -> Point2<T>;
    pub fn closest_point(&self, p: &Point2<T>) -> Point2<T>;
    pub fn distance_to_point(&self, p: &Point2<T>) -> T;
    pub fn intersect(&self, other: &Segment2<T>) -> Option<Point2<T>>;
}

/// 3D 线段
///
/// # 参考
/// - CGAL: `Segment_3<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment3<T = f64> {
    pub start: Point3<T>,
    pub end: Point3<T>,
}

impl<T: Float> Segment3<T> {
    pub fn new(start: Point3<T>, end: Point3<T>) -> Self;
    pub fn length(&self) -> T;
    pub fn length_squared(&self) -> T;
    pub fn direction(&self) -> Direction3<T>;
    pub fn midpoint(&self) -> Point3<T>;
    pub fn point_at(&self, t: T) -> Point3<T>;
    pub fn closest_point(&self, p: &Point3<T>) -> Point3<T>;
    pub fn distance_to_point(&self, p: &Point3<T>) -> T;
    pub fn distance_to_segment(&self, other: &Segment3<T>) -> T;
}
```

#### 1.6 直线和平面 [P0]

```rust
// src/primitive/line.rs

/// 2D 直线（点 + 方向）
///
/// # 参考
/// - OCCT: `gp_Lin2d`
/// - CGAL: `Line_2<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line2<T = f64> {
    pub origin: Point2<T>,
    pub direction: Direction2<T>,
}

impl<T: Float> Line2<T> {
    pub fn new(origin: Point2<T>, direction: Direction2<T>) -> Self;
    pub fn from_two_points(p1: Point2<T>, p2: Point2<T>) -> Self;
    pub fn point_at(&self, t: T) -> Point2<T>;
    pub fn closest_point(&self, p: &Point2<T>) -> Point2<T>;
    pub fn distance_to_point(&self, p: &Point2<T>) -> T;
    pub fn intersect(&self, other: &Line2<T>) -> Option<Point2<T>>;
    pub fn is_parallel(&self, other: &Line2<T>, tolerance: T) -> bool;
    pub fn angle(&self, other: &Line2<T>) -> T;
}

/// 3D 直线（点 + 方向）
///
/// # 参考
/// - OCCT: `gp_Lin`
/// - CGAL: `Line_3<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line3<T = f64> {
    pub origin: Point3<T>,
    pub direction: Direction3<T>,
}

impl<T: Float> Line3<T> {
    pub fn new(origin: Point3<T>, direction: Direction3<T>) -> Self;
    pub fn from_two_points(p1: Point3<T>, p2: Point3<T>) -> Self;
    pub fn point_at(&self, t: T) -> Point3<T>;
    pub fn closest_point(&self, p: &Point3<T>) -> Point3<T>;
    pub fn distance_to_point(&self, p: &Point3<T>) -> T;
    pub fn distance_to_line(&self, other: &Line3<T>) -> T;
    pub fn closest_points(&self, other: &Line3<T>) -> (Point3<T>, Point3<T>);
    pub fn is_parallel(&self, other: &Line3<T>, tolerance: T) -> bool;
    pub fn is_coplanar(&self, other: &Line3<T>, tolerance: T) -> bool;
    pub fn angle(&self, other: &Line3<T>) -> T;
}

/// 3D 平面（点 + 法向）
///
/// # 参考
/// - OCCT: `gp_Pln`
/// - CGAL: `Plane_3<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plane<T = f64> {
    pub origin: Point3<T>,
    pub normal: Direction3<T>,
}

impl<T: Float> Plane<T> {
    pub fn new(origin: Point3<T>, normal: Direction3<T>) -> Self;
    pub fn from_three_points(p1: Point3<T>, p2: Point3<T>, p3: Point3<T>) -> Self;
    pub fn from_point_and_axes(origin: Point3<T>, x_axis: Direction3<T>, y_axis: Direction3<T>) -> Self;
    pub fn xy_plane() -> Self;
    pub fn xz_plane() -> Self;
    pub fn yz_plane() -> Self;
    pub fn distance_to_point(&self, p: &Point3<T>) -> T;
    pub fn signed_distance_to_point(&self, p: &Point3<T>) -> T;
    pub fn project_point(&self, p: &Point3<T>) -> Point3<T>;
    pub fn project_vector(&self, v: &Vec3<T>) -> Vec3<T>;
    pub fn intersect_line(&self, line: &Line3<T>) -> Option<Point3<T>>;
    pub fn intersect_ray(&self, ray: &Ray3<T>) -> Option<Point3<T>>;
    pub fn intersect_segment(&self, segment: &Segment3<T>) -> Option<Point3<T>>;
    pub fn intersect_plane(&self, other: &Plane<T>) -> Option<Line3<T>>;
    pub fn is_parallel(&self, other: &Plane<T>, tolerance: T) -> bool;
    pub fn angle(&self, other: &Plane<T>) -> T;
}
```

#### 1.7 圆和多边形 [P0]

```rust
// src/primitive/circle.rs

/// 2D 圆
///
/// # 参考
/// - OCCT: `gp_Circ2d`
/// - CGAL: `Circle_2<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle2<T = f64> {
    pub center: Point2<T>,
    pub radius: T,
}

impl<T: Float> Circle2<T> {
    pub fn new(center: Point2<T>, radius: T) -> Self;
    pub fn from_three_points(p1: Point2<T>, p2: Point2<T>, p3: Point2<T>) -> Option<Self>;
    pub fn area(&self) -> T;
    pub fn circumference(&self) -> T;
    pub fn contains_point(&self, p: &Point2<T>) -> bool;
    pub fn point_at(&self, angle: T) -> Point2<T>;
    pub fn tangent_at(&self, angle: T) -> Direction2<T>;
    pub fn intersect(&self, other: &Circle2<T>) -> Vec<Point2<T>>;
}

/// 3D 圆（圆心 + 法向 + 半径）
///
/// # 参考
/// - OCCT: `gp_Circ`
/// - CGAL: `Circle_3<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle3<T = f64> {
    pub center: Point3<T>,
    pub normal: Direction3<T>,
    pub radius: T,
}

impl<T: Float> Circle3<T> {
    pub fn new(center: Point3<T>, normal: Direction3<T>, radius: T) -> Self;
    pub fn from_coordinate_system(cs: CoordinateSystem<T>, radius: T) -> Self;
    pub fn area(&self) -> T;
    pub fn circumference(&self) -> T;
    pub fn point_at(&self, angle: T) -> Point3<T>;
    pub fn tangent_at(&self, angle: T) -> Direction3<T>;
    pub fn plane(&self) -> Plane<T>;
}

/// 2D 多边形
///
/// # 参考
/// - CGAL: `Polygon_2<K>`
#[derive(Debug, Clone, PartialEq)]
pub struct Polygon<T = f64> {
    pub vertices: Vec<Point2<T>>,
}

impl<T: Float> Polygon<T> {
    pub fn new(vertices: Vec<Point2<T>>) -> Self;
    pub fn vertex_count(&self) -> usize;
    pub fn area(&self) -> T;
    pub fn signed_area(&self) -> T;
    pub fn perimeter(&self) -> T;
    pub fn centroid(&self) -> Point2<T>;
    pub fn is_convex(&self) -> bool;
    pub fn is_simple(&self) -> bool;
    pub fn contains_point(&self, p: &Point2<T>) -> bool;
    pub fn triangulate(&self) -> Vec<[usize; 3]>;
    pub fn convex_hull(&self) -> Polygon<T>;
}

/// 2D/3D 折线
///
/// # 参考
/// - CGAL: `Polyline_2<K>`, `Polyline_3<K>`
#[derive(Debug, Clone, PartialEq)]
pub struct Polyline<T = f64> {
    pub points: Vec<Point3<T>>,
    pub closed: bool,
}

impl<T: Float> Polyline<T> {
    pub fn new(points: Vec<Point3<T>>, closed: bool) -> Self;
    pub fn point_count(&self) -> usize;
    pub fn segment_count(&self) -> usize;
    pub fn length(&self) -> T;
    pub fn segment(&self, index: usize) -> Segment3<T>;
    pub fn point_at_distance(&self, distance: T) -> Point3<T>;
    pub fn simplify(&self, tolerance: T) -> Polyline<T>;
}
```

#### 1.8 三角形 [P0]

```rust
// src/primitive/triangle.rs

/// 3D 三角形
///
/// # 参考
/// - CGAL: `Triangle_3<K>`
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Triangle<T = f64> {
    pub v0: Point3<T>,
    pub v1: Point3<T>,
    pub v2: Point3<T>,
}

impl<T: Float> Triangle<T> {
    pub fn new(v0: Point3<T>, v1: Point3<T>, v2: Point3<T>) -> Self;
    pub fn area(&self) -> T;
    pub fn normal(&self) -> Direction3<T>;
    pub fn centroid(&self) -> Point3<T>;
    pub fn circumcenter(&self) -> Point3<T>;
    pub fn incenter(&self) -> Point3<T>;
    pub fn barycentric(&self, p: &Point3<T>) -> (T, T, T);
    pub fn contains_point(&self, p: &Point3<T>) -> bool;
    pub fn closest_point(&self, p: &Point3<T>) -> Point3<T>;
    pub fn plane(&self) -> Plane<T>;
    pub fn is_degenerate(&self, tolerance: T) -> bool;
}
```

#### 1.9 几何变换 [P0]
```rust
pub struct Transform3<T: Scalar> {
    matrix: Matrix4<T>,
}

impl<T: Scalar> Transform3<T> {
    pub fn identity() -> Self;
    pub fn translation(x: T, y: T, z: T) -> Self;
    pub fn rotation_x(angle: T) -> Self;
    pub fn rotation_y(angle: T) -> Self;
    pub fn rotation_z(angle: T) -> Self;
    pub fn rotation_axis(axis: Vector3<T>, angle: T) -> Self;
    pub fn rotation_euler(roll: T, pitch: T, yaw: T) -> Self;
    pub fn rotation_quaternion(q: Quaternion<T>) -> Self;
    pub fn scale(x: T, y: T, z: T) -> Self;
    pub fn scale_uniform(s: T) -> Self;
    
    pub fn compose(&self, other: &Transform3<T>) -> Self;
    pub fn inverse(&self) -> Self;
    pub fn transform_point(&self, p: &Point3<T>) -> Point3<T>;
    pub fn transform_vector(&self, v: &Vector3<T>) -> Vector3<T>;
}
```

#### 1.10 包围体 [P0]
```rust
pub struct AABB<T: Scalar> {
    pub min: Point3<T>,
    pub max: Point3<T>,
}

impl<T: Scalar> AABB<T> {
    pub fn new(min: Point3<T>, max: Point3<T>) -> Self;
    pub fn from_points(points: &[Point3<T>]) -> Self;
    pub fn center(&self) -> Point3<T>;
    pub fn size(&self) -> Vector3<T>;
    pub fn volume(&self) -> T;
    pub fn contains(&self, p: &Point3<T>) -> bool;
    pub fn intersects(&self, other: &AABB<T>) -> bool;
    pub fn union(&self, other: &AABB<T>) -> AABB<T>;
    pub fn intersection(&self, other: &AABB<T>) -> Option<AABB<T>>;
}

pub struct OBB<T: Scalar> {
    pub center: Point3<T>,
    pub axes: [Vector3<T>; 3],
    pub extents: Vector3<T>,
}

impl<T: Scalar> OBB<T> {
    pub fn new(center: Point3<T>, axes: [Vector3<T>; 3], extents: Vector3<T>) -> Self;
    pub fn from_aabb(aabb: &AABB<T>, transform: &Transform3<T>) -> Self;
    pub fn contains(&self, p: &Point3<T>) -> bool;
    pub fn intersects(&self, other: &OBB<T>) -> bool;
}

pub struct Sphere<T: Scalar> {
    pub center: Point3<T>,
    pub radius: T,
}

impl<T: Scalar> Sphere<T> {
    pub fn new(center: Point3<T>, radius: T) -> Self;
    pub fn from_points(points: &[Point3<T>]) -> Self;
    pub fn contains(&self, p: &Point3<T>) -> bool;
    pub fn intersects(&self, other: &Sphere<T>) -> bool;
    pub fn intersect_ray(&self, ray: &Ray<T>) -> Option<(T, T)>;
}
```

#### 1.11 射线相交 [P0]

```rust
// src/primitive/ray.rs (扩展)

pub struct Ray<T: Scalar> {
    pub origin: Point3<T>,
    pub direction: Vector3<T>,
}

impl<T: Scalar> Ray<T> {
    pub fn new(origin: Point3<T>, direction: Vector3<T>) -> Self;
    pub fn point_at(&self, t: T) -> Point3<T>;
    pub fn intersect_plane(&self, plane: &Plane<T>) -> Option<T>;
    pub fn intersect_sphere(&self, sphere: &Sphere<T>) -> Option<(T, T)>;
    pub fn intersect_aabb(&self, aabb: &AABB<T>) -> Option<(T, T)>;
    pub fn intersect_triangle(&self, v0: &Point3<T>, v1: &Point3<T>, v2: &Point3<T>) -> Option<T>;
}
```

#### 1.12 几何查询 [P0]
```rust
pub fn distance_point_to_line<T: Scalar>(p: &Point3<T>, line: &Line3<T>) -> T;
pub fn distance_point_to_plane<T: Scalar>(p: &Point3<T>, plane: &Plane<T>) -> T;
pub fn distance_line_to_line<T: Scalar>(l1: &Line3<T>, l2: &Line3<T>) -> T;

pub fn closest_point_on_line<T: Scalar>(p: &Point3<T>, line: &Line3<T>) -> Point3<T>;
pub fn closest_point_on_plane<T: Scalar>(p: &Point3<T>, plane: &Plane<T>) -> Point3<T>;
pub fn closest_point_on_triangle<T: Scalar>(p: &Point3<T>, tri: &Triangle<T>) -> Point3<T>;

pub fn intersect_line_plane<T: Scalar>(line: &Line3<T>, plane: &Plane<T>) -> Option<Point3<T>>;
pub fn intersect_line_sphere<T: Scalar>(line: &Line3<T>, sphere: &Sphere<T>) -> Option<(Point3<T>, Point3<T>)>;
pub fn intersect_plane_plane<T: Scalar>(p1: &Plane<T>, p2: &Plane<T>) -> Option<Line3<T>>;
```

### 拥有的能力
- 基础类型：点、方向、轴、坐标系（类型安全）
- 基础图元：射线、线段、直线、平面、圆、三角形、多边形、折线
- 几何变换：平移、旋转、缩放、组合变换
- 包围体：AABB、OBB、球体
- 几何查询：距离、最近点、相交测试
- 工程语义：与 OCCT gp_ 包对标的类型系统

### 边界

**做什么**：
- 实现基础几何图元
- 提供几何变换和查询
- 支持 2D/3D 几何计算

**不做什么**：
- 不实现复杂曲线曲面（由 rcmg-curve、rcmg-surface 实现）
- 不处理网格数据结构（由 rcmg-mesh 实现）
- 不实现拓扑关系（由 rcmg-topo 实现）

**依赖**：
- rcmg-core（向量、矩阵、四元数）
- rcmg-scalar（标量运算）
- rcmg-linalg（线性代数）

**被依赖**：
- rcmg-curve（曲线）
- rcmg-surface（曲面）
- rcmg-mesh（网格）
- rcmg-collision（碰撞检测）
- rcmg-spatial（空间索引）
- 所有领域适配层模块

### 文件结构

```
rcmg-geometry/
├── Cargo.toml
├── src/
│   ├── lib.rs                      # 模块入口
│   ├── primitive/
│   │   ├── mod.rs                  # 基础图元
│   │   ├── point.rs                # 点 [P0]
│   │   ├── direction.rs            # 方向 [P0]
│   │   ├── axis.rs                 # 轴 [P0]
│   │   ├── coordinate_system.rs    # 坐标系 [P0]
│   │   ├── ray.rs                  # 射线 [P0]
│   │   ├── segment.rs              # 线段 [P0]
│   │   ├── line.rs                 # 直线 [P0]
│   │   ├── plane.rs                # 平面 [P0]
│   │   ├── circle.rs               # 圆 [P0]
│   │   ├── polygon.rs              # 多边形 [P0]
│   │   ├── polyline.rs             # 折线 [P0]
│   │   └── triangle.rs             # 三角形 [P0]
│   ├── transform/
│   │   ├── mod.rs                  # 几何变换
│   │   ├── transform2.rs           # 2D 变换
│   │   ├── transform3.rs           # 3D 变换
│   │   └── compose.rs              # 变换组合
│   ├── bounds/
│   │   ├── mod.rs                  # 包围体
│   │   ├── aabb.rs                 # AABB
│   │   ├── obb.rs                  # OBB
│   │   └── sphere.rs               # 球体
│   └── query/
│       ├── mod.rs                  # 几何查询
│       ├── distance.rs             # 距离计算
│       ├── closest.rs              # 最近点
│       └── intersect.rs            # 相交测试
├── tests/
│   ├── primitive_test.rs
│   ├── direction_test.rs
│   ├── axis_test.rs
│   ├── coordinate_system_test.rs
│   ├── transform_test.rs
│   ├── bounds_test.rs
│   └── query_test.rs
└── benches/
    └── geometry_bench.rs
```

### 参考资料

- [OCCT gp Package](https://dev.opencascade.org/doc/refman/html/package_gp.html) - 几何原语包
- [CGAL Kernel](https://doc.cgal.org/latest/Kernel_23/index.html) - 内核抽象
- [OCCT gp_ 包分析](../../OCCT_GP_COMPARISON.md) - RCMG 对应关系


