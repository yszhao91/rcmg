# rcmg-algo

组合通用几何、空间分割和拓扑能力，提供三角实体布尔、点列圆角、网格处理、点云和普通二维Delaunay。CAD领域作者/命令在rcmg-cad；BRep拓扑及二维材料布尔/偏移归rcmg-topo，判号原语归rcmg-geometry。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L4-algorithms/rcmg-algo.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_algo::pointcloud::icp::{icp, IcpTarget, ICPOptions};
use rcmg_core::XYZ;
let source = [XYZ::new(0.0_f64,0.,0.), XYZ::new(1.,0.,0.), XYZ::new(0.,2.,0.)];
let target_points = source.map(|p| p + XYZ::new(0.1,0.,0.));
let target = IcpTarget::new(&target_points, 100)?;
let report = icp(&source, &target, ICPOptions::default())?;
assert!(report.result.error < 1e-8);
# Ok::<(), rcmg_algo::pointcloud::PointCloudError>(())
```

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 普通二维点集DT（0.2） | `delaunay2::Delaunay2`、`DelaunaySnapshot`、借用站点/邻域 | 原生f64，来源cohort、低维、CCW三角/对边/凸包，点定位/最近邻及原子编辑；不是CDT/三维剖分；Voronoi为同源借用视图 | [源码](src/delaunay2/mod.rs) |
| 三角实体布尔 | `BooleanEngine`、`BooleanResult`；集合操作直接用 `rcmg_topo::BooleanOp` | 双向 BSP 分类、共面处理、边界清理、可选拓扑重建 | [源码](src/boolean/engine.rs) |
| 曲线/曲面关系 | 布尔子模块的求交与曲面求交接口 | 组合现有曲线、曲面和空间核；支持范围随几何族及终止报告区分 | [源码](src/boolean/mod.rs) |
| 圆角点列 | `FilletParams`、`fillet_edge`、`variable_radius_fillet` | 恒半径拐角圆弧采样与有限的变半径采样 | [源码](src/fillet.rs) |
| 网格处理 | `Mesh`、`MeshVertex`、`MeshTriangle` | 三角网格表示及平滑、清理/简化相关处理 | [源码](src/mesh_processing.rs) |

| 通用点云 | `pointcloud` 的采样、checked PCA 与 `ICPOptions<T>`/`IcpTarget`/`ICPReport<T>` | 准备后复用Spatial原f64 VP-tree、原Linalg SVD；ICP原生f32/f64，显式初值/对应距离/终止 | [源码](src/pointcloud/mod.rs) |

## 输入、结果与能力边界

- `BooleanEngine` 输入是闭合、有向、满足容差质量要求的三角实体；`tolerance` 是模型空间绝对容差。合法正值沿旧合同不小于 `1e-8`，非法配置在执行时拒绝。
- 布尔结果包含有向三角形、可选 `TopologyMesh` 和清理诊断。重建失败传播 `TopologyFailed`；有结果不能反推任意输入的流形性已被完整认证。
- 旧 `offset` 模块已退役：常量平移直接用 Core 的 `p + direction * distance`；转角加权位移直接用 Curve 的 `displace_polyline_turns`；顶点法向变形直接用 Mesh 的 `displace_vertices_by_face_normals`。原用途保留，错误的曲率/实体壳名称及重复 `OffsetCurve` DTO 不保留。
- 闭合平面材料偏移用 `rcmg_topo::polygon::offset_polygons`，正值外扩、负值内缩；空间环先用原 `PlaneSurface<f64>` 与 `project_polygon_contours` 检查共面。离散顶点变形不等于真正等距实体壳；该能力仍未完整交付。
- `variable_radius_fillet` 等半径分支复用恒半径圆弧；不等半径仍是半径族中点采样，不保证两端切向与指定曲率律。实体边的工程圆角使用 CAD 对应合同。
- 网格处理的 `Mesh` 与 Topo 作者拓扑不是同一数据类型；跨域使用要保留调用方的来源关系。约束求解、碰撞检测分别属于 `rcmg-constraints`、`rcmg-collision`，不是本库缺失的同名模块。

## 示例与平台

统一目录包含网格布尔、PCA、ICP和NDT独立网页入口。源码中有布尔和圆角回归；原偏移用途回归随 Owner 迁移；测试与面向用户的可视化示例分别登记，不能相互充数。

默认 `std`；依赖现有 Curve、Surface、Mesh、Topo、Spatial 等公共库。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。


## 点云Owner迁移与配准 / Point-cloud ownership and registration

点云采样/PCA/ICP的唯一正文从AI归集到本库，旧AI路径与导出已删除。原生f64 ICP
不先窄化f32；`IcpTarget::new`准备一次，可跨`icp`调用复用且保持只读。返回RMS对应
真实公开矩阵，并与matched/source数量一起解释；`Stationary`和`IterationLimit`不能
当作`Converged`。None初值明确先对齐质心；Some矩阵严格按原作者初值执行。
普通采样与PCA当前仍保原f32合同，不因ICP泛型化而宣称全部点云算法已原生f64。
开发、原生/WASM、交互及公开验收各自以唯一目录为准，不提前签收。

Common point-cloud kernels moved here from AI without a forwarding compatibility layer.
ICP accepts native f32/f64, reuses an immutable prepared Spatial index, and reports the actual
returned transform's RMS, matched count and termination. Stationarity is not convergence.

### NDT统计配准 / Statistical registration

`pointcloud::ndt::NdtTarget::new` 从原生f64目标准备高斯体素，拥有只读模型，可跨调用/线程复用；
`ndt(source, &target, NdtOptions)` 真正调用原Optim LM及解析Jacobian，返回原停止原因、覆盖数、
实际矩阵、代价与迭代诊断。位置/体素m，协方差m²，欧拉参数rad。没有重复实现SVD或优化器。

- 每格至少三个点，默认六个；相对特征值下界稳定平面分布。稀疏/完全重合格不伪造高斯。
- 初值严格使用提供的刚体矩阵。无重叠明确拒绝，所有来源点保留在目标函数内，不删除未匹配点美化得分。
- 平均27邻格高斯响应不是概率或几何距离；目标在邻格切换处为分段光滑。
- 这是局部方法，驻点、代价稳定或预算耗尽不能证明恢复了唯一正确姿态；完整SLAM和全局配准仍另列。
- 模型点/格容量先检查；公开协方差及格坐标无法可靠表示时明确拒绝。没有生产性能或峰值内存认证。

NDT uses a prepared immutable f64 Gaussian grid, analytic derivatives, and the existing Optim LM.
Lengths are metres, covariance is square metres, and angular parameters are radians. All source
points contribute, including uncovered points. Local stationarity and an increased response do
not certify global registration. The active 27-cell neighborhood makes the objective piecewise smooth.

参考：[PCL 1.15.1固定源码](https://github.com/PointCloudLibrary/pcl/blob/3346843ea6b97697a1577293aa9cdf236b5c7ffb/registration/include/pcl/registration/impl/ndt.hpp)，
BSD-3-Clause；仅参考统计目标和稳定策略，没有PCL运行时依赖或复制其优化器。
[Open3D 0.19 ICP说明](https://www.open3d.org/docs/release/tutorial/pipelines/icp_registration.html)用于交叉核对局部配准和评估边界。



采样行位移直接使用 `rcmg_surface::displace_sample_rows`；旧 `OffsetSurface/offset_surface` 及其静默zip截断已移除，无兼容转发。它不等于连续曲面等距偏移。


## 普通点集Delaunay（0.2） / Point-set Delaunay (0.2)

```rust
use rcmg_algo::delaunay2::{Delaunay2, DelaunayOptions};
use rcmg_core::XY;
let input = [(10, XY::new(0.,0.)), (20, XY::new(2.,0.)),
             (30, XY::new(0.,2.)), (40, XY::new(0.,0.))];
