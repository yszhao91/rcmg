# rcmg-surface

曲面数学模块，提供 NURBS 曲面、细分曲面和隐式曲面的定义与操作。

## 模块概述

rcmg-surface 实现了 CAD 系统和计算机图形学中常用的参数曲面类型，包括 NURBS 曲面、Coons 曲面和隐式曲面（SDF）。模块提供了曲面求值、法线计算、曲率分析、UV 映射等核心操作。

**代码规模**: 1,195 行  
**测试数量**: 1 个  
**测试密度**: 0.08%  
**依赖模块**: rcmg-core, rcmg-traits, rcmg-linalg, rcmg-curve

## 核心功能

### 1. NURBS 曲面

非均匀有理 B 样条曲面，CAD 系统的标准曲面表示。

```rust
use rcmg_surface::NurbsSurface;
use rcmg_core::XYZ;

// 创建 NURBS 曲面
let control_points = vec![...];  // m × n 控制点网格
let weights = vec![...];         // 权重
let u_knots = vec![...];         // U 方向节点向量
let v_knots = vec![...];         // V 方向节点向量
let u_degree = 3;
let v_degree = 3;

let surface = NurbsSurface::new(
    control_points,
    weights,
    u_knots,
    v_knots,
    u_degree,
    v_degree,
);

// 曲面求值
let point = surface.evaluate(0.5, 0.5);
let normal = surface.normal(0.5, 0.5);
```

### 2. 曲面操作

```rust
use rcmg_surface::operations::{offset_surface, project_point_to_surface};

// 曲面偏移
let offset = offset_surface(&surface, distance, samples_u, samples_v);

// 点到曲面投影
let point = XYZ::new(1.0, 2.0, 3.0);
let (u, v, projected, distance) = project_point_to_surface(
    &surface,
    point,
    tolerance,
    max_iterations,
);
```

### 3. 曲面分析

```rust
use rcmg_surface::analysis::{SurfaceCurvature, evaluate_surface_quality};

// 曲率分析
let curvature = surface.curvature(u, v);
println!("高斯曲率: {}", curvature.gaussian);
println!("平均曲率: {}", curvature.mean);

// 质量评估
let quality = evaluate_surface_quality(&surface, samples);
```

## 核心类型

### NurbsSurface

NURBS 曲面的完整实现。

**核心方法**:
- `evaluate(u, v)`: 曲面求值
- `normal(u, v)`: 法向量计算
- `tangent_u(u, v)`: U 方向切向量
- `tangent_v(u, v)`: V 方向切向量
- `curvature(u, v)`: 曲率分析

### SurfaceOperations

曲面操作的统一接口。

**核心方法**:
- `offset_surface()`: 曲面偏移
- `intersect_surfaces()`: 曲面求交
- `project_point_to_surface()`: 点投影
- `trim_surface()`: 曲面裁剪

### SurfaceAnalysis

曲面分析工具。

**核心方法**:
- `curvature()`: 曲率计算（高斯曲率、平均曲率）
- `parameterize_points()`: 点集参数化
- `evaluate_surface_quality()`: 质量评估

## 使用场景

### CAD 建模

```rust
// 创建自由曲面
let surface = NurbsSurface::new(...);

// 偏移曲面（壳体）
let shell = offset_surface(&surface, thickness, 50, 50);

// 曲面求交（布尔运算）
let intersections = intersect_surfaces(&surface1, &surface2, tolerance);
```

### 曲面重建

```rust
// 从点云拟合曲面
let points = vec![...];
let (u_params, v_params) = parameterize_points(&points);
let surface = fit_surface(&points, u_params, v_params, degree_u, degree_v);
```

### 质量检查

```rust
// 评估曲面质量
let quality = evaluate_surface_quality(&surface, 100);
println!("连续性: {:?}", quality.continuity);
println!("曲率变化: {}", quality.curvature_variation);
```

## 性能特性

| 操作 | 时间复杂度 | 说明 |
|------|-----------|------|
| NURBS 求值 | O(p²q²) | p, q 为 U, V 方向阶数 |
| 法向量计算 | O(p²q²) | 基于偏导数 |
| 曲率计算 | O(p²q²) | 基于二阶导数 |
| 曲面偏移 | O(mn) | m, n 为采样点数 |
| 点投影 | O(k·log(1/ε)) | k 为迭代次数 |

## 测试覆盖

当前测试数量: **1 个**  
测试密度: **0.08%**

**改进建议**: 测试严重不足，需增加 30+ 个测试覆盖：
- NURBS 曲面求值
- 法向量和切向量计算
- 曲率分析
- 曲面操作（偏移、求交、投影）
- 边界条件和数值稳定性

## 已知限制

1. **曲面求交**: 仅支持参数曲面，不支持隐式曲面
2. **曲面偏移**: 使用采样点近似，不保证精确偏移
3. **曲面拟合**: 缺少从点云拟合曲面的功能
4. **细分曲面**: 未实现 Catmull-Clark、Loop 等细分算法
5. **曲面裁剪**: 裁剪功能不完整

## 参考资料

- **The NURBS Book** (Piegl & Tiller) - NURBS 曲面权威教材
- **Curves and Surfaces for CAGD** (Farin) - 曲面设计基础
- ISO 10303-42 (STEP) - 曲面几何定义

## 相关模块

- [rcmg-curve](../rcmg-curve/README.md) - 曲线数学（曲面的基础）
- [rcmg-cad](../rcmg-cad/README.md) - CAD 建模（使用曲面）
- [rcmg-mesh](../rcmg-mesh/README.md) - 网格处理（曲面细分）

## 许可证

MIT OR Apache-2.0
