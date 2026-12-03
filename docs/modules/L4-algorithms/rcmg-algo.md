# rcmg-algo 模块规格

> 层级：L4 - 高级算法层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供高级几何算法，包括布尔运算、偏移、扫掠、放样等，支持复杂几何建模。

### 要实现的功能

#### 6.1 布尔运算 [P0]

```rust
// src/boolean/mod.rs

/// 布尔运算类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BooleanOp {
    Union,
    Intersection,
    Difference,
    Xor,
}

/// 布尔运算
///
/// # 参考
/// - OCCT: `BRepAlgoAPI_BooleanOperation`
/// - CGAL: `Polygon_mesh_processing::corefine_and_compute_*`
pub fn boolean_union<T: Float>(a: &Mesh<T>, b: &Mesh<T>) -> Result<Mesh<T>, BooleanError>;
pub fn boolean_intersection<T: Float>(a: &Mesh<T>, b: &Mesh<T>) -> Result<Mesh<T>, BooleanError>;
pub fn boolean_difference<T: Float>(a: &Mesh<T>, b: &Mesh<T>) -> Result<Mesh<T>, BooleanError>;
pub fn boolean_xor<T: Float>(a: &Mesh<T>, b: &Mesh<T>) -> Result<Mesh<T>, BooleanError>;

/// 通用布尔运算接口
pub fn boolean_operation<T: Float>(a: &Mesh<T>, b: &Mesh<T>, op: BooleanOp) -> Result<Mesh<T>, BooleanError>;

/// 布尔运算配置
pub struct BooleanConfig {
    pub tolerance: f64,
    pub check_validity: bool,
    pub fix_degeneracies: bool,
}
```

#### 6.2 截面算法 [P1]

```rust
// src/section.rs

/// 截面算法
///
/// 计算两个形状的交线
///
/// # 参考
/// - OCCT: `BRepAlgoAPI_Section`
pub fn section<T: Float>(shape1: &BRep<T>, shape2: &BRep<T>) -> Result<Vec<Wire>, SectionError>;

/// 平面截面
pub fn section_plane<T: Float>(shape: &BRep<T>, plane: &Plane<T>) -> Result<Vec<Wire>, SectionError>;

/// 曲面截面
pub fn section_surface<T: Float>(shape: &BRep<T>, surface: &dyn Surface<T>) -> Result<Vec<Wire>, SectionError>;
```

#### 6.3 圆角算法 [P1]

```rust
// src/fillet.rs

/// 圆角算法
///
/// # 参考
/// - OCCT: `BRepFilletAPI_MakeFillet`
pub fn fillet_edge<T: Float>(shape: &BRep<T>, edge: usize, radius: T) -> Result<BRep<T>, FilletError>;

/// 多边圆角
pub fn fillet_edges<T: Float>(shape: &BRep<T>, edges: &[(usize, T)]) -> Result<BRep<T>, FilletError>;

/// 变半径圆角
pub fn fillet_variable_radius<T: Float>(
    shape: &BRep<T>,
    edge: usize,
    radii: &[(T, T)], // (parameter, radius)
) -> Result<BRep<T>, FilletError>;

/// 顶点圆角
pub fn fillet_vertex<T: Float>(shape: &BRep<T>, vertex: usize, radius: T) -> Result<BRep<T>, FilletError>;

/// 圆角配置
pub struct FilletConfig<T = f64> {
    pub radius: T,
    pub variable_radius: Option<Vec<(T, T)>>,
    pub tolerance: T,
}
```

#### 6.4 倒角算法 [P1]

```rust
// src/chamfer.rs

/// 倒角算法
///
/// # 参考
/// - OCCT: `BRepFilletAPI_MakeChamfer`
pub fn chamfer_edge<T: Float>(shape: &BRep<T>, edge: usize, distance: T) -> Result<BRep<T>, ChamferError>;

/// 对称倒角
pub fn chamfer_symmetric<T: Float>(shape: &BRep<T>, edge: usize, distance: T) -> Result<BRep<T>, ChamferError>;

/// 非对称倒角
pub fn chamfer_asymmetric<T: Float>(
    shape: &BRep<T>,
    edge: usize,
    distance1: T,
    distance2: T,
) -> Result<BRep<T>, ChamferError>;

/// 角度倒角
pub fn chamfer_angle<T: Float>(
    shape: &BRep<T>,
    edge: usize,
    distance: T,
    angle: T,
) -> Result<BRep<T>, ChamferError>;
```

