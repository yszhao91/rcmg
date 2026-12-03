# rcmg-cad

CAD 建模适配层，提供工程建模工具和文件 IO。

## 模块概述

rcmg-cad 为 CAD 软件提供工程建模工具，包括特征操作（拉伸、旋转、扫掠、放样、圆角、倒角）、工程测量（体积、面积、质心、惯性矩）、几何约束求解器和文件 IO（STEP、IGES、OBJ）。

**代码规模**: 6,865 行  
**测试数量**: 181 个  
**测试密度**: 2.64%  
**依赖模块**: rcmg-core, rcmg-geometry, rcmg-curve, rcmg-surface, rcmg-algo

## 核心功能

### 1. 特征操作

#### 拉伸 (Extrude)

```rust
use rcmg_cad::features::extrude;
use rcmg_core::XYZ;

// 拉伸轮廓
let profile = vec![...];  // 2D 轮廓点
let direction = XYZ::new(0.0, 0.0, 10.0);
let result = extrude(&profile, direction);
```

#### 旋转 (Revolve)

```rust
use rcmg_cad::features::revolve;

// 旋转轮廓
let axis = XYZ::new(0.0, 1.0, 0.0);
let angle = std::f32::consts::PI * 2.0;
let result = revolve(&profile, axis, angle);
```

#### 扫掠 (Sweep)

```rust
use rcmg_cad::sweep::{sweep, SweepParams};

// 沿路径扫掠
let profile = vec![...];
let path = vec![...];
let params = SweepParams::default();
let result = sweep(&profile, &path, &params);
```

#### 放样 (Loft)

```rust
use rcmg_cad::loft::{loft, LoftParams};

// 多截面放样
let sections = vec![section1, section2, section3];
let params = LoftParams::default();
let result = loft(&sections, &params);
```

#### 圆角 (Fillet)

```rust
use rcmg_cad::fillet::{fillet_edge, FilletParams};

// 边圆角
let params = FilletParams {
    radius: 0.5,
    fillet_type: FilletType::ConstantRadius,
    segments: 8,
};
let result = fillet_edge(p0, p1, p2, &params);
```

#### 倒角 (Chamfer)

```rust
use rcmg_cad::chamfer::{chamfer_edge, ChamferParams, ChamferMode};

// 边倒角
let params = ChamferParams {
    distance: 0.5,
    mode: ChamferMode::Symmetric,
    segments: 1,
};
let result = chamfer_edge(v0, v1, v2, &params);
```

### 2. 工程测量

```rust
use rcmg_cad::measurement::{
    compute_volume,
    compute_surface_area,
    compute_centroid,
    compute_inertia,
};

// 体积计算
let volume = compute_volume(&vertices, &faces);

// 表面积计算
let area = compute_surface_area(&vertices, &faces);

// 质心计算
let centroid = compute_centroid(&vertices, &faces);

// 惯性矩计算
let inertia = compute_inertia(&vertices, &faces);
```

### 3. 几何约束求解器

```rust
use rcmg_cad::constraints::{ConstraintSolver, Constraint};

// 创建约束求解器
let mut solver = ConstraintSolver::new();

// 添加约束
solver.add_constraint(Constraint::Distance { p1, p2, distance: 10.0 });
solver.add_constraint(Constraint::Parallel { l1, l2 });
solver.add_constraint(Constraint::Perpendicular { l1, l2 });

// 求解
let result = solver.solve(tolerance, max_iterations);
```

### 4. 文件 IO

#### STEP 文件

```rust
use rcmg_cad::step::{StepFile, StepEntity};

// 读取 STEP 文件
let step = StepFile::read("model.step")?;

// 写入 STEP 文件
let mut step = StepFile::new();
step.add_entity(StepEntity::Point(p));
step.write("output.step")?;
```

#### IGES 文件

```rust
use rcmg_cad::iges::{IgesFile, IgesEntity};

// 读取 IGES 文件
let iges = IgesFile::read("model.iges")?;

// 写入 IGES 文件
let mut iges = IgesFile::new();
iges.add_entity(IgesEntity::Line(start, end));
iges.write("output.iges")?;
```

#### OBJ 文件

