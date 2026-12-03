# rcmg-collision 模块规格

> 层级：L4 - 高级算法层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供碰撞检测算法，包括离散碰撞检测、连续碰撞检测、距离查询，支持刚体和软体。

### 要实现的功能

#### 8.1 离散碰撞检测 [P0]

```rust
// src/discrete/mod.rs

/// AABB 碰撞检测
pub fn intersect_aabb_aabb(a: &AABB, b: &AABB) -> bool;

/// 球体碰撞检测
pub fn intersect_sphere_sphere(a: &Sphere, b: &Sphere) -> bool;

/// OBB 碰撞检测（SAT 算法）
pub fn intersect_obb_obb(a: &OBB, b: &OBB) -> bool;

/// 胶囊体碰撞检测
pub fn intersect_capsule_capsule(a: &Capsule, b: &Capsule) -> bool;

/// 网格碰撞检测
pub fn intersect_mesh_mesh(a: &TriMesh, b: &TriMesh) -> Vec<Contact>;

/// 凸包碰撞检测（GJK 算法）
pub fn intersect_convex_convex(a: &ConvexHull, b: &ConvexHull) -> bool;
```

#### 8.2 连续碰撞检测 [P1]

```rust
// src/continuous/mod.rs

/// 扫掠 AABB
///
/// # 参考
/// - Real-Time Collision Detection (Christer Ericson)
pub fn swept_aabb(a: &AABB, va: &Vec3, b: &AABB, vb: &Vec3, dt: f64) -> Option<f64>;

/// 扫掠球体
pub fn swept_sphere(a: &Sphere, va: &Vec3, b: &Sphere, vb: &Vec3, dt: f64) -> Option<f64>;

/// 扫掠胶囊体
pub fn swept_capsule(a: &Capsule, va: &Vec3, b: &Capsule, vb: &Vec3, dt: f64) -> Option<f64>;

/// 计算碰撞时间（Time of Impact）
pub fn compute_toi(shape_a: &Shape, vel_a: &Vec3, shape_b: &Shape, vel_b: &Vec3, max_time: f64) -> Option<TOI>;

#[derive(Debug, Clone)]
pub struct TOI {
    pub time: f64,
    pub witness1: Point3<f64>,
    pub witness2: Point3<f64>,
    pub normal: Vec3<f64>,
}
```

#### 8.3 距离查询 [P0]

```rust
// src/distance/mod.rs

/// 点到形状的距离
pub fn distance_point_aabb(p: &Point3, aabb: &AABB) -> f64;
pub fn distance_point_sphere(p: &Point3, sphere: &Sphere) -> f64;
pub fn distance_point_capsule(p: &Point3, capsule: &Capsule) -> f64;
pub fn distance_point_triangle(p: &Point3, tri: &Triangle) -> f64;

/// 形状间距离
pub fn distance_aabb_aabb(a: &AABB, b: &AABB) -> f64;
pub fn distance_sphere_sphere(a: &Sphere, b: &Sphere) -> f64;

/// 最近点对
///
/// # 参考
/// - GJK 算法
pub fn closest_points(a: &Shape, b: &Shape) -> ClosestPoints;

#[derive(Debug, Clone)]
pub struct ClosestPoints {
    pub point1: Point3<f64>,
    pub point2: Point3<f64>,
    pub distance: f64,
}
```

#### 8.4 接触信息 [P0]

```rust
// src/contact.rs

/// 接触点
#[derive(Debug, Clone)]
pub struct Contact {
    pub point: Point3<f64>,
    pub normal: Vec3<f64>,
    pub depth: f64,
    pub feature1: ContactFeature,
    pub feature2: ContactFeature,
}

#[derive(Debug, Clone, Copy)]
pub enum ContactFeature {
    Vertex(usize),
    Edge(usize),
    Face(usize),
}

/// 接触流形
///
/// 多个接触点的集合
///
/// # 参考
/// - Bullet Physics: btPersistentManifold
#[derive(Debug, Clone)]
pub struct ContactManifold {
    pub contacts: Vec<Contact>,
    pub normal: Vec3<f64>,
}

impl ContactManifold {
    pub fn new() -> Self;
    pub fn add_contact(&mut self, contact: Contact);
    pub fn contact_count(&self) -> usize;
    pub fn average_normal(&self) -> Vec3<f64>;
    pub fn total_depth(&self) -> f64;
}

/// 计算接触点
pub fn compute_contacts(a: &Shape, b: &Shape) -> Vec<Contact>;

/// 计算接触流形
pub fn compute_contact_manifold(a: &Shape, b: &Shape) -> ContactManifold;
```

#### 8.5 穿透深度 [P0]

```rust
// src/penetration.rs

/// 穿透深度
///
/// 使用 EPA（Expanding Polytope Algorithm）计算
///
/// # 参考
/// - EPA 算法
#[derive(Debug, Clone)]
pub struct PenetrationDepth {
    pub depth: f64,
    pub normal: Vec3<f64>,
    pub witness1: Point3<f64>,
    pub witness2: Point3<f64>,
}

/// 计算穿透深度
pub fn compute_penetration_depth(a: &ConvexHull, b: &ConvexHull) -> Option<PenetrationDepth>;

/// 计算最小平移向量（MTV）
pub fn compute_mtv(a: &Shape, b: &Shape) -> Option<Vec3<f64>>;
```

#### 8.6 GJK 算法 [P0]

