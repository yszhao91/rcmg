# rcmg-constraints 模块规格

> 层级：L4 - 高级算法层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供约束求解器，包括几何约束、物理约束、运动约束，支持参数化设计和装配约束。

### 要实现的功能

#### 7.1 约束类型 [P0]

```rust
// src/constraint.rs

/// 几何约束基类
///
/// # 参考
/// - FreeCAD: `Sketcher::Constraint`
#[derive(Debug, Clone)]
pub enum GeometricConstraint {
    /// 重合约束：两点重合
    Coincident(usize, usize),
    
    /// 距离约束：两点间距离
    Distance(usize, usize, f64),
    
    /// 角度约束：两线段夹角
    Angle(usize, usize, f64),
    
    /// 平行约束：两线段平行
    Parallel(usize, usize),
    
    /// 垂直约束：两线段垂直
    Perpendicular(usize, usize),
    
    /// 相切约束：曲线相切
    Tangent(usize, usize),
    
    /// 同心约束：两圆同心
    Concentric(usize, usize),
    
    /// 相等约束：长度或半径相等
    Equal(usize, usize),
    
    /// 对称约束：关于轴对称
    Symmetric(usize, usize, usize),
    
    /// 水平约束：线段水平
    Horizontal(usize),
    
    /// 垂直约束：线段垂直
    Vertical(usize),
    
    /// 固定约束：点固定
    Fixed(usize),
}

impl GeometricConstraint {
    pub fn constraint_type(&self) -> ConstraintType;
    pub fn entities(&self) -> Vec<usize>;
    pub fn parameter(&self) -> Option<f64>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConstraintType {
    Coincident,
    Distance,
    Angle,
    Parallel,
    Perpendicular,
    Tangent,
    Concentric,
    Equal,
    Symmetric,
    Horizontal,
    Vertical,
    Fixed,
}
```

#### 7.2 约束求解器 [P0]

```rust
// src/solver.rs

/// 约束求解器
///
/// 使用数值优化求解几何约束系统
///
/// # 参考
/// - FreeCAD: `GCS::System`
/// - SolveSpace: Constraint solver
pub struct ConstraintSolver {
    constraints: Vec<GeometricConstraint>,
    variables: Vec<f64>,
    entities: Vec<Entity>,
}

#[derive(Debug, Clone)]
pub enum Entity {
    Point2D(usize, usize),      // (x_var, y_var)
    Point3D(usize, usize, usize), // (x_var, y_var, z_var)
    Line2D(usize, usize),       // (point1, point2)
    Circle2D(usize, usize),     // (center, radius_var)
    Arc2D(usize, usize, usize, usize), // (center, radius, start_angle, end_angle)
}

impl ConstraintSolver {
    pub fn new() -> Self;
    
    /// 添加变量
    pub fn add_variable(&mut self, initial_value: f64) -> usize;
    
    /// 添加实体
    pub fn add_entity(&mut self, entity: Entity) -> usize;
    
    /// 添加约束
    pub fn add_constraint(&mut self, constraint: GeometricConstraint) -> Result<(), ConstraintError>;
    
    /// 求解约束系统
    pub fn solve(&mut self) -> Result<SolveResult, ConstraintError>;
    
    /// 获取变量值
    pub fn get_variable(&self, index: usize) -> f64;
    
    /// 获取所有变量
    pub fn get_variables(&self) -> &[f64];
    
    /// 检查约束是否满足
    pub fn check_constraints(&self) -> Vec<(usize, f64)>;
    
    /// 计算自由度
    pub fn degrees_of_freedom(&self) -> i32;
}

#[derive(Debug, Clone)]
pub struct SolveResult {
    pub success: bool,
    pub iterations: usize,
    pub residual: f64,
    pub status: SolveStatus,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolveStatus {
    Converged,
    MaxIterations,
    Diverged,
    Underconstrained,
    Overconstrained,
}
```

#### 7.3 装配约束 [P1]
```rust
pub enum GeometricConstraint {
    Distance(usize, usize, f64),
    Angle(usize, usize, f64),
    Parallel(usize, usize),
    Perpendicular(usize, usize),
    Coincident(usize, usize),
    Tangent(usize, usize),
    Concentric(usize, usize),
    Horizontal(usize),
    Vertical(usize),
}

pub struct ConstraintSolver {
    constraints: Vec<GeometricConstraint>,
    variables: Vec<f64>,
}

impl ConstraintSolver {
    pub fn new() -> Self;
    pub fn add_constraint(&mut self, c: GeometricConstraint);
    pub fn solve(&mut self) -> Result<(), ConstraintError>;
    pub fn get_variables(&self) -> &[f64];
}
```

