# rcmg-topo

管理顶点、边、环、面、壳和实体的关系，以及 pcurve 参数域、编辑事务、来源映射、拾取索引和离散化。几何求值、三角化和空间查找复用各自公共 Owner。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L3-geometry/rcmg-topo.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 派生直边拓扑编辑（B03有限节点）

`BRep`与精确作者`BRepTopology`有不同存储/身份合同，不能混用下标。
`make_edge_vertex`、`make_edge_face`、`split_edge_make_vertex`、`kill_edge_vertex`、
`kill_edge_face`、`join_edge_kill_vertex`均以`maximum: usize`限制单一快照的表项、环及
环关联总数，返回`Result<BRepEditReport, BRepOperationError>`。失败保持来源不变，
成功提供旧顶点/边/面到新稠密下标的完整映射，删除项为`None`；Shell、Compound及选择
持有者必须应用映射。原子草稿和映射使用O(N)额外空间；预算不是字节或CPU时间保证。

```rust
use rcmg_core::XYZ;
use rcmg_topo::BRep;
let mut mesh = BRep::new();
let root = mesh.add_vertex(XYZ::new(0.0, 0.0, 0.0)); // m
let added = mesh.make_edge_vertex(root, XYZ::new(1.0, 0.0, 0.0), 1000).unwrap();
let removed = mesh.kill_edge_vertex(added.created_edge.unwrap(), 1000).unwrap();
assert_eq!(mesh.edges.len(), 0); // 真实修改，不再只返回true
assert_eq!(removed.map.vertices[added.created_vertex.unwrap()], None);
```

全部无向边计入`vertex_degree`。拆边同时更新外环/孔环的两个use方向；合面保留孔，
带孔Euler特征为`V-E+Σ(1-孔数)`。两面合并保Euler特征；
边界擦除有孔面时保留孔线网，特征会增加被擦面的孔数，不把所有擦除都宣称为保拓扑变换。`boundary_vertices`从原有序环提供可失败顶点查询，
`rebuild_incidence`从原边/环重建派生缓存。直接改公开表后不得继续相信旧缓存。

此模型处理简单直边环图：不做坐标焊接，不授予共面、几何自交、孔包含、顶点流形扇或
精确曲面证书。度2折线并边会将弯折替换为两端直弦，改变几何；调用者必须明确授权。
`make_edge_face`闭合指定线网路径，不冒充已有面的通用分面。
Shell/Solid派生测度已迁到Mesh唯一三角面积与完整体积矩积分，支持凹形、孔和指定空腔；
面积、体积、质心和完整惯性张量不再使用旧扇形近似。空间无自交、合法壳嵌套仍由调用方认证，
原f32作者坐标转f64计算不会恢复已损失的精度。

**English:** Derived `BRep` editing is distinct from exact CAD topology. All six operations
return typed failures or a committed dense-index map; apply that map to external holders.
Vertex incidence is undirected, split updates every loop use, and a merged face retains holes.
These operations certify bounded combinatorial edits, not arbitrary geometric validity.
Derived measurements now use the single Mesh surface/moment kernel, including concavity, holes,
specified cavities and full inertia. Embeddedness and valid shell nesting remain caller preconditions;
widening f32 author coordinates does not recover lost precision.

