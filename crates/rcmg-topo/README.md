# rcmg-topo

管理顶点、边、环、面、壳和实体的关系，以及 pcurve 参数域、编辑事务、来源映射、拾取索引和离散化。几何求值、三角化和空间查找复用各自公共 Owner。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L3-geometry/rcmg-topo.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_topo::{PreparedParameterLoop, ParameterFaceLocation};
let boundary = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
// u_period=0 表示不做周期对齐；容差是参数域单位。
let prepared = PreparedParameterLoop::new(&boundary, 0.0, 1e-5);
assert_eq!(prepared.classify([1.0, 1.0]), ParameterFaceLocation::Inside);
```

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 精确拓扑 | `BRepTopology`、`BRepVertex/Edge/Loop/Face/Shell/Solid`、类型化 ID | 携带 `CurveGeometry`、`SurfaceGeometry`、pcurve 与定向边关系 | [源码](src/exact_brep.rs) |
| 原子编辑与检查 | `ExactBRepTransaction`、编辑批次/报告 | 批量修改、验证、压缩、提取和来源 ID 映射 | [源码](src/lib.rs) |
| 线面组织 | 边投影/分割、面边界锚点、开放链/闭环分割 | 保来源的拓扑拆分与平面材料域装配 | [源码](src/edge_split.rs) |
| 参数域 | `ExactParameterFaceDomain`、`PreparedParameterLoop` | 修剪边界采样、孔域分类、周期查询与借用式重复查询 | [源码](src/pcurve_domain.rs) |
| 射线/体选择 | `BRepPickIndex`、`BRepPickSceneIndex` | 源几何拾取候选与场景实例查询；使用空间预算 | [源码](src/brep_picking/mod.rs) |
| 拓扑重建与显示 | `TopologyBuilder`、`TopologyMesh` | 有向面保留、重建错误、B-Rep 曲线/曲面离散化 | [源码](src/rebuild.rs) |
| 径向边与旧拓扑 | `RadialEdgeTopology`；旧 `BRep`/`VertexIndex` | 径向邻接；旧半边/Euler 入口仍独立存在 | [源码](src/lib.rs) |

## 输入、结果与能力边界

- `BRepTopology` 的类型化 ID 属于对应对象存储；重建/压缩后须使用返回的映射，不能仅以旧 `FaceId` 当作跨编辑缓存身份。
- 源曲线/曲面与显示三角形承担不同职责。拓扑编辑使用来源几何与参数合同，不能把渲染三角对角线自动当作者边。
- `BRepTopology::planar_partition_edges` 按原边使用索引和 Geometry 严格平面支撑核分类共面分片边；`periodic_seam_edges` 分类周期参数缝。两者只提供冷显示分类，不删除原边、不执行合面，也不替代完整验证。边界、非流形、未知/无证支撑和极小真实折边均保留；显式作者分割的显示由消费者决定。
- `planar_merge::merge_planar_brep_faces` 是独立的真实聚面事务：调用者明确授权分隔边并提供原生投影合同，拓扑Owner复用公共边界计划、孔环分类、区域装配和显式根压实。结果区分未变复制映射与多对一面谱系；预算、未知曲线、参数边界错误、未选边丢失均显式拒绝，不修改原源。原面域及其不重叠排列资格须由调用者预先证明，输出仍须完整几何/实体审计，本入口不另做相交或布尔。CAD的 `api::kernel::boolean::execute_brep_boolean` 在统一审计前规整共面分片；有作者边/材质分区保护政策的消费者用 `execute_brep_boolean_preserving_partitions`，再显式授权自己的聚面集合。XDM推拉保持原保护政策。 / Atomic merging preserves native boundaries and provenance; callers must certify the source arrangement and audit the final geometry. Author consumers retain their own partition policy.
- `PreparedParameterLoop` 借用原边界，绑定同一容差和周期；不复制点、不重新采样。索引需要附加 O(N) 存储，大量重叠时仍可能退化扫描，构造没有细粒度取消。
- 周期分类保原 f32 中心累加与参数单位；短环、非法容差或不适用索引的数值范围沿原扫描合同，不据此宣称输入已通过几何验证。
- `TopologyBuilder::rebuild` 返回可失败结果，不能在重建丢失合法面时冒充成功空网格。其保面检查不等于任意自交输入都已成为闭合流形。
- 旧 `BRep`/Euler 接口与 `BRepTopology` 是不同存储合同，不可混用 ID；径向拓扑的存在也不代表全部非流形编辑路径均有生产验收。

## 示例与平台

当前示例目录未登记本库独立可视化示例。CAD 已实际消费参数域、拓扑编辑、来源映射与离散化；这与“没有独立 Topo 网页”是两件事。完整签名见源码及生成的 Rustdoc。

默认 `std`，该 feature 当前没有附加 feature 项；目标平台能力还须按实际依赖闭包和使用入口判断。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