```rust
use rcmg_cad::obj::ObjFile;

// 读取 OBJ 文件
let obj = ObjFile::read("model.obj")?;

// 写入 OBJ 文件
let mut obj = ObjFile::new();
obj.add_vertex(v);
obj.add_face(face);
obj.write("output.obj")?;
```

#### STL 文件

```rust
use rcmg_cad::stl::StlFile;

// 读取 STL 文件
let stl = StlFile::read("model.stl")?;

// 写入 STL 文件（二进制）
let mut stl = StlFile::new();
stl.add_triangle(tri);
stl.write_binary("output.stl")?;
```

## 核心类型

### 特征操作

- `ExtrudeResult`: 拉伸结果
- `RevolveResult`: 旋转结果
- `SweepResult`: 扫掠结果
- `LoftResult`: 放样结果
- `FilletParams`: 圆角参数
- `ChamferParams`: 倒角参数

### 测量结果

- `MeasurementResult`: 测量结果（体积、面积、质心、惯性矩）

### 约束类型

- `Constraint`: 几何约束（距离、平行、垂直、同心等）
- `ConstraintSolver`: 约束求解器

### 文件格式

- `StepFile`: STEP 文件（ISO 10303）
- `IgesFile`: IGES 文件
- `ObjFile`: Wavefront OBJ 文件
- `StlFile`: STL 文件（ASCII/Binary）

## 使用场景

### 参数化建模

```rust
// 创建参数化零件
let base = extrude(&profile, XYZ::new(0.0, 0.0, height));
let hole = revolve(&circle, axis, 2.0 * PI);
let filleted = fillet_edges(&base, &edges, radius);
```

### 工程分析

```rust
// 计算零件属性
let volume = compute_volume(&vertices, &faces);
let mass = volume * density;
let centroid = compute_centroid(&vertices, &faces);
let inertia = compute_inertia(&vertices, &faces);
```

### CAD 数据交换

```rust
// STEP 导入导出
let step = StepFile::read("input.step")?;
let geometry = step.extract_geometry();
// ... 处理几何 ...
let output = StepFile::from_geometry(&geometry);
output.write("output.step")?;
```

## 性能特性

| 操作 | 时间复杂度 | 说明 |
|------|-----------|------|
| 拉伸 | O(n) | n 为轮廓点数 |
| 旋转 | O(n·m) | n 为轮廓点数，m 为旋转细分数 |
| 扫掠 | O(n·m) | n 为轮廓点数，m 为路径点数 |
| 放样 | O(n·m) | n 为截面数，m 为每截面点数 |
| 圆角 | O(n·s) | n 为边数，s 为细分数 |
| 体积计算 | O(f) | f 为面数 |
| 约束求解 | O(k·c) | k 为迭代次数，c 为约束数 |

## 测试覆盖

当前测试数量: **181 个**  
测试密度: **2.64%**

### 测试分布

- 特征操作: 60+ 个测试
- 工程测量: 30+ 个测试
- 约束求解: 40+ 个测试
- 文件 IO: 50+ 个测试

**测试质量**: 良好，接近目标 3%

## 已知限制

1. **布尔运算**: 仅支持 BSP 树方法，不支持边界表示（B-Rep）
2. **约束求解**: 仅支持 2D 草图约束，3D 装配约束未实现
3. **文件格式**: STEP/IGES 仅支持基本几何实体，不支持完整 B-Rep
4. **特征历史**: 不支持特征树和参数化历史记录
5. **装配**: 缺少装配约束和运动仿真

## 参考资料

- ISO 10303 (STEP) - 产品数据表示与交换标准
- IGES 5.3 Specification - 初始图形交换规范
- **Geometric Modeling** (Mortenson) - 几何建模理论
- **CAD/CAM Theory and Practice** (Zeid) - CAD/CAM 实践

## 相关模块

- [rcmg-geometry](../rcmg-geometry/README.md) - 几何基础
- [rcmg-curve](../rcmg-curve/README.md) - 曲线数学
- [rcmg-surface](../rcmg-surface/README.md) - 曲面数学
- [rcmg-algo](../rcmg-algo/README.md) - 几何算法（布尔运算）

## 许可证

MIT OR Apache-2.0