四个独立WASM示例：
[删悬枝](https://yszhao91.github.io/rcmg/examples/showcase-topo-delete-leaf.html)、
[共边合面](https://yszhao91.github.io/rcmg/examples/showcase-topo-join-faces.html)、
[两边合并](https://yszhao91.github.io/rcmg/examples/showcase-topo-join-edges.html)、
[共边拆分](https://yszhao91.github.io/rcmg/examples/showcase-topo-split-edge.html)。
链接是部署目标；本地八情形、参数/种子、前后帧和复制JS/TS已验，公开固定提交另验。

### 原关联、流形与局部绕序 / Incidence, manifoldness and winding

`TopologyValidator`、`Shell`及派生测度共享原BRep关联实现，包含全部外环与孔环，
检查原索引/有限坐标、边use和顶点link；不按坐标自动焊接。`is_manifold`与
`check_orientation`分别判断连通顶点扇及共享边反向use，局部绕序不等同外向。
空选择可满足集合谓词，但不通过非空Shell/闭合测度准入。`validate_shell`累计上限为
3200万逻辑工作项，失败不返回部分成功；此预算不是墙钟或峰值内存保证。

独立示例：[流形检查](https://yszhao91.github.io/rcmg/examples/showcase-topo-manifold-check.html)、
[局部绕序](https://yszhao91.github.io/rcmg/examples/showcase-topo-winding-check.html)。
可调整尺寸、原顶点身份、翻面与完整索引JSON，含夹点、孔边过用及坏引用；部署状态以节点回执为准。

**English:** Validation, Shell queries and derived measures share original boundary incidence,
including hole loops. Vertex links must be a connected path or cycle; adjacent face uses must have
opposite direction. Coincident coordinates keep distinct author IDs. Empty-set predicates do not
certify a nonempty shell. Validation is bounded by 32 million logical work items, not a time or memory
guarantee. None of these predicates certifies outward orientation, embedding or cavity containment.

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
| 直边平面材料域 | `Polygon2<f64>`、`PolygonSet`、`polygon_boolean` / `normalize_polygons` | 并/交/差/对称差、孔、自交、共线/共边及原边参数来源；原生f64与显式m容差 | [源码](src/polygon/mod.rs) |
| 精确拓扑 | `BRepTopology`、`BRepVertex/Edge/Loop/Face/Shell/Solid`、类型化 ID | 携带 `CurveGeometry`、`SurfaceGeometry`、pcurve 与定向边关系 | [源码](src/exact_brep.rs) |
| 原子编辑与检查 | `ExactBRepTransaction`、编辑批次/报告 | 批量修改、验证、压缩、提取和来源 ID 映射 | [源码](src/lib.rs) |
| 线面组织 | 边投影/分割、面边界锚点、开放链/闭环分割 | 保来源的拓扑拆分与平面材料域装配 | [源码](src/edge_split.rs) |
| 参数域 | `ExactParameterFaceDomain`、`PreparedParameterLoop` | 修剪边界采样、孔域分类、周期查询与借用式重复查询 | [源码](src/pcurve_domain.rs) |
| 射线/体选择 | `BRepPickIndex`、`BRepPickSceneIndex` | 源几何拾取候选与场景实例查询；使用空间预算 | [源码](src/brep_picking/mod.rs) |
| 拓扑重建与显示 | `TopologyBuilder`、`TopologyMesh` | 有向面保留、重建错误、B-Rep 曲线/曲面离散化 | [源码](src/rebuild.rs) |
| 径向边与旧拓扑 | `RadialEdgeTopology`；旧 `BRep`/`VertexIndex` | 径向邻接；旧半边/Euler 入口仍独立存在 | [源码](src/lib.rs) |

## 输入、结果与能力边界

二维与三维共用原集合操作类型`rcmg_topo::BooleanOp`；旧Algo定义/导出已经归集，调用方直接引用该Owner。`polygon_boolean`借用原`Polygon2<f64>`轮廓，返回多连通外环/孔及每条边的输入来源；`polygon_boolean_with`提供累计工作/取消回调。空材料集是正常成功，预算、取消及数值不可分辨分别返回错误，不修改输入。位置/距离m，面积m²；面积估计和舍入参数不是精确构造证书。任意平面适配复用原`PlaneSurface<f64>`正交单位框。

`BooleanOp` is the shared set-operation type for 2D and 3D consumers. The planar API borrows native `Polygon2<f64>` contours and returns material regions, holes and original edge parameters. Empty sets, budget exhaustion, cancellation and unresolved numerical cases remain distinct. Coordinates are metres, areas square metres. This is a straight-edge material kernel; it does not replace curved B-Rep certificates.

[交互：布尔、孔与自交 / Interactive example](https://yszhao91.github.io/rcmg/labs.html#showcase-polygon-material) · [完整Rust消费者 / Rust consumer](../../examples/showcase/src/cases/polygon_material.rs)。轮廓、集合操作、填充规则、预算与随机种子均可调整；JS/TS复制代码调用同一WASM，不在网页复制内核。

### 成熟实现的吸收 / Upstream integration

净边界追踪吸收 [iOverlay 9.2.1](https://github.com/iShape-Rust/iOverlay/tree/88895f195236a07a501cc6ef0e5abf67e4dc6c7d) 的单出口快路径与半平面旋向选择。方向选择归 Geometry 的 `AngularNearest2`，沿原认证方向谓词和 `XY<f64>`；材料/孔组织归本库，空间候选归 Spatial。上游复杂孔接触测试输入保留在 `tests/polygon_upstream.rs`，原 MIT 许可和署名见 [NOTICE](NOTICE)。固定上游的独立整数后端用于面积/集合差分，不在宿主再实现一套布尔。

Boundary traversal adapts iOverlay's single-exit and nearest-direction strategy. RCMG keeps canonical data and source-edge lineage; the independent upstream float-to-integer engine is a differential reference, not a claim of exact f64 construction or equivalent cancellation/performance contracts. All four winding rules are explicit: even-odd, nonzero, positive and negative. Offsets use the separate Curve stroke/Topo material API and its bounded acceptance, not an implicit boolean option.

后续材料分类沿已分割原子图的连续单出口链复用有向绕数，分叉与独立/嵌套分量继续实际定位；每边核对来源增量。求交、种子净空与两输入的绕数射线共用同一原边索引，避免重建四棵索引及重复边表。Geometry 原线段核先认证共享端点/共线及明确同侧，仅需要交点面积比时进入精确展开式。没有另造公共坐标或拓扑模型，预算/取消和原边参数不变。[有限验证和计时边界](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/evidence/polygon-arc-20261207.json)；该两圆直边负载不能代表完整 CAD 或生产性能。

Winding counts are reused along unbranched chains of the split graph, with independent seeds at junctions and disconnected or nested components. Every propagated edge validates its signed source increment. Intersection, seed clearance and material rays share one original-edge index. Certified endpoint/side filters avoid unnecessary exact determinant construction. This bounded straight-edge benchmark does not certify full CAD or production latency.

- `BRepTopology` 的类型化 ID 属于对应对象存储；重建/压缩后须使用返回的映射，不能仅以旧 `FaceId` 当作跨编辑缓存身份。
- 基础健康摘要及几何表示分类直接使用 `rcmg_topo::diagnostics`，原CAD转发入口已移除。[实现与规范报告](src/exact_brep/diagnostics.rs)复用原边使用索引；`declared_degenerate_edges`保留前序Owner明确标记的元数据，`degenerate_edges`报告未声明的疑似几何退化或非法参数。原生角参数不与世界长度门槛比较；该摘要不替代`validate_exact_brep`、完整曲线资格或实体材料审计。
- `pcurve_domain::project_face_inner_boundaries`返回带原LoopId的面积孔/已声明退化点记录，材料域`holes`不承担完整拓扑身份表。[内边界归属](src/pcurve_domain/boundary_assignment.rs)由`assign_face_inner_boundaries`统一计算，保留点边界身份并拒绝跨界/容差带歧义；闭环、开放链和CAD印刻直接消费同一实现。原生UV投影复用Core逆矩阵，保非单位/斜交坐标轴，不改变世界m合同。
- 平面内已有退化元数据的同顶点闭行走保留原Loop/Edge/pcurve身份，参数材料域与实际网格化共同排除其孔面积贡献。损坏/缺失pcurve仍报错，曲面极点和周期缝不套用平面规则；这些处理不为上游退化标记新增几何证明。
- 源曲线/曲面与显示三角形承担不同职责。拓扑编辑使用来源几何与参数合同，不能把渲染三角对角线自动当作者边。
- `BRepTopology::planar_partition_edges` 按原边使用索引和 Geometry 严格平面支撑核分类共面分片边；`periodic_seam_edges` 分类周期参数缝。两者只提供冷显示分类，不删除原边、不执行合面，也不替代完整验证。边界、非流形、未知/无证支撑和极小真实折边均保留；显式作者分割的显示由消费者决定。
- `planar_merge::merge_planar_brep_faces` 是独立的真实聚面事务：调用者明确授权分隔边并提供原生投影合同，拓扑Owner复用公共边界计划、孔环分类、区域装配和显式根压实。结果区分未变复制映射与多对一面谱系；预算、未知曲线、参数边界错误、未选边丢失均显式拒绝，不修改原源。原面域及其不重叠排列资格须由调用者预先证明，输出仍须完整几何/实体审计，本入口不另做相交或布尔。CAD的 `api::kernel::boolean::execute_brep_boolean` 在统一审计前规整共面分片；有作者边/材质分区保护政策的消费者用 `execute_brep_boolean_preserving_partitions`，再显式授权自己的聚面集合。XDM推拉保持原保护政策。 / Atomic merging preserves native boundaries and provenance; callers must certify the source arrangement and audit the final geometry. Author consumers retain their own partition policy.
- `PreparedParameterLoop` 借用原边界，绑定同一容差和周期；不复制点、不重新采样。索引需要附加 O(N) 存储，大量重叠时仍可能退化扫描，构造没有细粒度取消。
- 周期分类保原 f32 中心累加与参数单位；短环、非法容差或不适用索引的数值范围沿原扫描合同，不据此宣称输入已通过几何验证。
- `TopologyBuilder::rebuild` 返回可失败结果，不能在重建丢失合法面时冒充成功空网格。其保面检查不等于任意自交输入都已成为闭合流形。
- 旧 `BRep`/Euler 接口与 `BRepTopology` 是不同存储合同，不可混用 ID；径向拓扑的存在也不代表全部非流形编辑路径均有生产验收。

## 示例与平台

`inner-boundary-assignment` 直接消费本库公开合同：同一个平面保留面积孔和已声明点边界的原Loop/Vertex身份，展示分隔环内外归属及非单位、斜交、反射Frame。世界源数据使用m，显示为无量纲native UV；不以网页采样授予整曲线退化证明。源码见[共用原生/WASM消费者](../../examples/showcase/src/cases/inner_boundary.rs)，编译、运行和公开部署状态仍分别以示例目录为准。CAD 继续实际消费参数域、拓扑编辑、来源映射与离散化。

默认 `std`，该 feature 当前没有附加 feature 项；目标平台能力还须按实际依赖闭包和使用入口判断。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。

## 轮廓偏移与笔划 / Contour offsets and strokes

`polygon::{offset_polygons, offset_polygons_with}`对闭合材料执行有符号偏移；`stroke_polylines[_with]`对开放/闭线生成净笔划。Curve生成连续有向轮廓，Topo负责同一正规化/Positive绕数裁剪；位置、距离、弦高和焊接容差均为m。正偏移扩外环并缩孔，负偏移内缩并扩孔；笔划距离是正半宽。结果可分裂、合并、消失，合法空集不报错。

```rust
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use rcmg_curve::offset::stroke::{OffsetJoin, StrokeOptions};
use rcmg_topo::polygon::{offset_polygons, PolygonOptions};
let contours = [Polygon2::new(vec![XY::new(0_f64,0.), XY::new(10.,0.),
    XY::new(10.,6.), XY::new(0.,6.)])];
let result = offset_polygons(&contours, 1.0,
    StrokeOptions { join: OffsetJoin::Miter { limit: 2. }, ..Default::default() },
    PolygonOptions::default())?;
assert!((result.polygons.area_m2()? - 96.).abs() < 1e-8);
# Ok::<(), rcmg_topo::polygon::PolygonError>(())
```

每阶段共用累计工作/容量预算和取消，失败不返回部分结果。零偏移直接返回正规化原材料；非零偏移/笔划的结果边`operand=1`指向`generated`，其逐边来源再指向原路径/正规边界，再沿各级原边参数追溯输入。生成轮廓逐边区分原边、角点、端帽，不能伪装成跨编辑永久身份。

All stages share one bounded cancellable operation. Signed offsets support holes and topology changes; strokes use positive half-width. Miter/Bevel/Square/Round joins and Butt/Square/Round caps are explicit. Arc tessellation has an explicit chord tolerance; this is not an analytic curved B-Rep offset certificate. The weld tolerance also nodes endpoints near edges, and winding is classified on the resulting single graph rather than mixing welded vertices with old edge coordinates.

[18项可修改预设 / Editable presets](https://yszhao91.github.io/rcmg/labs.html#showcase-polygon-offset) · [真实Rust调用 / Rust consumer](../../examples/showcase/src/cases/polygon_offset.rs)。平台、交互及线上状态以[目录](../../docs/examples/catalog.json)逐项记录为准；此链接和源码存在不代表已发布或生产成熟。
