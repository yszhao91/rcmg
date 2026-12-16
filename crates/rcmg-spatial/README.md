# rcmg-spatial

提供可复用的层次结构、点查询、范围查询、候选配对、参数域和时空索引。索引负责组织与遍历，具体碰撞、CAD 和渲染消费者负责精确判定。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L4-algorithms/rcmg-spatial.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_geometry::AABB;
use rcmg_spatial::BVH;
use rcmg_core::XYZ;
let bounds = AABB::try_from_min_max(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0))?;
let mut index = BVH::try_build_with_options(&[bounds], Default::default(), 1)?;
let hits = index.query_aabb_intersections(&bounds)
    .map_err(|error| format!("{error:?}"))?;
assert_eq!(hits, vec![0]);
index.refit_checked(&[bounds])?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

直接使用 Geometry 的原 `AABB` 和 Spatial 的原 `BVH`，不需要宿主再定义包围盒或索引包装。返回稳定的输入项序号；精确 AABB 重叠仍不是盒内图元精确相交证明。此 BVH 使用 f32，同一链路必须使用一致单位，Xor 传入 m。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 不可变区间索引的访问合同

`IntervalTree<I>` 保存原输入顺序及稳定 ID；`interval(&id)` 按 ID 查询，`entry(ordinal)` 按本次构建输入序号 O(1) 借用 `(ID, Interval64)`。序号只在此树生命周期内有效，不是跨重建的永久 ID，也不按 ID 排序。树和两个索引共享同一输入顺序时可直接访问原条目，避免热路径重复 ID 映射；调用方不得把其它排序后的序号混入。

构建采用标准库 `select_nth_unstable_by` 的线性中位选择和原地三向分区，总构建 O(n log n)；不会在每层完整排序或复制左右序号表。仅为实际节点增长存储，全重叠不预留 n 个节点。有限区间中点沿 Scalar 的规范接口处理次正规数和极大值。查询的计费、取消、闭区间与结果排序合同保留；无序访问器的遍历顺序不是稳定 ID 顺序。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 静态/动态包围层次 | `BVH`、`BvhIndex`、`DynamicAabbTree` | SAH 等构建策略、refit、射线/范围/候选对与有界查询 | [源码](src/bvh/mod.rs) |
| 二维边界距离 | `SegmentIndex2<T>`、`NearestSegmentDistance2D<T>` | 原 `Segment2<T>/Box2<T>`，静态BVH、批量只读使用，f32/f64最近平方距离 | [源码](src/segment_index/mod.rs) |
| 点与度量索引 | `KdTree`、`KDTree`、`VpTree` | 点近邻与半径查询、可选度量合同 | [源码](src/lib.rs) |
| 区域与分区 | `PackedRTree`、`RStarTree`、`OctreeIndex`、`QuadtreeIndex` | 打包/动态范围树、八叉树和四叉树 | [源码](src/lib.rs) |
| 网格与分割 | `UniformGridIndex`、`SweepAndPruneIndex`、`PlaneBspTree` | 格网查询、候选配对、平面分割；含既有 `BSPTree` | [源码](src/lib.rs) |
| 参数域与时间 | `CurveParameterIndex`、`SurfaceParameterIndex`、`IntervalTree`、`TemporalIntervalIndex`、`SweptBvhIndex` | 参数范围、时间窗、扫掠包围查询与事件日历 | [源码](src/lib.rs) |
| 体素与排序 | `SparseVoxelField`、`NarrowBandSdf`、`SparseVoxelOctree`、`MortonCode2/3` | 稀疏场存储、空间量化与 Morton 排序 | [源码](src/lib.rs) |
| 统一查询端口 | `BoundsQueryIndex`、`PointQueryIndex`、`SpatialStructureView`、`SpatialQueryBudget` | 按查询语义接入；策略选择和修订/工作负载信息 | [源码](src/ports.rs) |

## 输入、结果与能力边界

