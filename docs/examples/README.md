# RCMG 示例与验收目录

<!-- 由 tools/examples_catalog.py render 生成；只编辑 catalog.json。 -->

本目录覆盖真实示例入口、数据结构及算法的原模块归属。状态由原始证据登记，入口数不是具体算法覆盖率或生产成熟度；真实算法与结构须逐项关联示例，未覆盖不计完成。别名、错误和辅助接口不充当算法数量。

唯一机器源是 [catalog.json](catalog.json)。[模块说明](../modules/README.md)、[架构](../../RCMG_PROFESSIONAL_MATH_ARCHITECTURE.md)及 [Rust/WASM 合同](../WEB_AND_RUST_USAGE.md) 继续各自管理原职责。

## 计数边界

- 一个 Cargo example target 一条；测试、bench、辅助叶和生成物不算示例。
- 共享 Web 宿主的独立算法入口各一条；同入口预设不重复计数。
- 直接模块示例与依赖模块分列；示例存在不等于算法完整或性能达标。
- 构建、运行、交互与线上分别记录；页面生成和 Rustdoc 不作为交互证据。
- 27个Owner分组不是算法数量；所有真实算法与结构须逐项关联示例，未覆盖保持可检索；别名、错误与辅助接口不计作算法。。

当前 215 条入口：14 个 Cargo Rust 示例（其中 8 个性能测量程序）、1 个独立 Rust 消费者、200 个 Web 算法实验室。27 个子库中 3 个尚无直接示例；已有例子也只覆盖所列合同。

## 分阶段进度

下表通过只表示证据所测快照。Rust 编译与实际运行分开；库级 WASM check 不自动计入示例。相同日志可以支撑多个入口，但不重复加总测试数量。

| 阶段 | 通过 | 未验 | 失败 | 阻碍 | 不适用 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rust 编译 | 193 | 11 | 0 | 0 | 11 |
| Rust 运行 | 197 | 7 | 0 | 0 | 11 |
| WASM 编译 | 194 | 17 | 0 | 0 | 4 |
| WASM 实际运行 | 194 | 17 | 0 | 0 | 4 |
| 可视化交互 | 194 | 17 | 0 | 0 | 4 |
| 线上 | 149 | 64 | 0 | 0 | 2 |

## 共享构建与验收边界

下列包级测试与制品共享计数，不累加成各示例的测试数量。

- `facade-wasm-geometry-algorithm-cad`（通过）：geometry / algorithm / cad 三组库目标 WASM check；不计作各示例 WASM 编译、运行或可视化通过
- `rcmg-labs-native-r1`（通过）：rcmg-ffi 包 javascript/native 单测总计 16 通过、0失败、0忽略；包含旧 C/几何与新增绑定测试，不是四个 JS 宿主分别运行 16 项，不计作 Rust 示例运行。
- `rcmg-labs-r1-artifact`（通过）：实际浏览器使用 2026-12-02 15:58 UTC r1 构建的 WASM（打包后身份如下）。2026-12-03 三处 chunks_exact/as_chunks 风格修正未重编；本记录不认证最新修改源码或 strict 通过。
  制品 SHA256 `e06a9fc8d10e5b4ce3faa3108607edd1fc2e32cdda1942672d51af9fa66de680`，1588948 字节。
- `rcmg-labs-node-r1`（通过）：新增绑定真实 Node/WASM 合同组总计 10 通过、0失败；矩阵/曲线/BVH/求根共同一组，不按四入口重复加总。
- `rcmg-labs-browser-r2`（通过）：Chrome 158：labs 桌面、labs 390px 键盘、目录桌面、目录 390px 四个场景全部通过；包含四算法预设/编辑/错误恢复和求根深度限制。只是本地实际制品，非公网或全库功能认证。
- `rcmg-labs-strict-r1`（失败）：历史 strict r1 因 curves/matrix/spatial 三处 chunks_exact_to_as_chunks 失败。主线已作机械风格修正，但原失败保留，后继验收未运行。
- `rcmg-labs-strict-r2`（阻碍）：主线 2026-12-03 报告 D 盘约 2.79 GiB，未达到原 12 GiB 构建准入，strict r2 未运行；不是检查通过。源码机械修正不能继承 r1 WASM 构建身份。
- `rcmg-standalone-pages-browser-r1`（通过）：独立local-validation导出的实际Pages站点，在嵌套项目路径下通过桌面实验、390px键盘、桌面目录、390px目录四场景；6个可视化链接均HTTP200并导航到可见锚点。API复用已存12-02产物，WASM为r1，不认证最新源码重编或公网发布。
- `rcmg-three-preview-local-r2`（通过）：本地 Chrome 八组通过、无控制台/网络错误；六入口、16预设及1份TypeScript剪贴板内容检查通过，未在本地执行复制代码。四类三维显示核对旋转/缩放/重置、原回执不变、静止不绘制及切换只留一个Canvas。r2复用历史e06a9f WASM，不是最新源码重编或公网新版验收。Three.js仅显示，不新增算法/示例计数。
- `rcmg-three-preview-local-r3`（通过）：本地 Chrome 八组通过、无控制台/网络错误，六入口/16预设及1份TypeScript剪贴板内容检查通过，未在本地执行复制代码；四类三维视图支持旋转/缩放/重置，原回执不变、静止无绘制、切换仅一活动Canvas。使用38b6076e公开Pages制品的真实e75e0745 WASM；未改算法，无新增案例。不是新版公网验收或本地Rust重编。
- `showcase-local-20261203-r1`（通过）：有限示例消费者：21项Rust契约/目录测试、根5项架构测试及strict；19案例41预设与152随机输入原生/WASM对照；25交互57预设、125随机输入及种子重放；82份复制JS执行与82份TS严格检查；13组浏览器无错误。不代表全部算法、性能认证或公开部署。
  制品 SHA256 `dc1d91575b679d0f563236662826bc18f9b4ba7c3bafd3654f5af3a33e544f12`，718618 字节。
