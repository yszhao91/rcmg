# rcmg-mesh 模块规格

> 层级：L3 - 几何描述层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供三角网格和多边形网格的数据结构、操作、简化、细分，支持半边数据结构。

### 要实现的功能

#### 4.1 三角网格 [P0]

```rust
// src/trimesh.rs

pub struct TriMesh<T: Scalar> {
    pub vertices: Vec<Point3<T>>,
    pub faces: Vec<[usize; 3]>,
    pub normals: Vec<Vector3<T>>,
}

impl<T: Scalar> TriMesh<T> {
    pub fn new(vertices: Vec<Point3<T>>, faces: Vec<[usize; 3]>) -> Self;
    pub fn vertex_count(&self) -> usize;
    pub fn face_count(&self) -> usize;
    pub fn compute_normals(&mut self);
    pub fn compute_bounds(&self) -> AABB<T>;
    pub fn is_manifold(&self) -> bool;
    pub fn is_closed(&self) -> bool;
    pub fn euler_characteristic(&self) -> i32;
}
```

#### 4.2 半边数据结构 [P0]

```rust
// src/halfedge.rs

/// 半边数据结构
///
/// 高效表示网格拓扑关系
///
/// # 参考
/// - CGAL: `Halfedge_data_structure`
/// - OpenMesh: `PolyMesh`
#[derive(Debug, Clone)]
pub struct HalfedgeDS<T = f64> {
    pub vertices: Vec<Vertex<T>>,
    pub halfedges: Vec<Halfedge>,
    pub faces: Vec<Face>,
}

#[derive(Debug, Clone)]
pub struct Vertex<T = f64> {
    pub position: Point3<T>,
    pub halfedge: Option<usize>, // 出边
}

#[derive(Debug, Clone)]
pub struct Halfedge {
    pub vertex: usize,           // 目标顶点
    pub face: Option<usize>,     // 所属面
    pub next: usize,             // 下一条半边
    pub prev: usize,             // 上一条半边
    pub twin: Option<usize>,     // 对偶半边
}

#[derive(Debug, Clone)]
pub struct Face {
    pub halfedge: usize,         // 边界半边
}

impl<T: Float> HalfedgeDS<T> {
    pub fn new() -> Self;
    pub fn from_trimesh(mesh: &TriMesh<T>) -> Self;
    pub fn to_trimesh(&self) -> TriMesh<T>;
    
    // 拓扑查询
    pub fn vertex_valence(&self, v: usize) -> usize;
    pub fn vertex_halfedges(&self, v: usize) -> Vec<usize>;
    pub fn vertex_vertices(&self, v: usize) -> Vec<usize>;
    pub fn vertex_faces(&self, v: usize) -> Vec<usize>;
    
    pub fn face_halfedges(&self, f: usize) -> Vec<usize>;
    pub fn face_vertices(&self, f: usize) -> Vec<usize>;
    pub fn face_faces(&self, f: usize) -> Vec<usize>;
    
    pub fn is_boundary_vertex(&self, v: usize) -> bool;
    pub fn is_boundary_halfedge(&self, h: usize) -> bool;
    pub fn is_boundary_face(&self, f: usize) -> bool;
    
    // 拓扑修改
    pub fn add_vertex(&mut self, position: Point3<T>) -> usize;
    pub fn add_face(&mut self, vertices: &[usize]) -> Result<usize, MeshError>;
    pub fn remove_vertex(&mut self, v: usize) -> Result<(), MeshError>;
    pub fn remove_face(&mut self, f: usize) -> Result<(), MeshError>;
    
    pub fn split_edge(&mut self, h: usize) -> usize;
    pub fn collapse_edge(&mut self, h: usize) -> Result<(), MeshError>;
    pub fn flip_edge(&mut self, h: usize) -> Result<(), MeshError>;
}
```

#### 4.3 多面体网格 [P0]

```rust
// src/polyhedron.rs

/// 多面体网格
///
/// 基于半边结构的多面体表示
///
/// # 参考
/// - CGAL: `Polyhedron_3`
#[derive(Debug, Clone)]
pub struct Polyhedron<T = f64> {
    halfedge_ds: HalfedgeDS<T>,
}

impl<T: Float> Polyhedron<T> {
    pub fn new() -> Self;
    pub fn from_trimesh(mesh: &TriMesh<T>) -> Self;
    pub fn to_trimesh(&self) -> TriMesh<T>;
    
    pub fn vertex_count(&self) -> usize;
    pub fn edge_count(&self) -> usize;
    pub fn face_count(&self) -> usize;
    
    pub fn is_valid(&self) -> bool;
    pub fn is_closed(&self) -> bool;
    pub fn is_manifold(&self) -> bool;
    pub fn is_orientable(&self) -> bool;
    
    pub fn euler_characteristic(&self) -> i32;
    pub fn genus(&self) -> i32;
}
```

#### 4.4 四边形网格 [P1]