#### 6.5 偏移算法 [P1]

```rust
// src/offset.rs

/// 曲线偏移
///
/// # 参考
/// - OCCT: `BRepOffsetAPI_MakeOffset`
pub fn offset_curve<T: Float>(curve: &dyn Curve<T>, distance: T) -> Result<Box<dyn Curve<T>>, OffsetError>;

/// 曲面偏移
///
/// # 参考
/// - OCCT: `BRepOffsetAPI_MakeOffsetShape`
pub fn offset_surface<T: Float>(surface: &dyn Surface<T>, distance: T) -> Result<Box<dyn Surface<T>>, OffsetError>;

/// 网格偏移
pub fn offset_mesh<T: Float>(mesh: &Mesh<T>, distance: T) -> Result<Mesh<T>, OffsetError>;

/// 实体偏移
pub fn offset_solid<T: Float>(solid: &BRep<T>, distance: T) -> Result<BRep<T>, OffsetError>;

/// 偏移配置
pub struct OffsetConfig<T = f64> {
    pub distance: T,
    pub tolerance: T,
    pub join_type: JoinType,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinType {
    Arc,
    Tangent,
    Intersection,
}
```

#### 6.6 拉伸算法 [P1]

```rust
// src/extrude.rs

/// 拉伸算法
///
/// # 参考
/// - OCCT: `BRepPrimAPI_MakePrism`
pub fn extrude<T: Float>(profile: &Wire, direction: Vec3<T>, distance: T) -> Result<BRep<T>, ExtrudeError>;

/// 拉伸到曲面
pub fn extrude_to_surface<T: Float>(
    profile: &Wire,
    direction: Vec3<T>,
    surface: &dyn Surface<T>,
) -> Result<BRep<T>, ExtrudeError>;

/// 拉伸到平面
pub fn extrude_to_plane<T: Float>(
    profile: &Wire,
    direction: Vec3<T>,
    plane: &Plane<T>,
) -> Result<BRep<T>, ExtrudeError>;

/// 双向拉伸
pub fn extrude_both<T: Float>(
    profile: &Wire,
    direction: Vec3<T>,
    distance1: T,
    distance2: T,
) -> Result<BRep<T>, ExtrudeError>;
```

#### 6.7 旋转算法 [P1]

```rust
// src/revolve.rs

/// 旋转算法
///
/// # 参考
/// - OCCT: `BRepPrimAPI_MakeRevol`
pub fn revolve<T: Float>(profile: &Wire, axis: Axis<T>, angle: T) -> Result<BRep<T>, RevolveError>;

/// 完整旋转（360度）
pub fn revolve_full<T: Float>(profile: &Wire, axis: Axis<T>) -> Result<BRep<T>, RevolveError>;

/// 旋转配置
pub struct RevolveConfig<T = f64> {
    pub axis: Axis<T>,
    pub angle: T,
    pub copy_profile: bool,
}
```

#### 6.8 放样算法 [P1]

```rust
// src/loft.rs

/// 放样算法
///
/// 通过多个轮廓线创建曲面
///
/// # 参考
/// - OCCT: `BRepOffsetAPI_ThruSections`
pub fn loft<T: Float>(profiles: &[Wire]) -> Result<BRep<T>, LoftError>;

/// 带导轨的放样
pub fn loft_with_guide<T: Float>(profiles: &[Wire], guide: &Wire) -> Result<BRep<T>, LoftError>;

/// 实体放样
pub fn loft_solid<T: Float>(profiles: &[Wire], solid: bool) -> Result<BRep<T>, LoftError>;

/// 放样配置
pub struct LoftConfig {
    pub solid: bool,
    pub ruled: bool,
    pub check_compatibility: bool,
}
```

#### 6.9 扫掠算法 [P1]

```rust
// src/sweep.rs

/// 扫掠算法
///
/// 沿路径扫掠轮廓
///
/// # 参考
/// - OCCT: `BRepOffsetAPI_MakePipe`
pub fn sweep<T: Float>(profile: &Wire, path: &Wire) -> Result<BRep<T>, SweepError>;

/// 带旋转的扫掠
pub fn sweep_with_rotation<T: Float>(
    profile: &Wire,
    path: &Wire,
    rotation: T,
) -> Result<BRep<T>, SweepError>;

/// 带缩放的扫掠
pub fn sweep_with_scaling<T: Float>(
    profile: &Wire,
    path: &Wire,
    scale_factor: T,
) -> Result<BRep<T>, SweepError>;

/// 扫掠配置
pub struct SweepConfig<T = f64> {
    pub rotation: Option<T>,
    pub scale_factor: Option<T>,
    pub keep_profile_orientation: bool,
}
```

