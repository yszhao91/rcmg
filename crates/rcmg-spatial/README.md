# rcmg-spatial

RCMG 空间结构与查询库。它不是 BVH、KD-Tree 的集合，而是空间加速结构的唯一 owner，
按“查询语义、数据分布、更新模式、维度、内存和生命周期”统一发现并选择后端。

## 能力范围

- **包围体层次**：BVH；Wide BVH、LBVH、BIH、OBB/k-DOP Tree 路线
- **度量邻域**：KD-Tree；Ball/VP/Cover/GNAT 路线，可插拔 metric
- **正交范围**：Packed R-Tree、R*-Tree、Loose Quad/Octree；Range/Hilbert R-Tree 路线
- **动态宽相**：Dynamic AABB Tree、Sweep-and-Prune、Uniform Grid/Spatial Hash
- **空间分割**：Plane BSP 和兼容 Triangle BSP；Solid BSP、cell/portal 路线
- **点定位**：Interval Tree；Segment Tree、梯形图、Kirkpatrick、绕数层次路线
- **参数域**：曲线区间与曲面 Patch 索引；Bezier clipping、NURBS patch hierarchy 路线
- **空间排序**：Morton、Hilbert、Linear Octree/LBVH radix build 路线
- **时空结构**：Swept BVH、时间区间树、4D BVH、kinetic certificates 路线
- **超大模型**：分页 B-Tree、chunk hierarchy、磁盘 R-Tree、HLOD DAG 路线
- **运行边界**：`no_std`、稳定 ID、source revision、可重建派生缓存

完整、可机器查询的目录由 `SPATIAL_STRUCTURE_CATALOG` 提供。条目明确成熟度、维度、
查询能力、更新模型、源码 owner、优势、限制和 CAD 工作负载。`Planned` 条目只冻结架构
位置，不冒充可调用实现。

## 统一使用规则

1. 业务模块依赖 `BoundsQueryIndex`、`PointQueryIndex`、`CandidatePairIndex`、
   `PartitionQueryIndex` 等能力端口，不依赖某棵具体树。
2. 调用方提交 `SpatialWorkloadProfile`，`SpatialIndexSelector` 只从已接入统一适配器的
   后端中选择；目录用于能力发现和路线审计。
3. 同一种算法可以服务多个场景，但实现只能位于 `rcmg-spatial`；CAD、碰撞、物理和
   编辑器仅持有稳定 ID 与场景适配器。
4. 派生索引必须携带 source revision，并由 `SpatialLifecyclePolicy` 决定 reuse、refit、
   incremental update、rebalance 或 rebuild。
5. 不承诺所有结构都具有 `O(log n)`；复杂度取决于分布、维度、更新模式和构建质量，
   最终选择必须由场景基准和诊断报告支持。

当前能力端口包括：

- `BoundsQueryIndex`：三维范围、球体、射线和凸体候选
- `PointQueryIndex`：最近邻、K 近邻、半径和点范围
- `RangeQueryIndex2D`：二维范围与点定位
- `CandidatePairIndex`：宽相候选对
- `PartitionQueryIndex`：平面分类与切分
- `IntervalQueryIndex`：区间包含和重叠
- `SurfaceParameterQueryIndex`：曲面 U/V 参数域定位与重叠
- `SpatialStructureView`：查询实际结构、成熟度、限制和源码 owner

## 快速开始

```rust
use rcmg_spatial::{BVH, AABB};
use rcmg_core::XYZ;

// 创建包围盒列表
let aabbs = vec![
    AABB::from_min_max(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0)),
    AABB::from_min_max(XYZ::new(2.0, 0.0, 0.0), XYZ::new(3.0, 1.0, 1.0)),
    AABB::from_min_max(XYZ::new(0.0, 2.0, 0.0), XYZ::new(1.0, 3.0, 1.0)),
];

// 构建 BVH
let bvh = BVH::build(&aabbs);

// 射线查询
let ray_origin = XYZ::new(-1.0, 0.5, 0.5);
let ray_direction = XYZ::new(1.0, 0.0, 0.0);
let hits = bvh.ray_intersect(ray_origin, ray_direction);
```

## 核心 API

### BVH（层次包围盒）

