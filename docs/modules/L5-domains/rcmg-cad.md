# rcmg-cad 模块规格

> 层级：L5 - 领域适配层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供CAD建模功能，包括草图、特征、装配、工程图，支持参数化设计。

## 类型系统

rcmg-cad 直接使用 rcmg-core 的基础数学类型：

```rust
// src/lib.rs
pub use rcmg_core::{Vec2, Vec3, Vec4, Mat3, Mat4, Quat, Transform};
```

**设计原则**：
- ✅ 直接使用 rcmg-core 的类型
- ✅ 使用 rcmg-geometry 的工程语义类型（Point3, Direction3, Axis）
- ✅ 提供领域专用的高层抽象（Sketch, Feature, Assembly）
- ❌ 不重复定义基础数学类型
- ❌ 不包装基础类型

详见：[类型系统分析](../../TYPE_SYSTEM_ANALYSIS.md)

### 要实现的功能

#### 草图
```rust
use rcmg_core::Vec2;
use rcmg_geometry::{Plane, Point2};

pub struct Sketch {
    pub plane: Plane,
    pub entities: Vec<SketchEntity>,
    pub constraints: Vec<GeometricConstraint>,
}

pub enum SketchEntity {
    Line(Point2<f64>, Point2<f64>),
    Arc(Point2<f64>, f64, f64, f64),
    Circle(Point2<f64>, f64),
    Spline(Vec<Point2<f64>>),
}

impl Sketch {
    pub fn add_entity(&mut self, entity: SketchEntity);
    pub fn add_constraint(&mut self, constraint: GeometricConstraint);
    pub fn solve(&mut self) -> Result<(), SketchError>;
}
```

#### 特征
```rust
use rcmg_core::Vec3;
use rcmg_geometry::{Line3, Direction3};
use rcmg_curve::Curve;
use rcmg_topo::BRep;

pub enum Feature {
    Extrude { sketch: Sketch, distance: f64 },
    Revolve { sketch: Sketch, axis: Line3<f64>, angle: f64 },
    Loft { profiles: Vec<Sketch> },
    Sweep { profile: Sketch, path: Box<dyn Curve<f64>> },
    Fillet { edges: Vec<usize>, radius: f64 },
    Chamfer { edges: Vec<usize>, distance: f64 },
    Shell { faces: Vec<usize>, thickness: f64 },
    Pattern { feature: Box<Feature>, count: usize, spacing: f64 },
}

pub struct Part {
    pub features: Vec<Feature>,
    pub brep: BRep<f64>,
}

impl Part {
    pub fn add_feature(&mut self, feature: Feature) -> Result<(), CADError>;
    pub fn rebuild(&mut self) -> Result<(), CADError>;
}
```

**使用示例**：

```rust
use rcmg_cad::{Sketch, Feature, Part, Vec2, Vec3};
use rcmg_geometry::{Point2, Direction3};

// 创建草图
let mut sketch = Sketch::new(Plane::xy());
sketch.add_entity(SketchEntity::Line(
    Point2::new(0.0, 0.0),
    Point2::new(10.0, 0.0)
));

// 创建拉伸特征
let extrude = Feature::Extrude {
    sketch,
    distance: 5.0,
};

// 添加到零件
let mut part = Part::new();
part.add_feature(extrude)?;
```

#### 装配
```rust
use rcmg_core::Transform;

pub struct Assembly {
    pub parts: Vec<Part>,
    pub constraints: Vec<AssemblyConstraint>,
    pub transforms: Vec<Transform<f64>>,
}

impl Assembly {
    pub fn add_part(&mut self, part: Part) -> usize;
    pub fn add_constraint(&mut self, constraint: AssemblyConstraint);
    pub fn solve(&mut self) -> Result<(), AssemblyError>;
}
```

#### 工程图
```rust
pub struct Drawing {
    pub views: Vec<DrawingView>,
    pub dimensions: Vec<Dimension>,
}

pub struct DrawingView {
    pub part: Part,
    pub projection: ProjectionType,
    pub scale: f64,
}

pub enum ProjectionType {
    Orthographic,
    Isometric,
    Perspective,
}
```

### 拥有的能力
- 草图：2D草图、几何约束、草图求解
- 特征：拉伸、旋转、放样、扫掠、倒角、圆角、抽壳、阵列
- 装配：零件装配、装配约束、装配求解
- 工程图：视图投影、尺寸标注
- 参数化设计：特征树、历史记录、参数驱动

### 边界

**做什么**：
- 实现CAD建模功能
- 提供草图和特征建模
- 支持装配和工程图

**不做什么**：
- 不实现CAD界面（由上层实现）
- 不处理文件格式（STEP、IGES等，由专门模块实现）
- 不实现CAM功能（由专门模块实现）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-curve、rcmg-surface、rcmg-mesh、rcmg-topo、rcmg-algo、rcmg-constraints

**被依赖**：
- CAD软件、工程设计应用

### 文件结构

```
rcmg-cad/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── sketch/
│   │   ├── mod.rs
│   │   ├── entity.rs
│   │   └── solver.rs
│   ├── feature/
│   │   ├── mod.rs
│   │   ├── extrude.rs
│   │   ├── revolve.rs
│   │   ├── loft.rs
│   │   └── fillet.rs
│   ├── assembly/
│   │   ├── mod.rs
│   │   ├── part.rs
│   │   └── constraint.rs
│   └── drawing/
│       ├── mod.rs
│       ├── view.rs
│       └── dimension.rs
└── tests/
    └── cad_test.rs
```


