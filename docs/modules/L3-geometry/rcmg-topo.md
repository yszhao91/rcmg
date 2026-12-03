# rcmg-topo 模块规格

> 层级：L3 - 几何描述层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供拓扑数据结构和算法，支持边界表示（B-Rep）、拓扑查询、拓扑验证。

### 要实现的功能

#### 5.1 拓扑元素 [P0]

```rust
// src/elements.rs

/// 拓扑顶点
///
/// # 参考
/// - OCCT: `TopoDS_Vertex`
#[derive(Debug, Clone)]
pub struct TopoVertex<T = f64> {
    pub point: Point3<T>,
    pub tolerance: T,
}

impl<T: Float> TopoVertex<T> {
    pub fn new(point: Point3<T>, tolerance: T) -> Self;
    pub fn position(&self) -> Point3<T>;
}

/// 拓扑边
///
/// # 参考
/// - OCCT: `TopoDS_Edge`
#[derive(Debug, Clone)]
pub struct TopoEdge<T = f64> {
    pub curve: Box<dyn Curve<T>>,
    pub vertices: [usize; 2],
    pub parameter_range: (T, T),
    pub tolerance: T,
}

impl<T: Float> TopoEdge<T> {
    pub fn new(curve: Box<dyn Curve<T>>, v1: usize, v2: usize) -> Self;
    pub fn start_vertex(&self) -> usize;
    pub fn end_vertex(&self) -> usize;
    pub fn is_degenerate(&self) -> bool;
    pub fn is_closed(&self) -> bool;
}

/// 拓扑线框
///
/// # 参考
/// - OCCT: `TopoDS_Wire`
#[derive(Debug, Clone)]
pub struct Wire {
    pub edges: Vec<usize>,
    pub closed: bool,
}

impl Wire {
    pub fn new(edges: Vec<usize>) -> Self;
    pub fn is_closed(&self) -> bool;
    pub fn edge_count(&self) -> usize;
}

/// 拓扑面
///
/// # 参考
/// - OCCT: `TopoDS_Face`
#[derive(Debug, Clone)]
pub struct TopoFace<T = f64> {
    pub surface: Box<dyn Surface<T>>,
    pub outer_wire: usize,
    pub inner_wires: Vec<usize>,
    pub orientation: Orientation,
    pub tolerance: T,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Forward,
    Reversed,
}

impl<T: Float> TopoFace<T> {
    pub fn new(surface: Box<dyn Surface<T>>, outer_wire: usize) -> Self;
    pub fn add_inner_wire(&mut self, wire: usize);
    pub fn has_holes(&self) -> bool;
}

/// 拓扑壳
///
/// # 参考
/// - OCCT: `TopoDS_Shell`
#[derive(Debug, Clone)]
pub struct Shell {
    pub faces: Vec<usize>,
    pub closed: bool,
}

impl Shell {
    pub fn new(faces: Vec<usize>) -> Self;
    pub fn is_closed(&self) -> bool;
    pub fn face_count(&self) -> usize;
}

/// 拓扑实体
///
/// # 参考
/// - OCCT: `TopoDS_Solid`
#[derive(Debug, Clone)]
pub struct Solid {
    pub outer_shell: usize,
    pub inner_shells: Vec<usize>,
}

impl Solid {
    pub fn new(outer_shell: usize) -> Self;
    pub fn add_cavity(&mut self, shell: usize);
    pub fn has_cavities(&self) -> bool;
}

/// 拓扑复合体
///
/// # 参考
/// - OCCT: `TopoDS_Compound`
#[derive(Debug, Clone)]
pub struct Compound {
    pub shapes: Vec<ShapeRef>,
}

#[derive(Debug, Clone)]
pub enum ShapeRef {
    Vertex(usize),
    Edge(usize),
    Wire(usize),
    Face(usize),
    Shell(usize),
    Solid(usize),
    Compound(usize),
}

impl Compound {
    pub fn new() -> Self;
    pub fn add_shape(&mut self, shape: ShapeRef);
    pub fn shape_count(&self) -> usize;
}
```

#### 5.2 B-Rep 数据结构 [P0]
```rust
pub struct BRep<T: Scalar> {
    pub vertices: Vec<TopoVertex<T>>,
    pub edges: Vec<TopoEdge<T>>,
    pub faces: Vec<TopoFace<T>>,
    pub shells: Vec<TopoShell>,
    pub solids: Vec<TopoSolid>,
}

pub struct TopoVertex<T: Scalar> {
    pub point: Point3<T>,
    pub edges: Vec<usize>,
}

pub struct TopoEdge<T: Scalar> {
    pub curve: Box<dyn Curve<T>>,
    pub vertices: [usize; 2],
    pub faces: Vec<usize>,
}

pub struct TopoFace<T: Scalar> {
    pub surface: Box<dyn Surface<T>>,
    pub outer_loop: Vec<usize>,
    pub inner_loops: Vec<Vec<usize>>,
}

impl<T: Scalar> BRep<T> {
    pub fn new() -> Self;
    pub fn add_vertex(&mut self, point: Point3<T>) -> usize;
    pub fn add_edge(&mut self, curve: Box<dyn Curve<T>>, v1: usize, v2: usize) -> usize;
    pub fn add_face(&mut self, surface: Box<dyn Surface<T>>, edges: Vec<usize>) -> usize;
}
```