let mut graph = Delaunay2::from_points(&input, DelaunayOptions::default())?;
assert_eq!(graph.site_count(), 3); // 同点来源不丢失 / preserve duplicate sources
let edit = graph.move_point(40, XY::new(0.5,0.5))?;
let snapshot = graph.snapshot(1000)?; // 公开数组记录数，不是字节/毫秒
assert_eq!(snapshot.revision, edit.after);
assert_eq!(graph.nearest(XY::new(0.5,0.5))?.unwrap().representative(), 40);
# Ok::<(), rcmg_algo::delaunay2::DelaunayError>(())
```

- 坐标为`Core::XY<f64>`、长度m；原u64身份由调用方管理，不自动复用。不同身份的完全相同位置合组；±0几何合一，但`original_points()`保留作者位模式。重复ID、非有限/越域坐标明确拒绝，不clamp、jitter或容差合点。
- 固定Spade2.15.1安全坐标域：每分量可为0，否则绝对值约`1.793662034335766e-43..=3.2138760885179806e60`m。判号与构造精度分开，不宣称所有f64值或认证Voronoi外心。后端MIT/Apache-2.0；沿既有依赖，不另造CDT。
- 空集/单点/共线是合法维数；线维保真实链边，没有伪造三角。快照三角CCW、对边侧号互反，凸包CCW；数组序号只属于该快照，不能作为长期编辑句柄。修改只接受所属图的原身份。修订不单独充当跨图身份；删除后显式重用同ID是调用方作者/历史策略。
- `site/nearest/neighbors`借用同一后端。邻域按逆时针循环顺序，不保证起点；最近距离并列可取任意最近站点，同位置cohort代表取最小原ID。静态借用不与可变编辑共存，不公开Spade句柄。
- `insert/remove/move_point`失败保持作者、图和修订。相同位模式为`Unchanged`；只改来源为`SourcesOnly`；真实插删为`Local`；删除连接度超阈值为明确的`Rebuilt`。移动先插新站点，内部可能暂多一站点；最终容量仍严格验证。重建使用临时候选，成功后替换。
- 公开工作预算按验证/来源整理/归组/后端调用等记录计，不是指令、比较次数或毫秒。`*_with`在公开阶段/记录之间可取消，标准排序和后端原子调用内部不可抢占；提交后不会再返回取消冒充回滚。分配失败按Rust全局策略处理，未承诺OOM回滚或全进程内存上界。
- 构建默认Hierarchy增量，轴排序和批构建显式可选；数据整理恢复原首出现顺序，不以偷偷重排输入获得性能。`snapshot`容量是各返回数组的记录总数，不含后端/临时索引和Vec头。

**English.** `Delaunay2` owns ordinary Euclidean 2D f64 triangulation, author-supplied u64 IDs and duplicate-position cohorts. It preserves authored bits, low-dimensional sets and source identity through edits. Snapshots have CCW triangles, reciprocal triangle-side adjacency and a hull; their indices are snapshot-local. Borrowed queries use the same backend. Rejected edits preserve the previous state; high-degree removal explicitly rebuilds rather than pretending to be local. Counts are staged work/record budgets, not real-time or process-memory guarantees. Fixed Spade numeric limits apply. This is not CDT, 3D tetrahedralization or certified Voronoi construction. See the [canonical JS/TS/Worker contract](https://yszhao91.github.io/rcmg/docs/WEB_AND_RUST_USAGE.html); published0.1.0 packages do not contain this0.2 API.

## 同源Voronoi、有限域裁剪（0.2） / Voronoi and finite domains

`graph.voronoi()`是原DT只读视图，`cell(id)`借用同一来源/邻接；不存在另一张可变站点图。
`snapshot`将原三角外心、无向原边与对偶边、站点单元和有向关联保持在同一修订。
有限段、朝外射线、共线整条平分线分别表达；精确共圆零长边保留并标记，不jitter输入。
原Geometry检查外心与半平面交点：精确判号不等于精确代数坐标，结果是带真实坐标区间的f64估计。

`cell.clip_to_domain(&[Polygon2<f64>], PolygonOptions, control)`先由原邻域限制凸单元，
再复用Topo原布尔与凹/孔域相交，可输出多个区域。域外站点不忽略；单站点覆盖整域，
共线内站点为条带；无正面积交集合法为空。输入域、邻域中间表和全阶段工作分别计费。
构造坐标包围大于显式材料容差时明确失败，不能用误差不明的坐标伪造精度成功。
最终材料继续原`PolygonSet`，边来源连接输入domain/凸包围环，保邻站来源及框边映射。

```rust
use rcmg_algo::delaunay2::Delaunay2;
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
let graph=Delaunay2::from_points(&[(7,XY::new(-1.,0.)),(9,XY::new(1.,0.))],Default::default())?;
let domain=Polygon2::new(vec![XY::new(-2.,-2.),XY::new(2.,-2.),XY::new(2.,2.),XY::new(-2.,2.)]);
let result=graph.voronoi().cell(7)?.clip_to_domain(&[domain],Default::default(),|_|true)?;
assert!((result.material.area_m2()?-8.).abs()<1e-9);
# Ok::<(),Box<dyn std::error::Error>>(())
```

**English.** The dual borrows the original graph. It preserves segments, rays, full bisector lines,
cocircular zero-length edges, source cohorts and revision-local incidence. Checked constructions
carry intervals instead of claiming exact algebraic coordinates. Finite concave/holed domains are
clipped through the unique Topo kernel and may yield multiple pieces. Bounds, provenance and
cumulative work are explicit; output precision must fit the caller's material tolerance.
Eight independent editable Worker pages and formal TypedArray bindings share these owners.
Local finite acceptance does not certify production maturity, all numeric ranges or tail latency.

## 平面工程边界的矢量裁剪页

`vector_tile::VectorClipTile::build` 使用同一局部 XZ 平面上的 f64 有向闭合轮廓和矩形范围（m）。外环逆时针，孔顺时针，裁剪取正绕数。输入应表示合法的面域，洞在所属外环内。重叠面域取并，页内面积单位 m²。调用者先用空间索引筛选本页相关区域，保留包围本页的轮廓和孔。不得仅按端点是否在页内过滤。

每轴索引格数为 1 至 64 的二次幂。格头记录候选偏移、数量和已知奇偶性，精度取决于页覆盖范围和局部 f32 表达。单页至多 4,194,304 个 u32，分桶工作量上限为 16,777,216 次格边检查。超出预算、拓扑失败或非零边坍缩时返回错误。调用者可缩小页范围重建，并在同修订数据完整前保留上一版。边界采样使用半开射线，贴边值受量化影响。严禁用像素或页内探针代替工程测量。密集边界仍需继续实测。

`words()` 提供只读页。设备实现见 rcmg-gpu 的 `kernels::VECTOR_TILE_WGSL`。Web/MCP 示例 `terrain-vector-clip` 可比较相邻页与修改索引密度后的查询。