```rust
// src/quadmesh.rs

/// 四边形网格
///
/// # 参考
/// - OpenMesh: `QuadMesh`
#[derive(Debug, Clone)]
pub struct QuadMesh<T = f64> {
    pub vertices: Vec<Point3<T>>,
    pub faces: Vec<[usize; 4]>,
}

impl<T: Float> QuadMesh<T> {
    pub fn new(vertices: Vec<Point3<T>>, faces: Vec<[usize; 4]>) -> Self;
    pub fn to_trimesh(&self) -> TriMesh<T>;
    pub fn subdivide_catmull_clark(&self) -> QuadMesh<T>;
}
```

#### 4.5 混合网格 [P1]

```rust
// src/polymesh.rs

/// 混合网格（支持任意多边形面）
///
/// # 参考
/// - OpenMesh: `PolyMesh`
#[derive(Debug, Clone)]
pub struct PolyMesh<T = f64> {
    pub vertices: Vec<Point3<T>>,
    pub faces: Vec<Vec<usize>>,
}

impl<T: Float> PolyMesh<T> {
    pub fn new(vertices: Vec<Point3<T>>, faces: Vec<Vec<usize>>) -> Self;
    pub fn to_trimesh(&self) -> TriMesh<T>;
    pub fn triangulate(&self) -> TriMesh<T>;
}
```

#### 4.6 网格操作 [P0]
```rust
pub fn merge_vertices<T: Scalar>(mesh: &mut TriMesh<T>, threshold: T);
pub fn remove_duplicates<T: Scalar>(mesh: &mut TriMesh<T>);
pub fn flip_normals<T: Scalar>(mesh: &mut TriMesh<T>);
pub fn triangulate<T: Scalar>(mesh: &PolyMesh<T>) -> TriMesh<T>;
```

#### 4.7 网格细分 [P1]

```rust
// src/subdivide.rs

/// Loop 细分（三角网格）
///
/// # 参考
/// - CGAL: `Subdivision_method_3`
pub fn subdivide_loop<T: Float>(mesh: &TriMesh<T>, iterations: usize) -> TriMesh<T>;

/// Catmull-Clark 细分（四边形网格）
///
/// # 参考
/// - CGAL: `Subdivision_method_3`
pub fn subdivide_catmull_clark<T: Float>(mesh: &PolyMesh<T>, iterations: usize) -> PolyMesh<T>;

/// Butterfly 细分（三角网格，插值）
pub fn subdivide_butterfly<T: Float>(mesh: &TriMesh<T>, iterations: usize) -> TriMesh<T>;

/// Doo-Sabin 细分（任意网格）
pub fn subdivide_doo_sabin<T: Float>(mesh: &PolyMesh<T>, iterations: usize) -> PolyMesh<T>;

/// √3 细分（三角网格）
pub fn subdivide_sqrt3<T: Float>(mesh: &TriMesh<T>, iterations: usize) -> TriMesh<T>;
```

#### 4.8 网格简化 [P1]

```rust
// src/simplify.rs

/// 二次误差度量（QEM）简化
///
/// # 参考
/// - CGAL: `Surface_mesh_simplification`
pub fn simplify_quadric_error<T: Float>(mesh: &TriMesh<T>, target_faces: usize) -> TriMesh<T>;

/// 边折叠简化
pub fn simplify_edge_collapse<T: Float>(mesh: &TriMesh<T>, ratio: T) -> TriMesh<T>;

/// 顶点聚类简化
pub fn simplify_vertex_clustering<T: Float>(mesh: &TriMesh<T>, grid_size: T) -> TriMesh<T>;

/// 保持特征的简化
pub fn simplify_feature_preserving<T: Float>(mesh: &TriMesh<T>, target_faces: usize, feature_angle: T) -> TriMesh<T>;

/// 简化配置
pub struct SimplificationConfig<T = f64> {
    pub target_face_count: Option<usize>,
    pub target_vertex_count: Option<usize>,
    pub reduction_ratio: Option<T>,
    pub max_error: Option<T>,
    pub preserve_boundary: bool,
    pub preserve_topology: bool,
}
```

#### 4.9 网格平滑 [P1]

```rust
// src/smoothing.rs

/// Laplacian 平滑
///
/// # 参考
/// - CGAL: `Polygon_mesh_processing::smooth_mesh`
pub fn smooth_laplacian<T: Float>(mesh: &mut TriMesh<T>, iterations: usize, lambda: T);

/// Taubin 平滑（抗收缩）
pub fn smooth_taubin<T: Float>(mesh: &mut TriMesh<T>, iterations: usize, lambda: T, mu: T);

/// 双边平滑（保持特征）
pub fn smooth_bilateral<T: Float>(mesh: &mut TriMesh<T>, iterations: usize, spatial_sigma: T, range_sigma: T);

/// 曲率流平滑
pub fn smooth_curvature_flow<T: Float>(mesh: &mut TriMesh<T>, iterations: usize, step_size: T);

/// 平滑配置
pub struct SmoothingConfig<T = f64> {
    pub iterations: usize,
    pub lambda: T,
    pub preserve_boundary: bool,
    pub preserve_features: bool,
    pub feature_angle: T,
}
```