#### 5.3 拓扑查询 [P0]

```rust
// src/query.rs

impl<T: Scalar> BRep<T> {
    /// 顶点相关查询
    pub fn vertex_edges(&self, vertex: usize) -> &[usize];
    pub fn vertex_faces(&self, vertex: usize) -> Vec<usize>;
    pub fn vertex_degree(&self, vertex: usize) -> usize;
    
    /// 边相关查询
    pub fn edge_vertices(&self, edge: usize) -> [usize; 2];
    pub fn edge_faces(&self, edge: usize) -> Vec<usize>;
    pub fn edge_wires(&self, edge: usize) -> Vec<usize>;
    pub fn is_boundary_edge(&self, edge: usize) -> bool;
    pub fn is_manifold_edge(&self, edge: usize) -> bool;
    
    /// 线框相关查询
    pub fn wire_edges(&self, wire: usize) -> &[usize];
    pub fn wire_vertices(&self, wire: usize) -> Vec<usize>;
    pub fn wire_length<T: Float>(&self, wire: usize) -> T;
    
    /// 面相关查询
    pub fn face_edges(&self, face: usize) -> Vec<usize>;
    pub fn face_vertices(&self, face: usize) -> Vec<usize>;
    pub fn face_wires(&self, face: usize) -> Vec<usize>;
    pub fn adjacent_faces(&self, face: usize) -> Vec<usize>;
    pub fn face_area<T: Float>(&self, face: usize) -> T;
    
    /// 壳相关查询
    pub fn shell_faces(&self, shell: usize) -> &[usize];
    pub fn shell_edges(&self, shell: usize) -> Vec<usize>;
    pub fn shell_vertices(&self, shell: usize) -> Vec<usize>;
    
    /// 实体相关查询
    pub fn solid_shells(&self, solid: usize) -> Vec<usize>;
    pub fn solid_faces(&self, solid: usize) -> Vec<usize>;
    pub fn solid_volume<T: Float>(&self, solid: usize) -> T;
}
```

#### 5.4 拓扑遍历 [P0]

```rust
// src/explorer.rs

/// 拓扑遍历器
///
/// # 参考
/// - OCCT: `TopExp_Explorer`
pub struct TopologyExplorer<'a, T = f64> {
    brep: &'a BRep<T>,
    shape_type: ShapeType,
    current: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeType {
    Vertex,
    Edge,
    Wire,
    Face,
    Shell,
    Solid,
    Compound,
}

impl<'a, T: Float> TopologyExplorer<'a, T> {
    pub fn new(brep: &'a BRep<T>, shape_type: ShapeType) -> Self;
    pub fn vertices(brep: &'a BRep<T>) -> Self;
    pub fn edges(brep: &'a BRep<T>) -> Self;
    pub fn wires(brep: &'a BRep<T>) -> Self;
    pub fn faces(brep: &'a BRep<T>) -> Self;
    pub fn shells(brep: &'a BRep<T>) -> Self;
    pub fn solids(brep: &'a BRep<T>) -> Self;
}

impl<'a, T: Float> Iterator for TopologyExplorer<'a, T> {
    type Item = usize;
    fn next(&mut self) -> Option<Self::Item>;
}
```

#### 5.5 拓扑验证 [P0]
```rust
pub fn is_manifold<T: Scalar>(brep: &BRep<T>) -> bool;
pub fn is_closed<T: Scalar>(brep: &BRep<T>) -> bool;
pub fn is_orientable<T: Scalar>(brep: &BRep<T>) -> bool;
pub fn euler_characteristic<T: Scalar>(brep: &BRep<T>) -> i32;
```

#### 5.6 Euler 操作 [P0]