- `BVH::try_build_with_options` 校验原 AABB，并接收消费者自己的数量额度；库不设置全局数量门槛，原 `build` / `build_with_options` 仍可直接使用。`median_build_capacity_bound` 仅估计 Median 逻辑堆容量，不是系统内存上限。
- `BVH::refit_checked` 先校验全部输入，失败保留原状态；只接受相同输入项数量和原输入序号。身份/拓扑变化需按对应后端重建，不能只改包围盒冒充新索引。
- `query_intersections` 保留原保守叶候选合同；`query_aabb_intersections` 在同一遍历中用树内唯一原始 AABB 表精筛。精确接口拒绝坏树/坏查询；对应有界接口仍按所有访问的叶候选计费，误报不免计。
- 射线、范围、最近包围盒查询产生候选；消费者仍应执行原几何精化。最坏大量重叠可能遍历所有项，不能对所有数据承诺 O(log N)。
- 有界查询对节点访问与候选分别计费；失败不返回伪装完整的部分列表。构建预算与查询预算不同，不应把后者当成前者。
- 结构目录包含实施状态与候选结构，选型目录中的名字不自动代表已有可用实现。上表只列公开源码中存在的入口。
- JS `queryBvh` 当前传输 f64 数组但要求坐标可精确往返 f32，并限制输入规模；不代表 Rust 的所有索引、所有数值类型都已 JS 化。

## 示例与平台

二维边界距离直接使用原图元和语义端口：

```rust
use rcmg_geometry::{Point2, Segment2};
use rcmg_spatial::{SegmentIndex2, ports_2d::NearestSegmentDistance2D};
let index = SegmentIndex2::new(
    vec![Segment2::new(Point2::new(0_f64, 0.), Point2::new(4., 0.))],
    Default::default(),
)?;
assert_eq!(index.nearest_distance_squared(Point2::new(2., 3.))?, Some(9.));
# Ok::<(), Box<dyn std::error::Error>>(())
```

坐标使用m时，返回m²。空集是 `Ok(None)`；非法输入、节点分配或访问到的度量算术溢出是独立错误。索引消费线段数组，可内部重排，不返回输入身份；几何修改须重建。`degenerate_length_squared` 默认为0，只有调用方明确要求时才把短段按起点处理。
此端口使用普通所选精度浮点度量，没有认证误差区间，也不保证下溢、近退化或极端消减的精确实数结果；需要完整指数域或认证结果时不能用本索引替代相应精确核。

[二维边界净空示例](https://yszhao91.github.io/rcmg/labs.html#showcase-segment-distance-2d)包含米制轮廓和1e8 m原点附近的f64细节。图示只减显示原点，保留原输入和距离回执；部署与验收状态由统一目录记录。

[BVH 实验室](https://yszhao91.github.io/rcmg/labs.html#bvh) 显示实际节点边界、原输入 ID 和区域查询，含输入修改与预算拒绝后恢复。当前没有每一种后端的可视化示例；逐项状态见统一目录。

crate 使用 `no_std + alloc`，当前没有名为 `parallel`/`rayon` 的 Cargo feature；不能把旧文档中的并行开关当作现有配置。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。

## 地理瓦片

`tile_hierarchy::GeographicTile` 在旋转椭球上按经纬度二分。0 级为西半球与东半球，南起行号，适用于同基准、同修订的经纬度数据。跨 ±π 查找归西侧第一列，极点查找也归第一列。分块边界与点归属分开，边界顶点可由相邻块共享。每棵局部子树按实际高程界和各层误差生成保守包围球，最多 8 层。由外部提供误差，不能用试验值替代源数据。

`TileHierarchy::new` 也接收外部树。只支持 REPLACE，选中和请求均为当前树的节点下标。最多 100,000 节点、64 个视图。没有可靠的不可见证明时可见性回调返回 true。缺少任一必要子块则保留可用父块。complete 表示覆盖，coarse_tiles 表示未达到目标的已选内部块，unresolved_leaves 记录已访问且可见的精度不足叶块。三者不能互换。实际资源驻留和发布由调用者负责。

### 请求预算与可见性

`select` 与 `select_focused` 都从已访问缺块中选前 K 项。排序键依次为树深升序、任一视图前景优先、相关视图最大 SSE / 容许误差降序、节点下标升序。结果顺序不再是先序遍历。K 为 0 仍计算覆盖。最坏请求排队成本为 O(M log(K+1))，额外候选空间 O(min(M,K))，M 为已访问缺块数。遍历上限独立，预算截断的未访问分支不参与比较。

`TileFocus` 与视图同序，也可用空切片表示全景。相机相对视锥以眼点为原点，沿世界轴，在 m 制下构造。世界球心先在 f64 中减去眼点，再进入原 f32 视锥。透视视图可提供固连原点的不透明内球半径（m），仅当整个瓦片包围球都在切点平面后且在切锥内时降权。无确证半径时省略。正交视图跳过切锥。屏外候选保留，只有独立的可见性回调能排除整棵子树。跨帧驻留与公平性由宿主协调。