- `foundation-local-20261203-r1`（通过）：33交互例本地13组，73预设、165随机输入及重放、106复制JS与106TS；消费者28、根6、Core252通过/2原有忽略，strict通过。27消费者例57预设/216随机原生与WASM对照。具体结构展示与根入口接通，不代表全库验收或公网部署。
- `showcase-online-10dfdb5`（通过）：公开10dfdb5（来源1e6f59a），Pages47079198817与另外两项CI成功；真实公网25例57预设125随机/重放、82复制JS和TS，13组0错误，9项在线文件与CI制品同字节。仅此历史快照，不自动覆盖新33例。
- `foundation-online-7a5ef76`（通过）：公开7a5ef76（来源283e613，Pages47086022885）实际33例73预设/165随机与重放、106复制JS及106TS通过；13组0错误，9文件与CI同字节。只认证该快照，后续目录状态更新不算新的算法验收；不是全库覆盖或npm新版本。
- `spatial-local-20261203-r1`（通过）：45例本地13组、85预设/225随机重放、130复制JS和TS；消费者34和Spatial55通过，两个strict零警告。39消费者69预设/312随机原生-WASM对照。仅有限输入本地结果，尚无本片公网认证。
- `spatial-online-b4163d6`（通过）：公开b4163d6（来源f496a8f，Pages47093173927），实际45例85预设/225随机与重放、130复制JS及130TS通过；13组0错误，9文件与CI同字节。只认证该快照，后续文档状态更新不算新算法验收；不是全库覆盖或npm新版本。
- `geometry-local-20261203-r1`（通过）：本地几何重点节点：47消费者/strict、107例202预设/856随机原生-WASM；113例218预设/565随机与重放，331复制JS及TS、15组浏览器0错误。有限输入，不是公网或全库能力认证。
- `geometry-online-5f7674b`（通过）：公开5f7674b（来源4df43d72a，Pages47135562732）；实际113例218预设/565随机与重放、331复制JS及TS、15组0错误，9文件同CI字节。只认证此快照的有限输入；后续状态文档更新不算新算法完成，非全库或npm新版。
- `workflow-local-20261204-r1`（通过）：有限综合案例：52原生、11前端测试及strict通过；109消费者210预设/872随机原生-WASM一致；同字节本地站13+7去重20浏览器组、115例226预设/575随机、341复制JS执行与341TS严格检查通过。保留失败重试；不是公网、全库完备或性能认证。
- `workflow-online-20261204-r1`（通过）：公开64c74b3/Pages47250251246真实Chrome：115例226预设/575随机与重放、341复制JS执行与341TS严格检查、20组通过，10文件与CI同字节。只认证该快照及有限输入，不推断全算法、任意几何或性能完备。
- `plate-edges-20261204`（通过）：公开8e6b9e9/Pages47262072560：Topo17及消费者54、两处strict通过；109例210预设/872随机原生-WASM一致；10组定向公网与10文件同CI。贯穿孔无盖底/四壁、真实孔口边、原96边及网格不变、32分片边的显示开关均验；未执行共面合面，不认证全库/全部App/性能。
- `plate-merge-20261204`（通过）：真实聚面已验：公开08d2919，CI47289897598/47289897666/47289897696成功；本地Topo340、CAD门禁8/布尔推拉16、消费者29及三处strict通过；独立110例212预设/880随机原生-WASM一致，公网7组/12文件同CI。三槽18面64边、两整面6孔环，无隐藏分片边；原生曲线/来源与XDM分区政策保留。不是全库/全部App或八孔性能认证。
- `spatial-direct-2751ed2`（通过）：原AABB/BVH直接消费；113例220预设/904随机原生-WASM一致；公开2751ed2三CI，真实公网8组119例236预设/595随机、355复制JS与TS通过。LBVH两帧更新匹配原始盒穷举。不是全库或性能认证。
- `direct-owners-53f5c9d`（通过）：公开代码53f5c9d的三CI及当前线上Chrome21组；115例226预设/920随机原生-WASM、121例242预设/605随机、363份复制JS执行与TS严格编译。仅该固定快照和有限输入。
- `cad-common-local-20261205`（通过）：本片本地117消费者231预设/936随机原生-WASM、13实际CLI/MCP及Owner/宿主/案例strict通过。网页/线上另验，性能中位仍约12%回退，不是全库完成声明。
- `cad-common-05c270e`（通过）：05c270e三CI成功；该实际制品公网123入口247预设/615随机、370复制JS与strict TS完整重跑通过，当前公网文件同CI。仅本片，性能及N2继续开放。
- `demo-presentation-local-20261208`（通过）：展示层有限验收：127交互入口、281预设/635生成输入、408复制JS及strict TS；普通调参保持标尺，Three.js助手/实体/拓扑及390px通过；不新增Rust算法、不代表全库或生产性能。

## 按问题查找 / Browse by task

同一模块可以服务多个问题；下表不累加示例或算法覆盖率。分类关联已有入口，不表示这些入口已经完成 Web 适配。