```rust
// src/euler.rs

/// Euler 操作
///
/// 保持拓扑有效性的基本操作
///
/// # 参考
/// - OCCT: Euler operators
/// - Mantyla's book: "An Introduction to Solid Modeling"
impl<T: Float> BRep<T> {
    /// MEV: Make Edge Vertex（创建边和顶点）
    pub fn make_edge_vertex(&mut self, v1: usize, point: Point3<T>) -> (usize, usize);
    
    /// MEF: Make Edge Face（创建边和面）
    pub fn make_edge_face(&mut self, v1: usize, v2: usize, face: usize) -> (usize, usize);
    
    /// KEV: Kill Edge Vertex（删除边和顶点）
    pub fn kill_edge_vertex(&mut self, edge: usize) -> Result<(), TopoError>;
    
    /// KEF: Kill Edge Face（删除边和面）
    pub fn kill_edge_face(&mut self, edge: usize) -> Result<(), TopoError>;
    
    /// MEKR: Make Edge Kill Ring（创建边，删除环）
    pub fn make_edge_kill_ring(&mut self, v1: usize, v2: usize) -> usize;
    
    /// KEMR: Kill Edge Make Ring（删除边，创建环）
    pub fn kill_edge_make_ring(&mut self, edge: usize) -> Result<(), TopoError>;
    
    /// MFKRH: Make Face Kill Ring Hole（创建面，删除环，创建孔）
    pub fn make_face_kill_ring_hole(&mut self, wire: usize) -> usize;
    
    /// KFMRH: Kill Face Make Ring Hole（删除面，创建环，删除孔）
    pub fn kill_face_make_ring_hole(&mut self, face: usize) -> Result<(), TopoError>;
}
```

#### 5.7 拓扑分析 [P1]

```rust
// src/analysis.rs

/// 拓扑分析工具
pub struct TopologyAnalyzer<T = f64> {
    brep: BRep<T>,
}

impl<T: Float> TopologyAnalyzer<T> {
    pub fn new(brep: BRep<T>) -> Self;
    
    /// 计算欧拉示性数 χ = V - E + F
    pub fn euler_characteristic(&self) -> i32;
    
    /// 计算亏格 g = (2 - χ) / 2
    pub fn genus(&self) -> i32;
    
    /// 计算边界数
    pub fn boundary_count(&self) -> usize;
    
    /// 获取所有边界环
    pub fn boundary_loops(&self) -> Vec<Vec<usize>>;
    
    /// 检测非流形顶点
    pub fn non_manifold_vertices(&self) -> Vec<usize>;
    
    /// 检测非流形边
    pub fn non_manifold_edges(&self) -> Vec<usize>;
    
    /// 计算连通分量
    pub fn connected_components(&self) -> Vec<Vec<usize>>;
}
```

### 拥有的能力
- 拓扑元素：顶点、边、线框、面、壳、实体、复合体 [P0]
- B-Rep 数据结构：边界表示法 [P0]
- 拓扑查询：邻接关系、连通性、边界查询 [P0]
- 拓扑遍历：类型过滤的迭代器 [P0]
- 拓扑验证：流形性、闭合性、可定向性 [P0]
- Euler 操作：MEV、MEF、KEV、KEF、MEKR、KEMR [P0]
- 拓扑分析：欧拉示性数、亏格计算、连通分量 [P1]

### 边界

**做什么**：
- 实现拓扑数据结构和 B-Rep
- 提供拓扑查询和验证
- 支持 Euler 操作

**不做什么**：
- 不实现几何计算（由 rcmg-geometry 实现）
- 不处理布尔运算（由 rcmg-algo 实现）
- 不实现渲染（由上层实现）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-curve、rcmg-surface

**被依赖**：
- rcmg-algo、rcmg-cad、rcmg-bim

### 文件结构

```
rcmg-topo/
├── Cargo.toml
├── src/
│   ├── lib.rs                  # 模块入口
│   ├── elements.rs             # 拓扑元素 [P0]
│   ├── brep.rs                 # B-Rep 数据结构 [P0]
│   ├── vertex.rs               # 顶点 [P0]
│   ├── edge.rs                 # 边 [P0]
│   ├── wire.rs                 # 线框 [P0]
│   ├── face.rs                 # 面 [P0]
│   ├── shell.rs                # 壳 [P0]
│   ├── solid.rs                # 实体 [P0]
│   ├── compound.rs             # 复合体 [P0]
│   ├── query.rs                # 拓扑查询 [P0]
│   ├── explorer.rs             # 拓扑遍历 [P0]
│   ├── validate.rs             # 拓扑验证 [P0]
│   ├── euler.rs                # Euler 操作 [P0]
│   └── analysis.rs             # 拓扑分析 [P1]
├── tests/
│   ├── brep_test.rs
│   ├── query_test.rs
│   ├── validate_test.rs
│   ├── euler_test.rs
│   └── topo_test.rs
└── benches/
    └── topo_bench.rs
```

### 参考资料

- [OCCT TopoDS Package](https://dev.opencascade.org/doc/refman/html/package_topods.html) - 拓扑数据结构
- [OCCT TopExp Package](https://dev.opencascade.org/doc/refman/html/package_topexp.html) - 拓扑遍历
- [Mantyla's Book](https://www.springer.com/gp/book/9783642821813) - 实体建模理论
- [Euler Operators](https://en.wikipedia.org/wiki/Euler_operator) - Euler 操作理论


# L4: 高级算法层

