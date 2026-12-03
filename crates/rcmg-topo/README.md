# rcmg-topo

拓扑结构模块 - 提供 B-Rep（边界表示）拓扑数据结构和操作。

## 概述

rcmg-topo 实现了完整的 B-Rep 拓扑系统，用于表示和操作三维实体的边界表示。该模块提供了拓扑元素（顶点、边、面、壳、实体）、欧拉操作、拓扑验证和修复功能。

## 核心功能

### 1. B-Rep 拓扑元素

```rust
use rcmg_topo::{BRep, Vertex, Edge, Face};
use rcmg_core::XYZ;

// 创建 B-Rep 拓扑
let mut brep = BRep::new();

// 添加顶点
let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
let v2 = brep.add_vertex(XYZ::new(0.0, 1.0, 0.0));

// 添加边
let e0 = brep.add_edge(v0, v1);
let e1 = brep.add_edge(v1, v2);
let e2 = brep.add_edge(v2, v0);

// 添加面
let face = brep.add_face(vec![e0, e1, e2]);
```

### 2. 欧拉操作

欧拉操作是构造和修改 B-Rep 拓扑的基本操作，保证拓扑的有效性。

```rust
use rcmg_topo::BRep;
use rcmg_core::XYZ;

let mut brep = BRep::new();
let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));

// MEV (Make Edge Vertex): 创建边和顶点
let (v1, e0) = brep.make_edge_vertex(v0, XYZ::new(1.0, 0.0, 0.0));

// MEF (Make Edge Face): 创建边和面
let v2 = brep.add_vertex(XYZ::new(0.0, 1.0, 0.0));
let e1 = brep.add_edge(v1, v2);
let e2 = brep.add_edge(v2, v0);
let (e3, face) = brep.make_edge_face(v0, v1, vec![e1, e2]);

// KEV (Kill Edge Vertex): 删除边和顶点
brep.kill_edge_vertex(e0);

// KEF (Kill Edge Face): 删除边和面
brep.kill_edge_face(e3);
```

### 3. 拓扑层次结构

```rust
use rcmg_topo::{Shell, Solid, Compound};

// 创建壳（Shell）- 面的集合
let mut shell = Shell::new();
shell.add_face(face0);
shell.add_face(face1);

// 创建实体（Solid）- 壳的集合
let mut solid = Solid::new();
solid.add_shell(shell);

// 创建复合体（Compound）- 实体的集合
let mut compound = Compound::new();
compound.add_solid(solid);
```

### 4. 拓扑验证和修复

```rust
use rcmg_topo::{TopologyValidator, TopologyRepairer};

// 验证拓扑
let validator = TopologyValidator::new();
let errors = validator.validate(&brep);

if !errors.is_empty() {
    println!("发现 {} 个拓扑错误", errors.len());
    
    // 自动修复
    let repairer = TopologyRepairer::new();
    let suggestions = repairer.suggest_repairs(&brep, &errors);
    
    for suggestion in suggestions {
        println!("修复建议: {:?}", suggestion);
    }
}
```

### 5. 点分类

```rust
use rcmg_topo::{classify_point, PointLocation};
use rcmg_core::XYZ;

let point = XYZ::new(0.5, 0.5, 0.5);
let location = classify_point(&brep, &point);

match location {
    PointLocation::Inside => println!("点在实体内部"),
    PointLocation::Outside => println!("点在实体外部"),
    PointLocation::OnBoundary => println!("点在边界上"),
}
```

## API 参考

### 拓扑元素

- `Vertex`: 拓扑顶点，包含几何位置和关联的边
- `Edge`: 拓扑边，连接两个顶点，关联左右两个面
- `Face`: 拓扑面，由外环和内环（孔）组成
- `Shell`: 壳，面的集合
- `Solid`: 实体，壳的集合
- `Compound`: 复合体，实体的集合

### 欧拉操作

- `make_edge_vertex(from, position)`: MEV - 创建边和顶点
- `make_edge_face(v1, v2, edges)`: MEF - 创建边和面
- `kill_edge_vertex(edge)`: KEV - 删除边和顶点
- `kill_edge_face(edge)`: KEF - 删除边和面

### 拓扑验证

- `TopologyValidator::validate(&brep)`: 验证拓扑有效性
- `TopologyRepairer::suggest_repairs(&brep, &errors)`: 生成修复建议
- `ValidationError`: 拓扑错误类型
- `RepairSuggestion`: 修复建议类型

### 拓扑构建