#### 装配约束
```rust
pub enum AssemblyConstraint {
    Mate(usize, usize),
    Align(usize, usize),
    Insert(usize, usize),
    Angle(usize, usize, f64),
    Distance(usize, usize, f64),
}

pub struct AssemblySolver {
    parts: Vec<Part>,
    constraints: Vec<AssemblyConstraint>,
}

impl AssemblySolver {
    pub fn new() -> Self;
    pub fn add_part(&mut self, part: Part) -> usize;
    pub fn add_constraint(&mut self, c: AssemblyConstraint);
    pub fn solve(&mut self) -> Result<Vec<Transform3>, AssemblyError>;
}
```

#### 7.4 运动约束 [P1]
```rust
pub enum KinematicConstraint {
    Revolute(usize, usize, Vector3<f64>),
    Prismatic(usize, usize, Vector3<f64>),
    Cylindrical(usize, usize, Vector3<f64>),
    Spherical(usize, usize),
    Planar(usize, usize, Vector3<f64>),
}

pub struct KinematicSolver {
    joints: Vec<KinematicConstraint>,
    dof: usize,
}

impl KinematicSolver {
    pub fn new() -> Self;
    pub fn add_joint(&mut self, joint: KinematicConstraint);
    pub fn compute_dof(&self) -> usize;
    pub fn solve_ik(&self, target: &Transform3) -> Result<Vec<f64>, IKError>;
}
```

#### 7.5 自由度分析 [P1]

```rust
// src/dof.rs

/// 自由度分析器
pub struct DOFAnalyzer {
    solver: ConstraintSolver,
}

impl DOFAnalyzer {
    pub fn new(solver: ConstraintSolver) -> Self;
    
    /// 计算系统自由度
    /// DOF = 变量数 - 独立约束数
    pub fn compute_dof(&self) -> i32;
    
    /// 检测约束冗余
    pub fn detect_redundant_constraints(&self) -> Vec<usize>;
    
    /// 检测欠约束
    pub fn is_underconstrained(&self) -> bool;
    
    /// 检测过约束
    pub fn is_overconstrained(&self) -> bool;
    
    /// 检测冲突约束
    pub fn detect_conflicting_constraints(&self) -> Vec<(usize, usize)>;
}
```

### 拥有的能力
- 几何约束：重合、距离、角度、平行、垂直、相切、同心、相等、对称 [P0]
- 约束求解：数值优化、牛顿法、Levenberg-Marquardt [P0]
- 装配约束：配合、对齐、插入、角度、距离 [P1]
- 运动约束：转动副、移动副、圆柱副、球副、平面副 [P1]
- 自由度分析：DOF 计算、约束冗余检测、欠约束检测、过约束检测 [P1]
- 约束图：连通分量、拓扑排序、循环依赖检测 [P1]

### 边界

**做什么**：
- 实现约束求解器
- 提供几何约束和装配约束
- 支持参数化设计和运动学约束

**不做什么**：
- 不实现CAD建模（由 rcmg-cad 实现）
- 不处理动力学约束（由 rcmg-physics 实现）
- 不实现UI交互（由上层实现）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-optim、rcmg-linalg

**被依赖**：
- rcmg-cad、rcmg-robot、rcmg-bim

### 文件结构

```
rcmg-constraints/
├── Cargo.toml
├── src/
│   ├── lib.rs                  # 模块入口
│   ├── constraint.rs           # 约束类型 [P0]
│   ├── solver.rs               # 约束求解器 [P0]
│   ├── geometric/
│   │   ├── mod.rs              # 几何约束 [P0]
│   │   ├── coincident.rs       # 重合约束
│   │   ├── distance.rs         # 距离约束
│   │   ├── angle.rs            # 角度约束
│   │   ├── parallel.rs         # 平行约束
│   │   ├── perpendicular.rs    # 垂直约束
│   │   ├── tangent.rs          # 相切约束
│   │   ├── equal.rs            # 相等约束
│   │   └── symmetric.rs        # 对称约束
│   ├── assembly/
│   │   ├── mod.rs              # 装配约束 [P1]
│   │   ├── mate.rs             # 配合约束
│   │   └── align.rs            # 对齐约束
│   ├── kinematic/
│   │   ├── mod.rs              # 运动约束 [P1]
│   │   ├── joint.rs            # 关节约束
│   │   └── ik.rs               # 逆运动学
│   ├── dof.rs                  # 自由度分析 [P1]
│   └── graph.rs                # 约束图 [P1]
├── tests/
│   ├── geometric_test.rs
│   ├── solver_test.rs
│   ├── assembly_test.rs
│   └── constraints_test.rs
└── benches/
    └── solver_bench.rs
```

### 参考资料

- [FreeCAD Sketcher](https://github.com/FreeCAD/FreeCAD/tree/master/src/Mod/Sketcher) - 约束求解器
- [SolveSpace](https://github.com/solvespace/solvespace) - 参数化 CAD
- [PlaneGCS](https://github.com/FreeCAD/FreeCAD/tree/master/src/Mod/Sketcher/App/planegcs) - 几何约束求解器


