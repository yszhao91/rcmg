# rcmg-algo

高级几何算法库 - 提供复杂的几何处理算法，包括布尔运算、偏移、倒角圆角、网格处理等。

## 功能特性

- **布尔运算** - 并集、交集、差集、对称差
- **偏移算法** - 曲线偏移、曲面偏移、实体偏移
- **倒角圆角** - 边倒角、边圆角、可变半径圆角
- **网格处理** - 重网格化、修复、优化、简化
- **拓扑操作** - BSP 树、拓扑验证、边界提取
- **鲁棒性** - 处理退化情况和数值误差

## 快速开始

```rust
use rcmg_algo::{BooleanOp, offset_curve, fillet_edge};
use rcmg_core::XYZ;

// 布尔运算示例（需要具体实现）
// let result = BooleanOp::union(&mesh1, &mesh2)?;

// 曲线偏移
let curve_points = vec![
    XYZ::new(0.0, 0.0, 0.0),
    XYZ::new(1.0, 0.0, 0.0),
    XYZ::new(1.0, 1.0, 0.0),
];
let offset_distance = 0.1;
let offset_curve = offset_curve(&curve_points, offset_distance);

// 边圆角
let radius = 0.5;
// let filleted = fillet_edge(&edge, radius)?;
```

## 核心 API

### 布尔运算

```rust
use rcmg_algo::BooleanOp;

pub enum BooleanOp {
    Union,        // 并集
    Intersection, // 交集
    Difference,   // 差集
    SymDiff,      // 对称差
}

// 执行布尔运算（接口示例）
// let result = BooleanOp::union(&solid1, &solid2)?;
// let result = BooleanOp::intersection(&solid1, &solid2)?;
// let result = BooleanOp::difference(&solid1, &solid2)?;
```

### 偏移算法

```rust
use rcmg_algo::{offset_curve, offset_planar_curve, offset_surface, offset_solid};
use rcmg_core::XYZ;

// 曲线偏移
let points = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];
let offset = offset_curve(&points, 0.1);

// 平面曲线偏移
let planar_offset = offset_planar_curve(&points, 0.1);

// 曲面偏移
// let offset_surf = offset_surface(&surface, 0.1)?;

// 实体偏移
// let offset_solid = offset_solid(&solid, 0.1)?;
```

### 倒角圆角

```rust
use rcmg_algo::{fillet_edge, chamfer_edge, FilletParams, FilletType};

// 边圆角
let radius = 0.5;
// let filleted = fillet_edge(&edge, radius)?;

// 边倒角
let distance = 0.3;
// let chamfered = chamfer_edge(&edge, distance)?;

// 可变半径圆角
// let variable_fillet = variable_radius_fillet(&edge, &radius_function)?;

// 圆角参数
let params = FilletParams {
    radius: 0.5,
    fillet_type: FilletType::Constant,
};
```

### 网格处理

```rust
use rcmg_algo::{Mesh, MeshTriangle, MeshVertex};

// 创建网格
let mut mesh = Mesh::new();

// 添加顶点
let v0 = mesh.add_vertex(MeshVertex::new(0.0, 0.0, 0.0));
let v1 = mesh.add_vertex(MeshVertex::new(1.0, 0.0, 0.0));
let v2 = mesh.add_vertex(MeshVertex::new(0.0, 1.0, 0.0));

// 添加三角形
mesh.add_triangle(MeshTriangle::new(v0, v1, v2));

// 网格操作
// mesh.validate()?;
// mesh.repair()?;
// mesh.optimize()?;
```

## 使用示例

### 示例 1: 曲线偏移

```rust
use rcmg_algo::offset_curve;
use rcmg_core::XYZ;

fn offset_polyline(points: &[XYZ], distance: f64) -> Vec<XYZ> {
    offset_curve(points, distance)
}

let original = vec![
    XYZ::new(0.0, 0.0, 0.0),
    XYZ::new(1.0, 0.0, 0.0),
    XYZ::new(1.0, 1.0, 0.0),
    XYZ::new(0.0, 1.0, 0.0),
];

let offset = offset_polyline(&original, 0.1);
```

### 示例 2: 网格构建