| 问题 / Task | 范围 / Scope | 原模块 / Owners | 直接示例 / Examples |
| --- | --- | --- | --- |
| 数据类型与变换 / Data types and transforms | 向量、矩阵、四元数、标量、张量及公共合同 | `rcmg-core`, `rcmg-traits`, `rcmg-scalar`, `rcmg-linalg`, `rcmg-tensor`, `rcmg-simd` | `math_advanced`, `web-transform`, `web-bezier`, `web-bvh`, `web-roots`, `showcase-linear-solve`, `showcase-tensor-matmul`, `showcase-graph-path`, `showcase-simd-lanes`, `showcase-disjoint-set`, `showcase-rollback-set`, `showcase-dependency-graph`, `showcase-stable-arena`, `showcase-segment-schedule`, `showcase-dynamic-connectivity`, `showcase-sparse-storage`, `showcase-interval-arithmetic`, `showcase-interval-midpoint` |
| 距离、求交与选取 / Distance, intersection and picking | 最近点、射线、投影及容差查询；按具体输入域查接口 | `rcmg-geometry`, `rcmg-spatial`, `rcmg-collision` | `collision_detection`, `segment_pair_checked_measure`, `segment_pair_measure`, `rust_consumer`, `web_segment_pair`, `web-bvh`, `showcase-sat-collision`, `showcase-ray-batch`, `showcase-planet-tiles`, `showcase-spatial-kd`, `showcase-spatial-vp`, `showcase-spatial-packed`, `showcase-spatial-lbvh`, `showcase-spatial-dynamic`, `showcase-spatial-rstar`, `showcase-spatial-octree`, `showcase-spatial-grid`, `showcase-spatial-sweep`, `showcase-spatial-morton`, `showcase-spatial-interval`, `showcase-spatial-events`, `showcase-segment-distance-2d`, `showcase-analytic-precision`, `showcase-gjk-spheres`, `showcase-gjk-boxes`, `showcase-linear-domains` |
| 平面区域与网格生成 / Planar regions and mesh generation | 多边形、孔洞、剖分及布尔；偏移与描边须单独核对支持域 | `rcmg-geometry`, `rcmg-mesh`, `rcmg-algo` | `segment_pair_checked_measure`, `segment_pair_measure`, `polygon_public_profile`, `subdivision_profile`, `rust_consumer`, `web_segment_pair`, `web_polygon`, `showcase-solid-boolean`, `showcase-ray-batch`, `showcase-loop-subdivision`, `showcase-terrain-vector-clip`, `showcase-terrain-earthwork`, `showcase-pointcloud-normal`, `showcase-analytic-precision`, `showcase-registration-icp`, `showcase-registration-ndt`, `showcase-mesh-displacement`, `showcase-mesh-surface-properties`, `showcase-mesh-mass-properties`, `showcase-linear-domains`, `delaunay_backend_probe`, `web_delaunay_edit`, `web_voronoi_cells` |
| 曲线与曲面 / Curves and surfaces | 参数曲线、NURBS、曲面求值、导数与几何分析 | `rcmg-curve`, `rcmg-surface` | `web-bezier`, `showcase-polyline-stationing`, `showcase-nurbs-surface`, `showcase-curve-segment`, `showcase-analytic-precision`, `showcase-parametric-native`, `showcase-curve-differentiation`, `showcase-polyline-fillet`, `showcase-curve-offset-planar`, `showcase-curve-offset-spatial`, `showcase-curve-offset-variable`, `showcase-sample-displacement`, `showcase-polyline-turns`, `showcase-curve-split`, `showcase-curve-trim`, `showcase-cubic-offset-fit`, `showcase-curve-coincidence-proof`, `showcase-curve-planar-degeneracy`, `showcase-curve-plane-search`, `showcase-native-domain-mapping`, `showcase-analytic-line-offset`, `showcase-analytic-circular-offset`, `showcase-planar-line-query`, `showcase-planar-bezier-query`, `showcase-planar-self-query`, `showcase-curve-linear-query`, `web_planar_offset`, `web_planar_stroke` |
| 拓扑与模型修改 / Topology and model operations | 边面关系、建模与约束适配；具体操作以前置条件为准 | `rcmg-topo`, `rcmg-cad`, `rcmg-mesh`, `rcmg-constraints`, `rcmg-algo` | `showcase-boolean-flange`, `showcase-civil-portal`, `showcase-civil-railway`, `showcase-civil-pier`, `showcase-civil-viaduct`, `cad_features`, `geometric_constraints`, `polygon_public_profile`, `subdivision_profile`, `rust_consumer`, `web_polygon`, `showcase-bounded-lcp`, `showcase-solid-boolean`, `showcase-loop-subdivision`, `showcase-terrain-vector-clip`, `showcase-terrain-earthwork`, `showcase-pointcloud-normal`, `showcase-cad-extrusion`, `showcase-cad-sweep`, `showcase-cad-space-sweep`, `showcase-constraint-distance`, `showcase-constraint-distance-x`, `showcase-constraint-distance-y`, `showcase-constraint-point-line-distance-points`, `showcase-constraint-parallel-distance-points`, `showcase-constraint-distance-z`, `showcase-constraint-angle`, `showcase-constraint-parallel`, `showcase-constraint-perpendicular`, `showcase-constraint-coincident`, `showcase-constraint-tangent`, `showcase-constraint-circle-tangent`, `showcase-constraint-horizontal`, `showcase-constraint-vertical`, `showcase-constraint-horizontal-points`, `showcase-constraint-vertical-points`, `showcase-constraint-collinear`, `showcase-constraint-symmetric`, `showcase-constraint-equal-length`, `showcase-constraint-equal-radius`, `showcase-constraint-equal-distance`, `showcase-constraint-equal-angle-points`, `showcase-constraint-curve-length-relation`, `showcase-constraint-curve-weight`, `showcase-constraint-normal-axis`, `showcase-constraint-curve-direction`, `showcase-constraint-distance-relation-points`, `showcase-constraint-radius`, `showcase-constraint-diameter`, `showcase-constraint-arc-length`, `showcase-constraint-lock-coordinate`, `showcase-constraint-fixed`, `showcase-constraint-point-on-line`, `showcase-constraint-point-on-circle`, `showcase-constraint-midpoint`, `showcase-constraint-concentric`, `showcase-constraint-angle-points`, `showcase-constraint-parallel-points`, `showcase-constraint-perpendicular-points`, `showcase-constraint-point-on-line-points`, `showcase-constraint-point-on-ray-points`, `showcase-constraint-point-on-circle-points`, `showcase-constraint-midpoint-points`, `showcase-constraint-symmetric-points`, `showcase-constraint-planar-symmetric-points`, `showcase-constraint-tangent-line-circle-points`, `showcase-constraint-tangent-circles-points`, `showcase-constraint-arc-length-points`, `showcase-constraint-arc-sweep-angle-points`, `showcase-constraint-arc-sagitta-points`, `showcase-constraint-point-on-curve`, `showcase-constraint-point-curve-distance`, `showcase-constraint-curve-coincident`, `showcase-constraint-curve-tangent`, `showcase-constraint-curve-continuity`, `showcase-constraint-curve-length`, `showcase-constraint-curve-control-point`, `showcase-constraint-system-chord-sagitta`, `showcase-constraint-system-rectangle`, `showcase-constraint-system-local-region`, `showcase-constraint-system-drag`, `showcase-constraint-system-redundant`, `showcase-constraint-system-conflict`, `showcase-constraint-system-budget`, `showcase-constraint-system-trilateration`, `showcase-model-line-loop`, `showcase-model-nested-loops`, `showcase-model-self-crossing`, `showcase-model-cross-faces`, `showcase-model-patch-pull`, `showcase-model-scene-scope`, `showcase-boolean-exact-relations`, `showcase-boolean-exact-rotated`, `showcase-boolean-exact-cutters`, `showcase-boolean-exact-cavity`, `showcase-boolean-exact-cylinder`, `showcase-constraint-system-four-bar`, `showcase-project-parametric-plate`, `showcase-inner-boundary-assignment`, `showcase-polygon-material`, `showcase-polygon-offset`, `polygon_scaling`, `polygon_offset_scaling`, `showcase-topo-manifold-check`, `showcase-topo-winding-check`, `showcase-topo-delete-leaf`, `showcase-topo-join-faces`, `showcase-topo-join-edges`, `showcase-topo-split-edge`, `euler_edit_scaling`, `showcase-registration-icp`, `showcase-registration-ndt`, `showcase-boolean-copy-array`, `showcase-boolean-housing`, `showcase-boolean-precision`, `showcase-mesh-displacement`, `showcase-mesh-surface-properties`, `showcase-mesh-mass-properties`, `delaunay_backend_probe`, `web_planar_boolean`, `web_delaunay_edit`, `web_voronoi_cells`, `web_planar_offset`, `web_planar_stroke` |
| 空间索引与碰撞 / Spatial indexing and collision | BVH、树结构、邻域、宽相与窄相；不是同一个查询后端 | `rcmg-spatial`, `rcmg-collision` | `collision_detection`, `web-bvh`, `showcase-sat-collision`, `showcase-planet-tiles`, `showcase-spatial-kd`, `showcase-spatial-vp`, `showcase-spatial-packed`, `showcase-spatial-lbvh`, `showcase-spatial-dynamic`, `showcase-spatial-rstar`, `showcase-spatial-octree`, `showcase-spatial-grid`, `showcase-spatial-sweep`, `showcase-spatial-morton`, `showcase-spatial-interval`, `showcase-spatial-events`, `showcase-segment-distance-2d`, `showcase-gjk-spheres`, `showcase-gjk-boxes` |
| 数值计算与求解 / Numerical methods and solvers | 线性代数、积分、求根、优化、统计与张量计算 | `rcmg-scalar`, `rcmg-linalg`, `rcmg-calculus`, `rcmg-optim`, `rcmg-stats`, `rcmg-tensor` | `math_advanced`, `web-roots`, `showcase-linear-solve`, `showcase-integration`, `showcase-normal-distribution`, `showcase-tensor-matmul`, `showcase-optimization`, `showcase-sparse-storage`, `showcase-interval-arithmetic`, `showcase-interval-midpoint`, `showcase-curve-differentiation`, `showcase-sobol-2d`, `showcase-adaptive-integration`, `showcase-radical-inverse`, `showcase-halton-2d`, `showcase-halton-3d`, `showcase-hammersley-2d`, `showcase-hammersley-hemisphere`, `showcase-sampled-integral`, `showcase-pi-estimate`, `showcase-atan2-differentiation` |
| 领域流程 / Domain workflows | 游戏、物理、CAD、BIM、机器人及自主系统的原算法适配 | `rcmg-game`, `rcmg-physics`, `rcmg-cad`, `rcmg-bim`, `rcmg-robot`, `rcmg-ai`, `rcmg-autonomous`, `rcmg-constraints` | `showcase-boolean-flange`, `showcase-civil-portal`, `showcase-civil-railway`, `showcase-civil-pier`, `showcase-civil-viaduct`, `cad_features`, `geometric_constraints`, `physics_simple`, `robot_ik`, `showcase-bounded-lcp`, `showcase-noise-field`, `showcase-noise-texture`, `showcase-robot-forward`, `showcase-robot-position-ik`, `showcase-physics-body-data`, `showcase-gravity-integration`, `showcase-pid-control`, `showcase-cad-extrusion`, `showcase-cad-sweep`, `showcase-cad-space-sweep`, `showcase-bim-quantities`, `showcase-constraint-distance`, `showcase-constraint-distance-x`, `showcase-constraint-distance-y`, `showcase-constraint-point-line-distance-points`, `showcase-constraint-parallel-distance-points`, `showcase-constraint-distance-z`, `showcase-constraint-angle`, `showcase-constraint-parallel`, `showcase-constraint-perpendicular`, `showcase-constraint-coincident`, `showcase-constraint-tangent`, `showcase-constraint-circle-tangent`, `showcase-constraint-horizontal`, `showcase-constraint-vertical`, `showcase-constraint-horizontal-points`, `showcase-constraint-vertical-points`, `showcase-constraint-collinear`, `showcase-constraint-symmetric`, `showcase-constraint-equal-length`, `showcase-constraint-equal-radius`, `showcase-constraint-equal-distance`, `showcase-constraint-equal-angle-points`, `showcase-constraint-curve-length-relation`, `showcase-constraint-curve-weight`, `showcase-constraint-normal-axis`, `showcase-constraint-curve-direction`, `showcase-constraint-distance-relation-points`, `showcase-constraint-radius`, `showcase-constraint-diameter`, `showcase-constraint-arc-length`, `showcase-constraint-lock-coordinate`, `showcase-constraint-fixed`, `showcase-constraint-point-on-line`, `showcase-constraint-point-on-circle`, `showcase-constraint-midpoint`, `showcase-constraint-concentric`, `showcase-constraint-angle-points`, `showcase-constraint-parallel-points`, `showcase-constraint-perpendicular-points`, `showcase-constraint-point-on-line-points`, `showcase-constraint-point-on-ray-points`, `showcase-constraint-point-on-circle-points`, `showcase-constraint-midpoint-points`, `showcase-constraint-symmetric-points`, `showcase-constraint-planar-symmetric-points`, `showcase-constraint-tangent-line-circle-points`, `showcase-constraint-tangent-circles-points`, `showcase-constraint-arc-length-points`, `showcase-constraint-arc-sweep-angle-points`, `showcase-constraint-arc-sagitta-points`, `showcase-constraint-point-on-curve`, `showcase-constraint-point-curve-distance`, `showcase-constraint-curve-coincident`, `showcase-constraint-curve-tangent`, `showcase-constraint-curve-continuity`, `showcase-constraint-curve-length`, `showcase-constraint-curve-control-point`, `showcase-constraint-system-chord-sagitta`, `showcase-constraint-system-rectangle`, `showcase-constraint-system-local-region`, `showcase-constraint-system-drag`, `showcase-constraint-system-redundant`, `showcase-constraint-system-conflict`, `showcase-constraint-system-budget`, `showcase-constraint-system-trilateration`, `showcase-model-line-loop`, `showcase-model-nested-loops`, `showcase-model-self-crossing`, `showcase-model-cross-faces`, `showcase-model-patch-pull`, `showcase-model-scene-scope`, `showcase-boolean-exact-relations`, `showcase-boolean-exact-rotated`, `showcase-boolean-exact-cutters`, `showcase-boolean-exact-cavity`, `showcase-boolean-exact-cylinder`, `showcase-constraint-system-four-bar`, `showcase-project-parametric-plate`, `showcase-railway-track`, `showcase-odometry-rigid`, `showcase-boolean-copy-array`, `showcase-boolean-housing`, `showcase-boolean-precision` |
| 平台、加速与绑定 / Platforms, acceleration and bindings | SIMD、可选 GPU 抽象及 C/Python/JS 绑定；设备支持须实测 | `rcmg-simd`, `rcmg-gpu`, `rcmg-ffi` | `web_segment_pair`, `web_polygon`, `web-transform`, `web-bezier`, `web-bvh`, `web-roots`, `showcase-simd-lanes`, `web_planar_boolean`, `web_delaunay_edit`, `web_voronoi_cells`, `web_planar_offset`, `web_planar_stroke` |