BVH 是一种树形数据结构，用于加速射线追踪和碰撞检测。

```rust
use rcmg_spatial::{BVH, AABB};
use rcmg_core::XYZ;

// 构建 BVH
let aabbs = vec![/* ... */];
let bvh = BVH::build(&aabbs);

// 射线相交测试
let ray_origin = XYZ::new(0.0, 0.0, 0.0);
let ray_direction = XYZ::new(1.0, 0.0, 0.0);
let hits = bvh.ray_intersect(ray_origin, ray_direction);

// AABB 相交测试
let query_aabb = AABB::from_min_max(
    XYZ::new(0.0, 0.0, 0.0),
    XYZ::new(1.0, 1.0, 1.0),
);
let overlaps = bvh.query_aabb(&query_aabb);
```

### KD-Tree（K 维树）

KD-Tree 用于高效的最近邻搜索和范围查询。

```rust
use rcmg_spatial::KDTree;
use rcmg_core::XYZ;

// 构建 KD-Tree
let points = vec![
    XYZ::new(1.0, 2.0, 3.0),
    XYZ::new(4.0, 5.0, 6.0),
    XYZ::new(7.0, 8.0, 9.0),
];
let kdtree = KDTree::build(&points);

// 最近邻搜索
let query = XYZ::new(2.0, 3.0, 4.0);
let nearest = kdtree.nearest_neighbor(&query);

// K 最近邻搜索
let k_nearest = kdtree.k_nearest_neighbors(&query, 5);

// 范围查询
let radius = 2.0;
let in_range = kdtree.range_search(&query, radius);
```

### BSP-Tree（二叉空间分割树）

BSP-Tree 用于空间分割和可见性判断。

```rust
use rcmg_spatial::{BSPTree, Triangle};
use rcmg_core::XYZ;

// 创建三角形列表
let triangles = vec![
    Triangle {
        v0: XYZ::new(0.0, 0.0, 0.0),
        v1: XYZ::new(1.0, 0.0, 0.0),
        v2: XYZ::new(0.5, 1.0, 0.0),
    },
    // ...
];

// 构建 BSP-Tree
let bsp = BSPTree::build(&triangles);

// 点分类（前/后/在平面上）
let point = XYZ::new(0.5, 0.5, 0.5);
let classification = bsp.classify_point(&point);
```

## 算法原理

### BVH 构建

BVH 使用自顶向下的递归构建：

1. 计算所有对象的包围盒
2. 选择分割轴（最长轴）
3. 按中位数分割对象
4. 递归构建左右子树
5. 叶节点存储对象索引

时间复杂度：O(n log n)  
空间复杂度：O(n)

### KD-Tree 构建

KD-Tree 使用递归分割空间：

1. 选择分割维度（循环 x, y, z）
2. 按中位数分割点集
3. 递归构建左右子树
4. 叶节点存储点

时间复杂度：O(n log n)  
空间复杂度：O(n)

### BSP-Tree 构建

BSP-Tree 使用递归分割三角形：

1. 选择分割平面（启发式）
2. 将三角形分类为前/后/跨越
3. 跨越的三角形进行分割
4. 递归构建前后子树

时间复杂度：O(n²)（最坏情况）  
空间复杂度：O(n)

## 性能特性

### 查询时间复杂度

- BVH 射线相交: O(log n)
- BVH AABB 查询: O(log n + k)，k 为结果数量
- KD-Tree 最近邻: O(log n)
- KD-Tree K 最近邻: O(k log n)
- KD-Tree 范围查询: O(log n + k)
- BSP-Tree 点分类: O(log n)

### 构建时间复杂度

- BVH: O(n log n)
- KD-Tree: O(n log n)
- BSP-Tree: O(n²)（最坏情况）

### 空间复杂度

- BVH: O(n)
- KD-Tree: O(n)
- BSP-Tree: O(n)（可能因三角形分割而增加）

### 并行化支持

- BVH 构建可并行化（需启用 rayon）
- 查询操作可并行处理多个查询
- 适合 GPU 加速（需转换为线性布局）

## 使用示例

### 示例 1: 射线追踪加速

