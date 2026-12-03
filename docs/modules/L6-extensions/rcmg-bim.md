# rcmg-bim 模块规格

> 层级：L6 - 领域扩展层
> 状态：未实现
> 最后更新：2026-04-26


### 模块定位
提供BIM（建筑信息模型）功能，包括建筑元素、空间分析、碰撞检测，支持建筑设计和施工。

### 要实现的功能

#### 建筑元素
```rust
pub enum BuildingElement {
    Wall { start: Point3<f64>, end: Point3<f64>, height: f64, thickness: f64 },
    Slab { boundary: Vec<Point3<f64>>, thickness: f64 },
    Column { position: Point3<f64>, height: f64, section: CrossSection },
    Beam { start: Point3<f64>, end: Point3<f64>, section: CrossSection },
    Door { position: Point3<f64>, width: f64, height: f64 },
    Window { position: Point3<f64>, width: f64, height: f64 },
}

pub struct Building {
    pub elements: Vec<BuildingElement>,
    pub floors: Vec<Floor>,
}

impl Building {
    pub fn add_element(&mut self, element: BuildingElement);
    pub fn to_mesh(&self) -> TriMesh<f64>;
}
```

#### 空间分析
```rust
pub fn compute_floor_area(floor: &Floor) -> f64;
pub fn compute_volume(building: &Building) -> f64;
pub fn analyze_sight_lines(building: &Building, viewpoint: Point3<f64>) -> Vec<Line3<f64>>;
pub fn compute_natural_lighting(building: &Building) -> Vec<f64>;
```

#### 碰撞检测
```rust
pub fn check_element_collision(building: &Building) -> Vec<(usize, usize)>;
pub fn check_clearance(building: &Building, min_clearance: f64) -> Vec<(usize, usize)>;
```

#### IFC导入导出
```rust
pub fn import_ifc(path: &str) -> Result<Building, IFCError>;
pub fn export_ifc(building: &Building, path: &str) -> Result<(), IFCError>;
```

### 拥有的能力
- 建筑元素：墙、板、柱、梁、门、窗
- 空间分析：面积、体积、视线分析、采光分析
- 碰撞检测：元素碰撞、净空检查
- IFC支持：IFC导入导出
- 参数化设计：参数驱动的建筑元素

### 边界

**做什么**：
- 实现BIM建筑元素
- 提供空间分析和碰撞检测
- 支持IFC格式

**不做什么**：
- 不实现BIM界面（由上层实现）
- 不处理结构分析（由专门软件实现）
- 不实现施工模拟（由专门软件实现）

**依赖**：
- rcmg-core、rcmg-geometry、rcmg-mesh、rcmg-algo、rcmg-collision

**被依赖**：
- BIM软件、建筑设计应用

### 文件结构

```
rcmg-bim/
├── Cargo.toml
├── src/
│   ├── lib.rs
│   ├── element/
│   │   ├── mod.rs
│   │   ├── wall.rs
│   │   ├── slab.rs
│   │   ├── column.rs
│   │   └── beam.rs
│   ├── analysis/
│   │   ├── mod.rs
│   │   ├── area.rs
│   │   └── lighting.rs
│   ├── collision.rs
│   └── ifc/
│       ├── mod.rs
│       ├── import.rs
│       └── export.rs
└── tests/
    └── bim_test.rs
```