## 示例入口

状态顺序：Rust 编译 / Rust 运行 / WASM 编译 / WASM 运行 / 交互 / 线上。

| ID / 标题 | 类型 | 直接模块 | 六阶段状态 |
| --- | --- | --- | --- |
| `showcase-boolean-flange` · 复杂 3D 布尔 · 齿形法兰与复合刀具 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-civil-portal` · 隧道洞门 · 斜切式三心拱与双洞端墙 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-civil-railway` · 铁路圆端形实体墩 · 双向圆弧、顶帽与支承垫石 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-civil-pier` · 公路桥墩 · 圆端独柱、双柱、系梁与斜腿 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-civil-viaduct` · 参数化桥梁 · 下承拱、桁架与箱梁 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `cad_features` · 轮廓拉伸与网格输出 | `rust_example` | rcmg-cad | 通过 / 通过 / 未验 / 未验 / 未验 / 未验 |
| `collision_detection` · 球、包围盒和二维 SAT | `rust_example` | rcmg-collision | 通过 / 通过 / 未验 / 未验 / 未验 / 未验 |
| `geometric_constraints` · 几何约束残差 | `rust_example` | rcmg-constraints | 通过 / 通过 / 未验 / 未验 / 未验 / 未验 |
| `math_advanced` · SVD、特征值与 LU | `rust_example` | rcmg-linalg | 通过 / 通过 / 未验 / 未验 / 未验 / 未验 |
| `physics_simple` · 单刚体重力积分 | `rust_example` | rcmg-physics | 通过 / 通过 / 未验 / 未验 / 未验 / 未验 |
| `robot_ik` · 三关节逆运动学 | `rust_example` | rcmg-robot | 通过 / 通过 / 未验 / 未验 / 未验 / 未验 |
| `segment_pair_checked_measure` · 认证线段距离 CPU 测量 | `performance_probe` | rcmg-geometry | 未验 / 通过 / 未验 / 未验 / 未验 / 未验 |
| `segment_pair_measure` · 三种线段距离入口 CPU 测量 | `performance_probe` | rcmg-geometry | 未验 / 通过 / 未验 / 未验 / 未验 / 未验 |
| `polygon_public_profile` · 公开多边形三角化 CPU 测量 | `performance_probe` | rcmg-mesh | 未验 / 通过 / 未验 / 未验 / 未验 / 未验 |
| `subdivision_profile` · Catmull–Clark 网格细分 CPU 测量 | `performance_probe` | rcmg-mesh | 未验 / 通过 / 未验 / 未验 / 未验 / 未验 |
| `rust_consumer` · 独立 Rust facade 消费者 | `rust_consumer` | rcmg-geometry, rcmg-mesh | 通过 / 通过 / 通过 / 未验 / 未验 / 未验 |
| `web_segment_pair` · 三维线段最近点实验室 | `web_lab` | rcmg-geometry, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `web_polygon` · 带孔多边形三角化实验室 | `web_lab` | rcmg-mesh, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `web-transform` · 齐次矩阵与点变换 | `web_lab` | rcmg-core, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `web-bezier` · 三次曲线与控制点 | `web_lab` | rcmg-curve, rcmg-core, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `web-bvh` · BVH 层次与区域查询 | `web_lab` | rcmg-spatial, rcmg-core, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `web-roots` · 多项式实根隔离 | `web_lab` | rcmg-scalar, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `showcase-linear-solve` · 线性方程与LU分解 | `web_lab` | rcmg-linalg | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-integration` · 数值积分方法与误差 | `web_lab` | rcmg-calculus | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-normal-distribution` · 正态分布与采样 | `web_lab` | rcmg-stats | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-tensor-matmul` · 张量矩阵乘法 | `web_lab` | rcmg-tensor | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-optimization` · 优化轨迹与真实误差 | `web_lab` | rcmg-optim | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-bounded-lcp` · 有界互补约束求解 | `web_lab` | rcmg-constraints | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-sat-collision` · 凸体碰撞与最小分离向量 | `web_lab` | rcmg-collision | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-solid-boolean` · 三维实体集合布尔 | `web_lab` | rcmg-algo | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-noise-field` · 噪声场与程序生成 | `web_lab` | rcmg-game | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-noise-texture` · Perlin R8 灰度纹理 | `web_lab` | rcmg-game | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-ray-batch` · 混合图元射线批查 | `web_lab` | rcmg-geometry | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-polyline-stationing` · 三维折线站位、截段与等弧长采样 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-graph-path` · 图搜索与路径代价 | `web_lab` | rcmg-core | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-loop-subdivision` · 网格Loop细分 | `web_lab` | rcmg-mesh | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-terrain-vector-clip` · 矢量瓦片开挖边界 | `web_lab` | rcmg-algo | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-terrain-earthwork` · 地形挖填方与分级边坡 | `web_lab` | rcmg-mesh | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-nurbs-surface` · 参数曲面与控制网 | `web_lab` | rcmg-surface | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-simd-lanes` · SIMD数据与逐Lane计算 | `web_lab` | rcmg-simd | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-pointcloud-normal` · 点云PCA法线 | `web_lab` | rcmg-algo | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-robot-forward` · 机器人DH运动学 | `web_lab` | rcmg-robot | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-robot-position-ik` · 机器人位置逆运动学 | `web_lab` | rcmg-robot | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-physics-body-data` · 物理规范数据、姿态与米制范围 | `web_lab` | rcmg-physics | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-gravity-integration` · 物理积分与阻尼 | `web_lab` | rcmg-physics | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-pid-control` · 反馈控制与原刚体响应 | `web_lab` | rcmg-autonomous, rcmg-physics | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-cad-extrusion` · CAD轮廓拉伸 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-cad-sweep` · 双孔管廊 · 截面扫掠与折角 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-cad-space-sweep` · 双孔管廊转角对照 · 空间折线精确扫掠 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-bim-quantities` · BIM构件与工程量 | `web_lab` | rcmg-bim | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-disjoint-set` · 并查集合并与分量 | `web_lab` | rcmg-core | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-rollback-set` · 回滚并查集与快照 | `web_lab` | rcmg-core | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-dependency-graph` · 依赖图排序与真实环 | `web_lab` | rcmg-core | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-stable-arena` · 稳定句柄与槽复用 | `web_lab` | rcmg-core | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-segment-schedule` · 时间段树区间与回滚 | `web_lab` | rcmg-core | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-dynamic-connectivity` · 动态增删边与连通查询 | `web_lab` | rcmg-core | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-sparse-storage` · COO压缩与CSR/CSC数据 | `web_lab` | rcmg-linalg | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-interval-arithmetic` · 区间保守计算与拒绝域 | `web_lab` | rcmg-scalar | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-interval-midpoint` · 区间中点：次正规数与极大值 | `web_lab` | rcmg-scalar | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-planet-tiles` · 星球坐标与地形瓦片选择 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-spatial-kd` · KD树近邻与重平衡 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-vp` · VP树精确度量近邻 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-packed` · Packed R树静态范围 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-lbvh` · Morton LBVH建树查询 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-dynamic` · 动态AABB树移动与删除 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-rstar` · R星树增量范围 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-octree` · 松散八叉树范围与更新 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-grid` · 均匀网格移动与删除 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-sweep` · 扫描裁剪碰撞宽相 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-morton` · Morton量化与空间排序 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-interval` · 闭区间树点刺与重叠 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-spatial-events` · 事件日历取消与重排 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-distance` · 几何约束 · 距离 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-distance-x` · 几何约束 · X方向距离 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-distance-y` · 几何约束 · Y方向距离 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-point-line-distance-points` · 几何约束 · 点到支撑线距离 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-parallel-distance-points` · 几何约束 · 平行线间距 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-distance-z` · 几何约束 · Z方向距离 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-angle` · 几何约束 · 线夹角 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-parallel` · 几何约束 · 平行 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-perpendicular` · 几何约束 · 垂直 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-coincident` · 几何约束 · 点重合 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-tangent` · 几何约束 · 线圆相切 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-circle-tangent` · 几何约束 · 两圆内外相切 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-horizontal` · 几何约束 · 水平 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-vertical` · 几何约束 · 竖直 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-horizontal-points` · 几何约束 · 两点水平 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-vertical-points` · 几何约束 · 两点竖直 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-collinear` · 几何约束 · 三点共线 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-symmetric` · 几何约束 · 轴对称 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-equal-length` · 几何约束 · 等长 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-equal-radius` · 几何约束 · 等半径 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-equal-distance` · 几何约束 · 等距离 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-equal-angle-points` · 几何约束 · 两组三点等角 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-constraint-curve-length-relation` · 几何约束 · 线弧等长、比例与差值 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-constraint-curve-weight` · 几何约束 · 从曲线中点反求权重 | `web_lab` | rcmg-cad | 未验 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `showcase-constraint-normal-axis` · 几何约束 · 有向轴驱动圆平面 | `web_lab` | rcmg-cad | 未验 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `showcase-constraint-curve-direction` · 几何约束 · 有向轴驱动曲线切线 | `web_lab` | rcmg-cad | 未验 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `showcase-constraint-distance-relation-points` · 几何约束 · 长度比与长度差 | `web_lab` | rcmg-cad | 未验 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `showcase-constraint-radius` · 几何约束 · 半径 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-diameter` · 几何约束 · 直径 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-arc-length` · 几何约束 · 圆弧长度 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-lock-coordinate` · 几何约束 · 锁定坐标 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-fixed` · 几何约束 · 固定实体 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-point-on-line` · 几何约束 · 点在线上 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-point-on-circle` · 几何约束 · 点在圆上 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-midpoint` · 几何约束 · 中点 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-concentric` · 几何约束 · 同心 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-angle-points` · 几何约束 · 端点定义夹角 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-parallel-points` · 几何约束 · 端点线平行 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-perpendicular-points` · 几何约束 · 端点线垂直 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-point-on-line-points` · 几何约束 · 点在端点线 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-point-on-ray-points` · 几何约束 · 点在射线 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-point-on-circle-points` · 几何约束 · 点在三点定义圆 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-midpoint-points` · 几何约束 · 端点中点 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-symmetric-points` · 几何约束 · 端点轴对称 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-planar-symmetric-points` · 几何约束 · 平面对称 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-tangent-line-circle-points` · 几何约束 · 端点线与圆相切 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-tangent-circles-points` · 几何约束 · 端点定义圆相切 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-arc-length-points` · 几何约束 · 三点圆弧长度 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-arc-sweep-angle-points` · 几何约束 · 圆弧有向扫角 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-arc-sagitta-points` · 几何约束 · 圆弧弓高驱动 | `web_lab` | rcmg-cad | 未验 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `showcase-constraint-point-on-curve` · 几何约束 · 点在参数曲线 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-point-curve-distance` · 几何约束 · 点到参数曲线定距 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-curve-coincident` · 几何约束 · 曲线接点重合 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-curve-tangent` · 几何约束 · 曲线接点相切 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-curve-continuity` · 几何约束 · 曲线G0/G1/G2连续 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-curve-length` · 几何约束 · 参数曲线长度 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-constraint-curve-control-point` · 几何约束 · 曲线控制点定位 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-system-chord-sagitta` · 弦长与弓高约束 · 有限弧投影 | `web_lab` | rcmg-cad | 未验 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `showcase-constraint-system-rectangle` · 完整矩形草图 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-system-local-region` · 局部重算与独立区域 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-system-drag` · 交互拖动与硬约束 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-system-redundant` · 一致冗余约束 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-system-conflict` · 冲突诊断 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-system-budget` · 迭代预算与恢复 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-system-trilateration` · 三维三边定位 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-model-line-loop` · 逐笔闭环成面 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-model-nested-loops` · 三级嵌套分区 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-model-self-crossing` · 自交线网与多面 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-model-cross-faces` · 跨面和超出边界画线 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-model-patch-pull` · 实体面画线和局部推拉 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-model-scene-scope` · 场景内独立对象与编辑作用域 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-boolean-exact-relations` · 相交、分离、包含、重合与相切 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-boolean-exact-rotated` · 旋转与不等尺寸实体布尔 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-boolean-exact-cutters` · 多个工具连续切削 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-boolean-exact-cavity` · 内腔布尔与闭壳 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-boolean-exact-cylinder` · 解析圆柱开孔 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-constraint-system-four-bar` · 四连杆机构：驱动与闭环联动 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-project-parametric-plate` · 安装底板：尺寸草图到多槽实体 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-curve-segment` · 三维曲线段与双精度采样 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-railway-track` · 米制轨道、轨枕与分块 | `web_lab` | rcmg-game | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-segment-distance-2d` · 二维边界最近距离与双精度 | `web_lab` | rcmg-spatial | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-inner-boundary-assignment` · 材料孔与点边界的原身份归属 | `web_lab` | rcmg-topo | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-analytic-precision` · 原生精度与解析几何 | `web_lab` | rcmg-geometry, rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-parametric-native` · 十种曲线：原生 f64 与精度损失 | `web_lab` | rcmg-curve | 未验 / 未验 / 未验 / 通过 / 通过 / 未验 |
| `showcase-curve-differentiation` · 曲线的一阶与二阶微分 | `web_lab` | rcmg-curve, rcmg-calculus | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-polygon-material` · 多边形材料域：布尔、孔与自交 | `web_lab` | rcmg-topo | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-polygon-offset` · 轮廓偏移与笔划：孔、分裂和端帽 | `web_lab` | rcmg-topo | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `polygon_scaling` · 材料域布尔规模测量 | `performance_probe` | rcmg-topo | 通过 / 通过 / 不适用 / 不适用 / 不适用 / 未验 |
| `polygon_offset_scaling` · 直边材料偏移规模探针 | `performance_probe` | rcmg-topo | 通过 / 通过 / 不适用 / 不适用 / 不适用 / 不适用 |
| `showcase-sobol-2d` · Sobol二维数字网 | `web_lab` | rcmg-stats | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-adaptive-integration` · 自适应积分：收敛与预算终止 | `web_lab` | rcmg-calculus | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-topo-manifold-check` · 顶点与边的流形检查 | `web_lab` | rcmg-topo | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-topo-winding-check` · 相邻面的绕序 | `web_lab` | rcmg-topo | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-topo-delete-leaf` · 删除悬枝与叶端点 | `web_lab` | rcmg-topo | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-topo-join-faces` · 删除共边并合并面 | `web_lab` | rcmg-topo | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-topo-join-edges` · 合并两条边并删除中点 | `web_lab` | rcmg-topo | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-topo-split-edge` · 拆分共边并同步两个面环 | `web_lab` | rcmg-topo | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `euler_edit_scaling` · 真实原子拓扑编辑规模测量 | `performance_probe` | rcmg-topo | 通过 / 通过 / 不适用 / 不适用 / 不适用 / 未验 |
| `showcase-gjk-spheres` · 球体接近、分离与未决 | `web_lab` | rcmg-collision | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-gjk-boxes` · 盒体接触与退化维度 | `web_lab` | rcmg-collision | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-registration-icp` · ICP：点云刚体配准 | `web_lab` | rcmg-algo | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-registration-ndt` · NDT：高斯体素配准 | `web_lab` | rcmg-algo | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-odometry-rigid` · 里程计：机体坐标前进与转弯 | `web_lab` | rcmg-autonomous | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-radical-inverse` · 数字反转：基数和序号 | `web_lab` | rcmg-stats | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-halton-2d` · 二维Halton：互质基数分布 | `web_lab` | rcmg-stats | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-halton-3d` · 三维Halton：单位立方体 | `web_lab` | rcmg-stats | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-hammersley-2d` · Hammersley：总点数改变分布 | `web_lab` | rcmg-stats | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-hammersley-hemisphere` · Hammersley：立体角均匀半球 | `web_lab` | rcmg-stats | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-boolean-copy-array` · 复制阵列：逐孔布尔与闭合曲面 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-boolean-housing` · 三维布尔：多孔壳体再求交、差、并 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-boolean-precision` · 三维布尔：薄交体与存储精度 | `web_lab` | rcmg-cad | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-polyline-fillet` · 开放折线圆角：真实圆弧与点预算 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-curve-offset-planar` · 平面曲线偏移：采样与终止 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-curve-offset-spatial` · 空间曲线偏移：参考方向投影 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-curve-offset-variable` · 变距曲线偏移：正负距离与细分 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-sample-displacement` · 采样点行：逐点位移与形状校验 | `web_lab` | rcmg-surface | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-polyline-turns` · 折线转角加权位移（非曲率） | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-mesh-displacement` · 网格顶点法线变形（非实体壳） | `web_lab` | rcmg-mesh | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-sampled-integral` · 外部样本积分 | `web_lab` | rcmg-calculus | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-pi-estimate` · 单位圆采样与圆周率 | `web_lab` | rcmg-stats | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-mesh-surface-properties` · 面积与面积质心 | `web_lab` | rcmg-mesh | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-mesh-mass-properties` · 体积、质心与完整惯性 | `web_lab` | rcmg-mesh | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-curve-split` · 曲线精确切分 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-curve-trim` · 曲线区间截取 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-cubic-offset-fit` · 偏移曲线：可编辑Bezier逼近 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-atan2-differentiation` · 方向角自动微分：尺度与真实导数 | `web_lab` | rcmg-calculus | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-curve-coincidence-proof` · 曲线完整区间同一性：认证与未知 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-curve-planar-degeneracy` · XY区间退化：证明与未知 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-curve-plane-search` · 曲线与平面求交 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-native-domain-mapping` · 原生参数与周期回绕 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-analytic-line-offset` · 解析直线偏移与支持线拾取 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-analytic-circular-offset` · 解析圆弧偏移与半径消失 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-planar-line-query` · 线段求交与精度 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-planar-bezier-query` · 贝塞尔与直线求交 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-planar-self-query` · 曲线自交 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 通过 |
| `showcase-linear-domains` · 线段、射线与整线 | `web_lab` | rcmg-geometry | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `showcase-curve-linear-query` · 曲线与射线求交 | `web_lab` | rcmg-curve | 通过 / 通过 / 通过 / 通过 / 通过 / 未验 |
| `delaunay_backend_probe` · Delaunay后端选型与高重连更新诊断（原生实验） | `performance_probe` | rcmg-algo | 通过 / 通过 / 不适用 / 不适用 / 不适用 / 不适用 |
| `web_planar_boolean` · 多孔板布尔：正式f64接口 / Polygon Boolean API | `web_lab` | rcmg-topo, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 未验 |
| `web_delaunay_edit` · 点集Delaunay：编辑、身份与退化 / Delaunay point editing | `web_lab` | rcmg-algo, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 未验 |
| `web_voronoi_cells` · Voronoi：对偶、孔域与分片 / Voronoi dual and clipped cells | `web_lab` | rcmg-algo, rcmg-topo, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 未验 |
| `web_planar_offset` · 闭材料偏移：孔、分裂与合并 / Material offsets | `web_lab` | rcmg-topo, rcmg-curve, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 未验 |
| `web_planar_stroke` · 线笔划：端帽、连接与重叠 / Polyline strokes | `web_lab` | rcmg-topo, rcmg-curve, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 未验 |