```rust
// src/gjk.rs

/// Gilbert-Johnson-Keerthi 算法
///
/// 用于凸形状的碰撞检测和距离查询
///
/// # 参考
/// - "A Fast and Robust GJK Implementation" (Gino van den Bergen)
pub struct GJK {
    simplex: Simplex,
    max_iterations: usize,
}

#[derive(Debug, Clone)]
struct Simplex {
    points: Vec<Point3<f64>>,
}

impl GJK {
    pub fn new() -> Self;
    
    /// 检测碰撞
    pub fn intersect(&mut self, a: &ConvexHull, b: &ConvexHull) -> bool;
    
    /// 计算距离
    pub fn distance(&mut self, a: &ConvexHull, b: &ConvexHull) -> f64;
    
    /// 计算最近点
    pub fn closest_points(&mut self, a: &ConvexHull, b: &ConvexHull) -> ClosestPoints;
}
```

#### 8.7 EPA 算法 [P0]

```rust
// src/epa.rs

/// Expanding Polytope Algorithm
///
/// 用于计算穿透深度
///
/// # 参考
/// - "Proximity Queries and Penetration Depth Computation" (Gino van den Bergen)
pub struct EPA {
    polytope: Polytope,
    max_iterations: usize,
}

#[derive(Debug, Clone)]
struct Polytope {
    vertices: Vec<Point3<f64>>,
    faces: Vec<[usize; 3]>,
}

impl EPA {
    pub fn new() -> Self;
    
    /// 计算穿透深度
    pub fn compute_penetration(
        &mut self,
        a: &ConvexHull,
        b: &ConvexHull,
        initial_simplex: &Simplex,
    ) -> PenetrationDepth;
}
```

#### 8.8 射线投射 [P1]

```rust
// src/raycast.rs

/// 射线投射结果
#[derive(Debug, Clone)]
pub struct RaycastHit {
    pub point: Point3<f64>,
    pub normal: Vec3<f64>,
    pub distance: f64,
    pub entity: usize,
}

/// 射线投射
pub fn raycast(ray: &Ray3, shape: &Shape) -> Option<RaycastHit>;

/// 射线投射（网格）
pub fn raycast_mesh(ray: &Ray3, mesh: &TriMesh) -> Option<RaycastHit>;

/// 射线投射（场景）
pub fn raycast_scene(ray: &Ray3, shapes: &[Shape]) -> Option<RaycastHit>;
```

### 拥有的能力
- 离散碰撞检测：AABB、OBB、球体、胶囊体、网格、凸包 [P0]
- 连续碰撞检测：扫掠体积、时间步进、TOI 计算 [P1]
- 距离查询：点到形状、形状间距离、最近点对 [P0]
- 接触信息：接触点、法线、深度、接触流形 [P0]
- 穿透深度：EPA 算法、最小平移向量 [P0]
- GJK 算法：凸形状碰撞检测和距离查询 [P0]
- EPA 算法：穿透深度计算 [P0]
- 射线投射：射线与形状、网格、场景的相交 [P1]

### 边界

**做什么**：
- 实现碰撞检测算法
- 提供距离查询和接触信息
- 支持刚体和软体碰撞

**不做什么**：
- 不实现物理模拟（由 rcmg-physics 实现）
- 不处理碰撞响应（由上层实现）
- 不实现布料碰撞（可能在未来扩展）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-spatial、rcmg-mesh

**被依赖**：
- rcmg-physics、rcmg-game、rcmg-robot、rcmg-autonomous

### 文件结构

```
rcmg-collision/
├── Cargo.toml
├── src/
│   ├── lib.rs                  # 模块入口
│   ├── discrete/
│   │   ├── mod.rs              # 离散碰撞检测 [P0]
│   │   ├── aabb.rs             # AABB 碰撞
│   │   ├── sphere.rs           # 球体碰撞
│   │   ├── obb.rs              # OBB 碰撞
│   │   ├── capsule.rs          # 胶囊体碰撞
│   │   └── mesh.rs             # 网格碰撞
│   ├── continuous/
│   │   ├── mod.rs              # 连续碰撞检测 [P1]
│   │   ├── swept.rs            # 扫掠体积
│   │   └── toi.rs              # TOI 计算
│   ├── distance/
│   │   ├── mod.rs              # 距离查询 [P0]
│   │   ├── point.rs            # 点距离
│   │   └── shape.rs            # 形状距离
│   ├── contact.rs              # 接触信息 [P0]
│   ├── penetration.rs          # 穿透深度 [P0]
│   ├── gjk.rs                  # GJK 算法 [P0]
│   ├── epa.rs                  # EPA 算法 [P0]
│   └── raycast.rs              # 射线投射 [P1]
├── tests/
│   ├── discrete_test.rs
│   ├── gjk_test.rs
│   ├── epa_test.rs
│   ├── distance_test.rs
│   └── collision_test.rs
└── benches/
    └── collision_bench.rs
```

### 参考资料

- [Real-Time Collision Detection](https://www.realtimecollisiondetection.net/) - Christer Ericson
- [GJK Algorithm](https://www.gdcvault.com/play/1017646/Physics-for-Game-Programmers-The) - Gino van den Bergen
- [Bullet Physics](https://github.com/bulletphysics/bullet3) - 碰撞检测实现
- [Parry](https://github.com/dimforge/parry) - Rust 碰撞检测库


# L5: 领域适配层