- `TopologyBuilder`: 拓扑构建器，提供高级构建接口
- `TopologyMesh`: 从网格构建拓扑
- `TopologyValidation`: 拓扑验证工具

### 点分类

- `classify_point(&brep, &point)`: 判断点相对于实体的位置
- `PointLocation`: 点位置枚举（Inside/Outside/OnBoundary）

## 设计原则

### 1. B-Rep 拓扑表示

B-Rep（Boundary Representation）通过边界表示实体：
- 顶点（Vertex）：0 维元素，表示几何位置
- 边（Edge）：1 维元素，连接两个顶点
- 面（Face）：2 维元素，由边环组成
- 壳（Shell）：面的集合，形成封闭或开放的表面
- 实体（Solid）：壳的集合，表示三维实体

### 2. 欧拉操作

欧拉操作保证拓扑的有效性，满足欧拉公式：V - E + F = 2(1 - g)
- MEV/KEV：修改顶点和边的数量
- MEF/KEF：修改边和面的数量
- 所有操作保持拓扑不变量

### 3. 拓扑验证

验证拓扑的有效性：
- 流形检查：每条边最多关联两个面
- 方向一致性：相邻面的边方向相反
- 封闭性检查：壳是否封闭
- 欧拉公式验证

## 依赖关系

- `rcmg-core`: 核心数学类型（XYZ, Mat3, Quat）
- `rcmg-traits`: 标量 trait（FloatScalar, SignedScalar）
- `rcmg-geometry`: 几何图元（Point3, Vec3, Plane）
- `rcmg-curve`: 曲线类型（用于边的几何表示）
- `rcmg-surface`: 曲面类型（用于面的几何表示）
- `rcmg-spatial`: 空间索引（用于加速点分类）

## 特性标志

- `std`（默认启用）：启用标准库支持
- 禁用 `std` 后，模块可在 `no_std` 环境中使用

## 示例

### 构建立方体拓扑

```rust
use rcmg_topo::BRep;
use rcmg_core::XYZ;

fn build_cube() -> BRep {
    let mut brep = BRep::new();
    
    // 添加 8 个顶点
    let v0 = brep.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v1 = brep.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let v2 = brep.add_vertex(XYZ::new(1.0, 1.0, 0.0));
    let v3 = brep.add_vertex(XYZ::new(0.0, 1.0, 0.0));
    let v4 = brep.add_vertex(XYZ::new(0.0, 0.0, 1.0));
    let v5 = brep.add_vertex(XYZ::new(1.0, 0.0, 1.0));
    let v6 = brep.add_vertex(XYZ::new(1.0, 1.0, 1.0));
    let v7 = brep.add_vertex(XYZ::new(0.0, 1.0, 1.0));
    
    // 添加 12 条边
    let e0 = brep.add_edge(v0, v1);
    let e1 = brep.add_edge(v1, v2);
    let e2 = brep.add_edge(v2, v3);
    let e3 = brep.add_edge(v3, v0);
    // ... 其他边
    
    // 添加 6 个面
    let bottom = brep.add_face(vec![e0, e1, e2, e3]);
    // ... 其他面
    
    brep
}
```

### 拓扑修复

```rust
use rcmg_topo::{TopologyValidator, TopologyRepairer};

fn repair_topology(brep: &mut BRep) {
    let validator = TopologyValidator::new();
    let errors = validator.validate(brep);
    
    if errors.is_empty() {
        println!("拓扑有效");
        return;
    }
    
    let repairer = TopologyRepairer::new();
    let suggestions = repairer.suggest_repairs(brep, &errors);
    
    for suggestion in suggestions {
        match suggestion {
            RepairSuggestion::RemoveDegenerateEdge(edge) => {
                brep.remove_edge(edge);
            }
            RepairSuggestion::FlipEdgeOrientation(edge) => {
                brep.flip_edge(edge);
            }
            // ... 其他修复操作
        }
    }
}
```

## 性能考虑

- 使用索引而非指针，避免生命周期问题
- 拓扑操作的时间复杂度通常为 O(1) 或 O(n)
- 点分类使用空间索引加速，复杂度为 O(log n)
- 支持 `no_std` 环境，适用于嵌入式系统

## 参考资料

- Mäntylä, M. (1988). *An Introduction to Solid Modeling*
- Hoffmann, C. M. (1989). *Geometric and Solid Modeling*
- OpenCASCADE Technology (OCCT) - TopoDS 模块
- CGAL - 3D Polyhedral Surface 包