## 数据结构与算法模块

下表是原 Owner 的代表性入口导航，不复制算法实现、全仓符号索引或功能认证表。依赖模块使用 `support_modules` 记录；只有直接展示才进入 `example_ids`。

| 模块 / 层 | 公共数据合同 | 算法入口 | 直接示例 / 缺口 |
| --- | --- | --- | --- |
| [rcmg-simd](../../crates/rcmg-simd/README.md) / L0 | F32x4 / F64x2 / I32x4 / U32x4 | 向量逐分量运算与平台分派 | `showcase-simd-lanes` |
| [rcmg-gpu](../../crates/rcmg-gpu/README.md) / L6 | GpuBackend / BufferDescriptor / BufferHandle | compute / batch_ops / kernels；后端须独立验收 | **缺少直接示例** |
| [rcmg-ffi](../../crates/rcmg-ffi/README.md) / L6 | CVec3 / CVec4 / CQuat / CMat4；JS 平铺数组合同 | c_api / python / javascript；只适配原内核 | `web_segment_pair`, `web_polygon`, `web-transform`, `web-bezier`, `web-bvh`, `web-roots`, `web_planar_boolean`, `web_delaunay_edit`, `web_voronoi_cells`, `web_planar_offset`, `web_planar_stroke` |
| [rcmg-core](../../crates/rcmg-core/README.md) / L1 | XYZ / XY / XYZW / Mat2 / Mat3 / Mat4 / Quat；structure_catalog | 向量矩阵运算、图关系及身份/版本数据结构 | `web-transform`, `web-bezier`, `web-bvh`, `showcase-graph-path`, `showcase-disjoint-set`, `showcase-rollback-set`, `showcase-dependency-graph`, `showcase-stable-arena`, `showcase-segment-schedule`, `showcase-dynamic-connectivity` |
| [rcmg-scalar](../../crates/rcmg-scalar/README.md) / L0 | Complex<T> / Interval64 / Expansion64 / Tolerance | 通用复数、区间向外算术、polynomial 求根与认证数值 | `web-roots`, `showcase-interval-arithmetic`, `showcase-interval-midpoint` |
| [rcmg-traits](../../crates/rcmg-traits/README.md) / L0 | VectorSpace / InnerProduct / Matrix / BoundingVolume / Topology | 接口与策略合同；不另持有算法实现 | **缺少直接示例** |
| [rcmg-linalg](../../crates/rcmg-linalg/README.md) / L2 | Eigen2 / Eigen3 / LUDecomposition3 / SVD3 / Jacobian3 | 矩阵分解、线性求解、秩分析与最小二乘 | `math_advanced`, `showcase-linear-solve`, `showcase-sparse-storage` |
| [rcmg-calculus](../../crates/rcmg-calculus/README.md) / L2 | Dual64 / SecondOrderDual64 / SparseGradient / SparseHessian / AutoDiffError / OdeOptions / OdeSample / OdeSolution / OdeEvent / FourierPlan<T> / FftDirection / FourierBudget | finite_difference / integrate / ode / dae / autodiff / fourier (optional fft feature) | `showcase-integration`, `showcase-curve-differentiation`, `showcase-adaptive-integration`, `showcase-sampled-integral`, `showcase-atan2-differentiation` |
| [rcmg-stats](../../crates/rcmg-stats/README.md) / L2 | Normal / Uniform / Poisson / MonteCarlo / ImportanceSampling | 分布、统计量及采样 | `showcase-normal-distribution`, `showcase-sobol-2d`, `showcase-radical-inverse`, `showcase-halton-2d`, `showcase-halton-3d`, `showcase-hammersley-2d`, `showcase-hammersley-hemisphere`, `showcase-pi-estimate` |
| [rcmg-tensor](../../crates/rcmg-tensor/README.md) / L2 | Shape / Tensor（数据、形状、步长） | 索引、广播与张量运算 | `showcase-tensor-matmul` |
| [rcmg-geometry](../../crates/rcmg-geometry/README.md) / L3 | Point3 / Segment3 / AABB / Plane / Triangle3 / AabbInputError (original AABB checked input) / Polygon2 (f32/f64) / AngularNearest2 | distance / projection / intersection / segment_pair / winding | `segment_pair_checked_measure`, `segment_pair_measure`, `rust_consumer`, `web_segment_pair`, `showcase-ray-batch`, `showcase-analytic-precision`, `showcase-linear-domains` |
| [rcmg-curve](../../crates/rcmg-curve/README.md) / L3 | ParametricCurve<T=f32> / CurveJet<T> / CurveControl / CurveEditError / ClosedCurveSegment / CubicBezier / QuadraticBezier / BSpline / NurbsCurve / CircleArc / PolylinePath<'a,T> / PolylineSample<T> / OffsetCurve<T> / OffsetDirection<T> / OffsetSampling<T> / OffsetOptions<T> / OffsetError / CurveOffsetApproximation<T> / CubicOffsetOptions<T> / CurveIntersectionOptions<T,N=2> / CurveIntersectionReport<T,N=2> / UnresolvedCurveRegion<T,N=2> | 原生参数求值、微分、fitting / intersection / offset / fillet_polyline / sample_offset_curve / displace_polyline_turns / split_at / segment_between / split_closed_at / offset_2d_with / curve_plane_intersection_with_options | `web-bezier`, `showcase-polyline-stationing`, `showcase-curve-segment`, `showcase-analytic-precision`, `showcase-parametric-native`, `showcase-curve-differentiation`, `showcase-polyline-fillet`, `showcase-curve-offset-planar`, `showcase-curve-offset-spatial`, `showcase-curve-offset-variable`, `showcase-polyline-turns`, `showcase-curve-split`, `showcase-curve-trim`, `showcase-cubic-offset-fit`, `showcase-curve-coincidence-proof`, `showcase-curve-planar-degeneracy`, `showcase-curve-plane-search`, `showcase-native-domain-mapping`, `showcase-analytic-line-offset`, `showcase-analytic-circular-offset`, `showcase-planar-line-query`, `showcase-planar-bezier-query`, `showcase-planar-self-query`, `showcase-curve-linear-query`, `web_planar_offset`, `web_planar_stroke` |
| [rcmg-surface](../../crates/rcmg-surface/README.md) / L3 | NurbsSurface / PlaneSurface / TrimmedSurface / TrimLoop | nurbs_differential / analysis / intersection / operations | `showcase-nurbs-surface`, `showcase-sample-displacement` |
| [rcmg-mesh](../../crates/rcmg-mesh/README.md) / L3 | HalfedgeMesh / HalfEdgeMesh / PlanarPolygonVertex / PolygonTriangulationOptions / IndexedPolygonMesh<T=f32> / MeshDisplacementLimits / SurfaceProperties / BoundaryMassProperties / MeshMeasureOptions / TriangleWinding / EarthworkGrid / HeightfieldEarthwork | triangulation / constrained / subdivision / simplification / neighborhood / polygon_unit_normal / displace_vertices_by_face_normals / measurement / orientation | `polygon_public_profile`, `subdivision_profile`, `rust_consumer`, `web_polygon`, `showcase-loop-subdivision`, `showcase-terrain-earthwork`, `showcase-mesh-displacement`, `showcase-mesh-surface-properties`, `showcase-mesh-mass-properties` |
| [rcmg-topo](../../crates/rcmg-topo/README.md) / L3 | BRepTopology / PreparedParameterLoop / PolygonSet / PolygonRegion / PolygonBoundary / PolygonEdgeSource / BooleanOp / BRep / BRepEditMap / BRepEditReport / BRepOperationError | polygon（平面材料集合） / exact_brep / pcurve_domain / planar_arrangement / tessellation / validation / derived Euler（有界原子增删拆并，有限本地验收） | `showcase-inner-boundary-assignment`, `showcase-polygon-material`, `showcase-polygon-offset`, `polygon_scaling`, `polygon_offset_scaling`, `showcase-topo-manifold-check`, `showcase-topo-winding-check`, `showcase-topo-delete-leaf`, `showcase-topo-join-faces`, `showcase-topo-join-edges`, `showcase-topo-split-edge`, `euler_edit_scaling`, `web_planar_boolean`, `web_voronoi_cells`, `web_planar_offset`, `web_planar_stroke` |
| [rcmg-algo](../../crates/rcmg-algo/README.md) / L4 | BooleanEngine / MeshVertex / MeshTriangle / IcpTarget / ICPReport<T> / NdtTarget / NdtReport | boolean / fillet / mesh_processing / pointcloud | `showcase-solid-boolean`, `showcase-terrain-vector-clip`, `showcase-pointcloud-normal`, `showcase-registration-icp`, `showcase-registration-ndt`, `delaunay_backend_probe`, `web_delaunay_edit`, `web_voronoi_cells` |
| [rcmg-spatial](../../crates/rcmg-spatial/README.md) / L3 | BVH / BvhIndex / PackedRTree / KdTree / OctreeIndex / DynamicAabbTree | 统一查询端口、构建、更新、遍历及工作预算 / BVH::try_build_with_options / query_aabb_intersections / refit_checked / median_build_capacity_bound | `web-bvh`, `showcase-planet-tiles`, `showcase-spatial-kd`, `showcase-spatial-vp`, `showcase-spatial-packed`, `showcase-spatial-lbvh`, `showcase-spatial-dynamic`, `showcase-spatial-rstar`, `showcase-spatial-octree`, `showcase-spatial-grid`, `showcase-spatial-sweep`, `showcase-spatial-morton`, `showcase-spatial-interval`, `showcase-spatial-events`, `showcase-segment-distance-2d` |
| [rcmg-optim](../../crates/rcmg-optim/README.md) / L2 | BFGS / GradientDescent / NewtonMethod / LevenbergMarquardt | least_squares / constrained / local_refinement / solver_policy | `showcase-optimization` |
| [rcmg-collision](../../crates/rcmg-collision/README.md) / L4 | Polygon2D / SATResult / PenetrationInfo / TimeOfImpact | GJK / SAT / EPA / ccd / broadphase / contact_manifold | `collision_detection`, `showcase-sat-collision`, `showcase-gjk-spheres`, `showcase-gjk-boxes` |
| [rcmg-constraints](../../crates/rcmg-constraints/README.md) / L4 | GeometricConstraint / Constraint / SolverConfig / RigidBodyState | 残差、迭代求解、秩和冲突诊断 | `geometric_constraints`, `showcase-bounded-lcp` |
| [rcmg-game](../../crates/rcmg-game/README.md) / L5 | Transform / PerspectiveCamera / OrthographicCamera / Frustum | animation / noise / pcg / sampling / ballistics | `showcase-noise-field`, `showcase-noise-texture`, `showcase-railway-track` |
| [rcmg-physics](../../crates/rcmg-physics/README.md) / L5 | RigidBodyDescriptor / PhysicsShape / RigidBodyState / RigidBodyId / RigidBody / PhysicsWorld / Island / PhysicsMaterial | 规范刚体与形状校验、米制局部/世界范围；Integrator、积分、岛、休眠与物理世界调度 | `physics_simple`, `showcase-physics-body-data`, `showcase-gravity-integration`, `showcase-pid-control` |
| [rcmg-cad](../../crates/rcmg-cad/README.md) / L5 | Profile；api 专业子域与 structure_catalog | api / extrude / 精确特征、布尔、装配与交换格式 | `showcase-boolean-flange`, `showcase-civil-portal`, `showcase-civil-railway`, `showcase-civil-pier`, `showcase-civil-viaduct`, `cad_features`, `showcase-cad-extrusion`, `showcase-cad-sweep`, `showcase-cad-space-sweep`, `showcase-constraint-distance`, `showcase-constraint-distance-x`, `showcase-constraint-distance-y`, `showcase-constraint-point-line-distance-points`, `showcase-constraint-parallel-distance-points`, `showcase-constraint-distance-z`, `showcase-constraint-angle`, `showcase-constraint-parallel`, `showcase-constraint-perpendicular`, `showcase-constraint-coincident`, `showcase-constraint-tangent`, `showcase-constraint-circle-tangent`, `showcase-constraint-horizontal`, `showcase-constraint-vertical`, `showcase-constraint-horizontal-points`, `showcase-constraint-vertical-points`, `showcase-constraint-collinear`, `showcase-constraint-symmetric`, `showcase-constraint-equal-length`, `showcase-constraint-equal-radius`, `showcase-constraint-equal-distance`, `showcase-constraint-equal-angle-points`, `showcase-constraint-curve-length-relation`, `showcase-constraint-curve-weight`, `showcase-constraint-normal-axis`, `showcase-constraint-curve-direction`, `showcase-constraint-distance-relation-points`, `showcase-constraint-radius`, `showcase-constraint-diameter`, `showcase-constraint-arc-length`, `showcase-constraint-lock-coordinate`, `showcase-constraint-fixed`, `showcase-constraint-point-on-line`, `showcase-constraint-point-on-circle`, `showcase-constraint-midpoint`, `showcase-constraint-concentric`, `showcase-constraint-angle-points`, `showcase-constraint-parallel-points`, `showcase-constraint-perpendicular-points`, `showcase-constraint-point-on-line-points`, `showcase-constraint-point-on-ray-points`, `showcase-constraint-point-on-circle-points`, `showcase-constraint-midpoint-points`, `showcase-constraint-symmetric-points`, `showcase-constraint-planar-symmetric-points`, `showcase-constraint-tangent-line-circle-points`, `showcase-constraint-tangent-circles-points`, `showcase-constraint-arc-length-points`, `showcase-constraint-arc-sweep-angle-points`, `showcase-constraint-arc-sagitta-points`, `showcase-constraint-point-on-curve`, `showcase-constraint-point-curve-distance`, `showcase-constraint-curve-coincident`, `showcase-constraint-curve-tangent`, `showcase-constraint-curve-continuity`, `showcase-constraint-curve-length`, `showcase-constraint-curve-control-point`, `showcase-constraint-system-chord-sagitta`, `showcase-constraint-system-rectangle`, `showcase-constraint-system-local-region`, `showcase-constraint-system-drag`, `showcase-constraint-system-redundant`, `showcase-constraint-system-conflict`, `showcase-constraint-system-budget`, `showcase-constraint-system-trilateration`, `showcase-model-line-loop`, `showcase-model-nested-loops`, `showcase-model-self-crossing`, `showcase-model-cross-faces`, `showcase-model-patch-pull`, `showcase-model-scene-scope`, `showcase-boolean-exact-relations`, `showcase-boolean-exact-rotated`, `showcase-boolean-exact-cutters`, `showcase-boolean-exact-cavity`, `showcase-boolean-exact-cylinder`, `showcase-constraint-system-four-bar`, `showcase-project-parametric-plate`, `showcase-boolean-copy-array`, `showcase-boolean-housing`, `showcase-boolean-precision` |
| [rcmg-ai](../../crates/rcmg-ai/README.md) / L5 | MLPLayer / MLP / SDFNetwork | differentiable / neural；通用点云计算直接归Algo | **缺少直接示例** |
| [rcmg-robot](../../crates/rcmg-robot/README.md) / L5 | Joint / JointType / KinematicChain / RobotJacobian | 运动学、动力学、RRTPlanner / RRTStarPlanner | `robot_ik`, `showcase-robot-forward`, `showcase-robot-position-ik` |
| [rcmg-bim](../../crates/rcmg-bim/README.md) / L5 | IfcEntity / IfcWall / QuantityItem / SpatialRelation | ifc_io / quantity / spatial | `showcase-bim-quantities` |
| [rcmg-autonomous](../../crates/rcmg-autonomous/README.md) / L5 | GridMap / Waypoint / AStarPlanner / HybridAStarPlanner | planning / control / localization / mapping / perception | `showcase-pid-control`, `showcase-odometry-rigid` |