```rust
use rcmg_spatial::{BVH, AABB};
use rcmg_core::XYZ;

// 场景中的三角形包围盒
let triangle_aabbs: Vec<AABB> = triangles
    .iter()
    .map(|tri| tri.bounding_box())
    .collect();

// 构建 BVH
let bvh = BVH::build(&triangle_aabbs);

// 射线追踪
fn trace_ray(bvh: &BVH, origin: XYZ<f32>, direction: XYZ<f32>) -> Option<f32> {
    let candidates = bvh.ray_intersect(origin, direction);
    
    let mut closest_t = f32::INFINITY;
    for &idx in &candidates {
        if let Some(t) = ray_triangle_intersect(origin, direction, &triangles[idx]) {
            closest_t = closest_t.min(t);
        }
    }
    
    if closest_t < f32::INFINITY {
        Some(closest_t)
    } else {
        None
    }
}
```

### 示例 2: 碰撞检测加速

```rust
use rcmg_spatial::BVH;

// 宽相碰撞检测
fn broad_phase_collision(bvh: &BVH, moving_aabb: &AABB) -> Vec<usize> {
    bvh.query_aabb(moving_aabb)
}

// 窄相碰撞检测
fn narrow_phase_collision(candidates: &[usize]) -> Vec<(usize, usize)> {
    let mut collisions = Vec::new();
    for &i in candidates {
        for &j in candidates {
            if i < j && detailed_collision_test(i, j) {
                collisions.push((i, j));
            }
        }
    }
    collisions
}
```

### 示例 3: 最近邻搜索

```rust
use rcmg_spatial::KDTree;
use rcmg_core::XYZ;

// 构建点云 KD-Tree
let point_cloud: Vec<XYZ<f32>> = load_point_cloud();
let kdtree = KDTree::build(&point_cloud);

// 查找最近的 10 个点
let query_point = XYZ::new(1.0, 2.0, 3.0);
let neighbors = kdtree.k_nearest_neighbors(&query_point, 10);

for (idx, distance) in neighbors {
    println!("点 {} 距离: {}", idx, distance);
}
```

### 示例 4: 空间分割

```rust
use rcmg_spatial::BSPTree;

// 构建 BSP-Tree
let bsp = BSPTree::build(&triangles);

// 可见性判断
fn is_visible(bsp: &BSPTree, from: XYZ<f32>, to: XYZ<f32>) -> bool {
    // 使用 BSP-Tree 进行快速可见性测试
    !bsp.line_intersects(from, to)
}

// 空间分割
fn partition_space(bsp: &BSPTree, point: XYZ<f32>) -> (Vec<Triangle>, Vec<Triangle>) {
    let front = bsp.get_front_triangles(&point);
    let back = bsp.get_back_triangles(&point);
    (front, back)
}
```

## 依赖关系

### 必需依赖

- `rcmg-core`: 核心数学类型（XYZ、Vec3）
- `rcmg-traits`: Trait 定义（Scalar）
- `rcmg-geometry`: 几何图元（AABB、Ray、Plane）

### 可选依赖

- `rayon`: 并行化支持（feature = "parallel"）

### 被依赖模块

- `rcmg-collision`: 碰撞检测（宽相加速）
- `rcmg-game`: 游戏引擎（场景管理）
- `rcmg-cad`: CAD 系统（空间查询）

## 参考资料

### 算法论文

- [BVH Construction](https://www.nvidia.in/docs/IO/77714/sbvh.pdf) - Stich et al., 2009
- [KD-Tree for Ray Tracing](https://graphics.stanford.edu/papers/i3dkdtree/) - Havran, 2000
- [BSP Trees](https://www.cs.princeton.edu/courses/archive/fall00/cs426/papers/bsp.pdf) - Fuchs et al., 1980

### 实现参考

- [embree](https://www.embree.org/) - Intel 高性能射线追踪库
- [nanoflann](https://github.com/jlblancoc/nanoflann) - KD-Tree 实现
- [Quake Engine](https://github.com/id-Software/Quake) - BSP-Tree 实现

## 许可证

MIT OR Apache-2.0

## 贡献

欢迎提交 Issue 和 Pull Request！详见 [CONTRIBUTING.md](../../docs/CONTRIBUTING.md)