```rust
use rcmg_algo::{Mesh, MeshVertex, MeshTriangle};

fn create_quad_mesh(width: f64, height: f64) -> Mesh {
    let mut mesh = Mesh::new();
    
    // 添加 4 个顶点
    let v0 = mesh.add_vertex(MeshVertex::new(0.0, 0.0, 0.0));
    let v1 = mesh.add_vertex(MeshVertex::new(width, 0.0, 0.0));
    let v2 = mesh.add_vertex(MeshVertex::new(width, height, 0.0));
    let v3 = mesh.add_vertex(MeshVertex::new(0.0, height, 0.0));
    
    // 添加 2 个三角形
    mesh.add_triangle(MeshTriangle::new(v0, v1, v2));
    mesh.add_triangle(MeshTriangle::new(v0, v2, v3));
    
    mesh
}

let mesh = create_quad_mesh(10.0, 5.0);
```

### 示例 3: BSP 树构建

```rust
use rcmg_algo::boolean::bsp::BSPTree;
use rcmg_core::XYZ;
use rcmg_geometry::Plane;

// 构建 BSP 树用于空间分割
fn build_bsp_for_triangles(triangles: &[(XYZ, XYZ, XYZ)]) -> BSPTree {
    let mut bsp = BSPTree::new();
    
    for (v0, v1, v2) in triangles {
        // 计算三角形平面
        let normal = (*v1 - *v0).cross(&(*v2 - *v0)).normalize();
        let plane = Plane::from_point_normal(*v0, normal);
        
        // 插入到 BSP 树
        // bsp.insert(plane, triangle_data);
    }
    
    bsp
}
```

### 示例 4: 拓扑验证

```rust
use rcmg_algo::boolean::topology::validate_topology;

fn check_mesh_topology(mesh: &Mesh) -> bool {
    // 验证网格拓扑结构
    // - 检查流形性
    // - 检查边界一致性
    // - 检查法向量方向
    
    validate_topology(mesh).is_ok()
}
```

## 算法复杂度

| 算法 | 时间复杂度 | 空间复杂度 | 备注 |
|------|-----------|-----------|------|
| 布尔运算 | O(n log n) | O(n) | n 为三角形数量 |
| 曲线偏移 | O(n) | O(n) | n 为控制点数量 |
| 曲面偏移 | O(n²) | O(n) | n 为曲面细分数 |
| BSP 构建 | O(n log n) | O(n) | 平衡情况 |
| 网格修复 | O(n) | O(n) | n 为顶点数量 |

## 性能特性

- **空间分割** - 使用 BSP 树加速布尔运算
- **自适应细分** - 根据曲率自动调整采样密度
- **并行化潜力** - 部分算法支持并行处理
- **内存优化** - 使用索引结构减少内存占用

## 依赖关系

### 直接依赖
- `rcmg-core` - 核心数学类型
- `rcmg-traits` - Trait 定义
- `rcmg-linalg` - 线性代数
- `rcmg-mesh` - 网格数据结构
- `rcmg-topo` - 拓扑结构
- `rcmg-spatial` - 空间数据结构
- `rcmg-geometry` - 几何基础类型

### 被依赖模块
- `rcmg-cad` - CAD 建模使用高级算法
- `rcmg-game` - 游戏引擎使用网格处理

## 设计原则

1. **鲁棒性优先** - 处理退化情况和数值误差
2. **模块化设计** - 算法独立，易于测试和维护
3. **性能优化** - 使用空间数据结构加速
4. **可扩展性** - 易于添加新算法

## 已知限制

- 布尔运算对非流形网格支持有限
- 偏移算法在尖锐拐角处可能产生自交
- 可变半径圆角需要额外的曲面重建
- 大规模网格处理可能需要外存算法

## 参考资料

- [Computational Geometry: Algorithms and Applications](https://www.springer.com/gp/book/9783540779735) - 计算几何经典教材
- [Real-Time Collision Detection](https://realtimecollisiondetection.net/) - 碰撞检测算法
- [Polygon Mesh Processing](https://www.pmp-book.org/) - 网格处理算法
- [BSP Trees](https://en.wikipedia.org/wiki/Binary_space_partitioning) - BSP 树原理
- [Offset Curves and Surfaces](https://pages.mtu.edu/~shene/COURSES/cs3621/NOTES/) - 偏移算法理论