#### 4.10 网格修复 [P1]

```rust
// src/repair.rs

/// 孔洞填充
///
/// # 参考
/// - CGAL: `Polygon_mesh_processing::triangulate_hole`
pub fn fill_holes<T: Float>(mesh: &mut TriMesh<T>) -> usize;

/// 填充单个孔洞
pub fn fill_hole<T: Float>(mesh: &mut TriMesh<T>, boundary: &[usize]) -> Result<(), MeshError>;

/// 移除退化面
pub fn remove_degenerate_faces<T: Float>(mesh: &mut TriMesh<T>, tolerance: T) -> usize;

/// 移除重复顶点
pub fn remove_duplicate_vertices<T: Float>(mesh: &mut TriMesh<T>, tolerance: T) -> usize;

/// 移除孤立顶点
pub fn remove_isolated_vertices<T: Float>(mesh: &mut TriMesh<T>) -> usize;

/// 修复法向
pub fn fix_normals<T: Float>(mesh: &mut TriMesh<T>);

/// 使网格流形化
pub fn make_manifold<T: Float>(mesh: &mut TriMesh<T>) -> Result<(), MeshError>;

/// 修复配置
pub struct RepairConfig<T = f64> {
    pub fill_holes: bool,
    pub remove_degenerate: bool,
    pub remove_duplicates: bool,
    pub tolerance: T,
    pub fix_normals: bool,
}
```

#### 4.11 重网格化 [P1]

```rust
// src/remeshing.rs

/// 各向同性重网格化
///
/// # 参考
/// - CGAL: `Polygon_mesh_processing::isotropic_remeshing`
pub fn remesh_isotropic<T: Float>(mesh: &TriMesh<T>, target_edge_length: T, iterations: usize) -> TriMesh<T>;

/// 自适应重网格化
pub fn remesh_adaptive<T: Float>(mesh: &TriMesh<T>, min_edge_length: T, max_edge_length: T) -> TriMesh<T>;

/// 基于曲率的重网格化
pub fn remesh_curvature_adaptive<T: Float>(mesh: &TriMesh<T>, target_error: T) -> TriMesh<T>;

/// 重网格化配置
pub struct RemeshingConfig<T = f64> {
    pub target_edge_length: T,
    pub iterations: usize,
    pub preserve_boundary: bool,
    pub preserve_features: bool,
    pub feature_angle: T,
}
```

### 拥有的能力
- 网格数据结构：三角网格、四边形网格、多边形网格 [P0]
- 半边数据结构：高效拓扑查询和修改 [P0]
- 多面体：基于半边的多面体表示 [P0]
- 网格操作：合并、去重、翻转、三角化 [P0]
- 网格细分：Loop、Catmull-Clark、Butterfly、Doo-Sabin [P1]
- 网格简化：QEM、边折叠、顶点聚类 [P1]
- 网格平滑：Laplacian、Taubin、双边、曲率流 [P1]
- 网格修复：填洞、去除退化面、流形化 [P1]
- 重网格化：各向同性、自适应、曲率自适应 [P1]

### 边界

**做什么**：
- 实现网格数据结构和半边结构
- 提供网格操作、细分、简化算法
- 支持网格修复和优化

**不做什么**：
- 不实现网格渲染（由上层实现）
- 不处理网格布尔运算（由 rcmg-algo 实现）
- 不实现网格参数化（由专门模块实现）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-linalg

**被依赖**：
- rcmg-surface、rcmg-algo、rcmg-cad、rcmg-game

### 文件结构

```
rcmg-mesh/
├── Cargo.toml
├── src/
│   ├── lib.rs                  # 模块入口
│   ├── trimesh.rs              # 三角网格 [P0]
│   ├── quadmesh.rs             # 四边形网格 [P1]
│   ├── polymesh.rs             # 多边形网格 [P1]
│   ├── halfedge.rs             # 半边数据结构 [P0]
│   ├── polyhedron.rs           # 多面体 [P0]
│   ├── ops.rs                  # 网格操作 [P0]
│   ├── subdivide.rs            # 细分算法 [P1]
│   ├── simplify.rs             # 简化算法 [P1]
│   ├── smoothing.rs            # 平滑算法 [P1]
│   ├── repair.rs               # 修复算法 [P1]
│   └── remeshing.rs            # 重网格化 [P1]
├── tests/
│   ├── trimesh_test.rs
│   ├── halfedge_test.rs
│   ├── subdivide_test.rs
│   ├── simplify_test.rs
│   └── mesh_test.rs
└── benches/
    └── mesh_bench.rs
```

### 参考资料

- [CGAL Polygon Mesh Processing](https://doc.cgal.org/latest/Polygon_mesh_processing/index.html) - 网格处理
- [CGAL Halfedge Data Structure](https://doc.cgal.org/latest/HalfedgeDS/index.html) - 半边结构
- [OpenMesh](https://www.graphics.rwth-aachen.de/software/openmesh/) - 网格库
- [Polygon Mesh Processing](https://www.pmp-book.org/) - 网格处理教材