#### 6.10 抽壳算法 [P1]

```rust
// src/shell.rs

/// 抽壳算法
///
/// 创建空心实体
///
/// # 参考
/// - OCCT: `BRepOffsetAPI_MakeThickSolid`
pub fn shell<T: Float>(solid: &BRep<T>, faces_to_remove: &[usize], thickness: T) -> Result<BRep<T>, ShellError>;

/// 内部抽壳
pub fn shell_inward<T: Float>(solid: &BRep<T>, faces_to_remove: &[usize], thickness: T) -> Result<BRep<T>, ShellError>;

/// 外部抽壳
pub fn shell_outward<T: Float>(solid: &BRep<T>, faces_to_remove: &[usize], thickness: T) -> Result<BRep<T>, ShellError>;

/// 抽壳配置
pub struct ShellConfig<T = f64> {
    pub thickness: T,
    pub tolerance: T,
    pub join_type: JoinType,
}
```

### 拥有的能力
- 布尔运算：并、交、差、异或 [P0]
- 截面算法：形状交线、平面截面 [P1]
- 圆角算法：边圆角、顶点圆角、变半径圆角 [P1]
- 倒角算法：对称倒角、非对称倒角、角度倒角 [P1]
- 偏移算法：曲线偏移、曲面偏移、网格偏移、实体偏移 [P1]
- 拉伸算法：直线拉伸、拉伸到曲面、双向拉伸 [P1]
- 旋转算法：部分旋转、完整旋转 [P1]
- 放样算法：多轮廓放样、带导轨放样 [P1]
- 扫掠算法：路径扫掠、带旋转扫掠、带缩放扫掠 [P1]
- 抽壳算法：内部抽壳、外部抽壳 [P1]

### 边界

**做什么**：
- 实现高级几何算法
- 提供布尔运算和偏移
- 支持扫掠和放样

**不做什么**：
- 不实现基础几何（由 rcmg-geometry 实现）
- 不处理渲染（由上层实现）
- 不实现物理模拟（由 rcmg-physics 实现）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-mesh、rcmg-topo

**被依赖**：
- rcmg-cad、rcmg-bim

### 文件结构

```
rcmg-algo/
├── Cargo.toml
├── src/
│   ├── lib.rs                  # 模块入口
│   ├── boolean/
│   │   ├── mod.rs              # 布尔运算 [P0]
│   │   ├── union.rs            # 并集
│   │   ├── intersection.rs     # 交集
│   │   ├── difference.rs       # 差集
│   │   └── xor.rs              # 异或
│   ├── section.rs              # 截面算法 [P1]
│   ├── fillet.rs               # 圆角算法 [P1]
│   ├── chamfer.rs              # 倒角算法 [P1]
│   ├── offset.rs               # 偏移算法 [P1]
│   ├── extrude.rs              # 拉伸算法 [P1]
│   ├── revolve.rs              # 旋转算法 [P1]
│   ├── loft.rs                 # 放样算法 [P1]
│   ├── sweep.rs                # 扫掠算法 [P1]
│   └── shell.rs                # 抽壳算法 [P1]
├── tests/
│   ├── boolean_test.rs
│   ├── fillet_test.rs
│   ├── extrude_test.rs
│   └── algo_test.rs
└── benches/
    └── algo_bench.rs
```

### 参考资料

- [OCCT BRepAlgoAPI](https://dev.opencascade.org/doc/refman/html/package_brepalgoapi.html) - 布尔运算
- [OCCT BRepFilletAPI](https://dev.opencascade.org/doc/refman/html/package_brepfilletapi.html) - 圆角倒角
- [OCCT BRepOffsetAPI](https://dev.opencascade.org/doc/refman/html/package_brepoffsetapi.html) - 偏移扫掠
- [CGAL Polygon Mesh Processing](https://doc.cgal.org/latest/Polygon_mesh_processing/index.html) - 网格布尔运算