## 路径与维护

`source.root=rcmg` 以独立库根为基准；在 Xor 源树中对应 `rcmg/`。`source.root=xor` 以 Xor 根为基准；独立导出时 `examples/oss-rcmg-*`搬入 RCMG 根的同名 `examples/`。原始验收附件留在 Xor，未假装随库分发。

`visual_url` 是部署站点根相对地址，可供 Pages 目录建立链接；有 URL 不等于已部署。所有线上状态仍须实际访问和交互证据。

从独立 RCMG 根执行；默认 `standalone` 只查本包，绝不回溯 Xor 祖先目录：

```text
python tools/examples_catalog.py check
python tools/examples_catalog.py summary
python tools/examples_catalog.py render
```

从 Xor 源树根执行时必须显式指定布局：

```text
python rcmg/tools/examples_catalog.py check --layout xor
python rcmg/tools/examples_catalog.py render --layout xor
```

独立导出不携带的 Xor 验收原件计为 `recorded_external`：保留历史状态和范围，但本机没有重新核验该证据。源文件、绑定、宿主与 Cargo 目标不能因此跳过。已带 `xor-export` 元数据的导出库禁止使用 `--layout xor` 借用外部文件。

校验器核对 workspace、Cargo example 目标、重复入口、源文件、模块关联、证据路径及摘要一致性。它不执行 Cargo，不推断编译/运行结果，也不修改算法。源码或构建身份改变后，由实际验收者更新对应 checks，不能自动继承旧结果。

新增示例先复用原数据结构和算法，以用户任务组合输入、输出、错误与交互；不要给每个函数另造一页。性能程序的 std::time/CLI 输出需要 Web 宿主适配，有界输入及 Worker 调度不能改变数值精度或用 JS 复制 Rust 内核。
