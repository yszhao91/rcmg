# RCMG 更新日志

## 0.4.0 · 合并 Release 3 与 Release 4

- R3 提供有向有限弧、尺寸事务、拖动回滚、长圆槽法兰及结果面追踪。
- R4 通过 57 种关系、曲线接续和多种参数化工程装配扩展建模，统一原生与 MCP 调用。点集三角化保留原序并改进定位起点。
- [版本说明与迁移](releases/0.4.0.md)分别列出两阶段功能、单位、数值及兼容性边界。

## 0.3.0-rc.1 历史候选

- 有向有限弧投影、分割、裁剪与直线、双弧求交，区分切点、横截和未认证覆盖。
- 平面草图支持弧尺寸驱动、局部编辑、冲突诊断与失败回滚。原生与 Web 使用同一求解器。
- 多孔法兰从长圆槽轮廓追到拉伸侧面及布尔结果，保留拆分面集合。
- [候选验收范围](releases/0.3.0.md)与 0.2.0 注册包分开。两阶段合并到 0.4.0。

## 0.2.0 — 二维区域、点集与对偶 / Planar regions and duality

- 正式f64材料布尔、闭轮廓偏移/开放笔划出站；保孔、来源、预算和失败语义。
- 同源普通二维Delaunay/Voronoi、原u64身份/cohort、邻接、原子编辑及凹/孔域裁剪。
- JS/TS完整绑定、Node/Vite/独立Worker真实安装；各项独立参数化demo及复杂2D/3D布尔。
- 修复圆内判号临时矩阵分配热点、精确展开重复分配；不改变精度域与原始输入。
- 不宣称3D BRep全面f64或全算法成熟；实际渠道状态见[版本台账](releases/0.2.0.md)。

本文档记录0.1.0的变更与历史开发记录。注册站版本与GitHub Release分别核验，
历史规划标题不代表曾经发布过对应版本。

This log distinguishes verified publications from historical development notes.
An old version heading is not evidence of a published package or release tag.

格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/)，
版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

---

## 0.1.0 — 2026-12-13

### npm 0.1.0 正式包 / npm 0.1.0 publication — 2026-12-12

- `npm install @xort/rcmg@0.1.0`：七个显式JS/TS接口；原生Rust能力不会自动成为JS导出。真实注册站tgz的153文件、SHA-512与发布前制品一致；独立安装、Node ESM/CJS、严格TS及运行通过。
- Seven explicit APIs, native Rust kernels, browser/Node conditional exports and bundled TypeScript declarations. The actual registry artifact and independent consumers were verified.
- 29个Rust注册包的官方归档、独立原生/full+fft/WASM、七接口运行及锁校验和已核验。最终Tag与GitHub Release以公开记录为准；原限定输入域和后续算法缺口继续保留。


### 有界性能收口 / Bounded performance

- 低阶Bezier的临时控制多边形使用栈工作区，保留原f32/f64求值次序和高阶路径；新增零临时堆分配、独立Bernstein及高阶相等性合同。
- 版本化八孔bench与四尺度/方向回归共享夹具；明确m与130mm零件、生产优化及测量边界，保留原130m压力样本，不以改尺度伪装提速。


### GPU不可用状态与规范描述 / Unavailable GPU contracts

- CUDA/CANN构造、内存、复制、提交和同步不再用空操作确认成功；默认信息改为明确未初始化，失败不写目标切片。
- Breaking: CUDA配置构造返回Result，零block不再除零panic；原正参数布局保持。
- 删除无device/queue、无实际消费者的重复`wgpu_backend::WgpuBackend`及无断言占位测试；新增实际拒绝/不变性/整数边界合同，真实WGPU入口和CPU数学保留。


### 隐式线与无界关系 / Checked affine-line domains（有界公开验收）

- Breaking: `LineParameterDomain`移至`rcmg_geometry::line_incidence`；Curve不保无用别名。原两点参数0/1不归一化，输入不再先计算f32方向。
- Breaking: `intersections_with_line(&line, domain, tolerance_m)`接收原`ParametricCurve::Line`，返回`Result<CurveIntersectionReport<f32,1>, CurveIntersectionError>`。处理错误和unresolved，不将空候选当无交。
- `CertifiedLineOverlap`扩展可选有界/无界边界；有限`ends/into_ends`返回Result，无界用`boundaries/into_boundaries`。原线段入口仍只产生有限边界；实际Topo/CAD消费者同步。
- Breaking: 无公共查询继续返回旧`CurveIntersection`，移除孤立公开导出；改用共同`IntersectionPoint<T>`/检查报告。解析内部只产生双参数种子，不保第二份结果模型或计算无人消费的旧接触标志。
- Geometry唯一`round_within`校验舍入与重建误差；旧Curve私有一维Newton、宿主线线阈值/域epsilon删除。非线性复用共同平面搜索，周期首尾沿原参数规则去重，未承诺完整根认证。
- 两个独立、可调参且支持种子输入的示例已完成固定源Native/WASM/Pages有限验收；不提前宣称整个Release完成。

### 原XY自交检查报告 / Checked XY self-query（有界公开验收）

- Breaking: 原f32 `self_intersections`及Topo策略返回共同Result/Report，交点字段t1/t2；无效输入不再被提升容差后继续计算。
- 自交精化归唯一Optim正文，保原叶域/世界误差与原参数；未完成范围显式SelfIntersectionCoverage，只有XY单射证明可完整无交。
- 单独可编辑示例/种子与原回执同步，隐式线按下一原节点迁移，完整发行各门仍开放。


### 原二维曲线对报告 / Checked planar pair report（有界公开验收）

- Breaking: `ParametricCurve<f32>::intersections_with`与Topo曲线策略的pair查询返回共同Result/Report；原裸Vec调用须处理错误和unresolved。
- 删除私有Line-Line求交/共享端点适配，直接用Geometry认证和同次舍入证据；合法微小交叉/浅角/共线端点不丢失。
- 不抬高几何容差；非Line候选沿原生域保未认证范围，局部精化借用原Optim共同正文及XY投影。
- Xor命令增加覆盖质量；原裁剪/延伸保Metric候选策略，真实失败不再被当作空候选。原协议点字段和作者/历史保持。
- 两个独立页面、11种输入情形，可改实际参数、随机种子和尺度；示例接口不是全库正式SDK。
- 旧self/implicit-line候选合同仍开放，本片不是全f64 CAD作者/所有曲线全域根证书。


### 解析保型偏移 / Analytic type-preserving offset（2026-12-12，公开有限签收4a9e434d）

- 原ParametricCurve新增offset_analytic_2d/offset_distance_2d，f32/f64同核；不改变原Bezier/采样/材料API。
- XY左侧语义明确，Line/Circle/CircularArc保原表示/方向/native域。新增OffsetError::UnsupportedRepresentation。
- 删除Xor解析偏移/拾取私有计算及固定m阈值；保命令、作者身份/构造线/圆弧正值向外与历史。
- 直线与圆弧两个独立示例，九预设、原生精度/多尺度/方向/拾取点可编辑，半径消失明确拒绝。
- 计算与原回执为m，显示比例显式列display_scale_m；不以画布缩放改变算法单位或证明精度。
- 一般曲线拾取仍为既有最近参数候选；不宣称全局最近或全空间曲面offset。


### 周期参数保真与原B-Spline界 / Periodic parameters and original spline bounds（2026-12-12，公开有限签收21605501）

- 修宽原生域内参数提前回绕；f32/f64真实反例、区间证书一致性与AD混合Hessian回归。
- 同一Parametric B-Spline复用原NURBS完整区间核，去除过时的“小分母回退”拒绝理由。
- 正权、原生域、闭端点与原容量保持；Scalar统一value投影替代多余Into约束，不另造类型/算法。
- 原曲线平面示例的NURBS直接消费Parametric原类型；独立参数保真页显式选择f32/f64及周期。
- 图仅显示最后native跨度[0,5]，周期终点单独标点，不画虚假的连续回落线。


### 曲线平面覆盖报告 / Curve–plane coverage（2026-12-12，公开有限签收68b3355f）

- 修原同侧端点直接排除整段的漏根，只有原完整界的向外平面投影可排除。
- 旧 `curve_plane_intersection(curve, origin, normal, tolerance) -> Vec` 改为借用原
  `Plane<T>` 并返回 `Result<CurveIntersectionReport<T,1>, CurveIntersectionError>`。
  `curve_plane_intersection_with_options` 显式配置几何/原生参数阈值与有限工作预算。
- 原 `CurveIntersectionOptions/Report/UnresolvedCurveRegion` 按 native 域数增加默认 `N=2`；
  曲线对仍默认两个域，平面为一个。旧区域 `.first/.second` 改读 `.ranges[0/1]`；
  不再给平面填不存在的第二参数。内部真实调用与原曲线对/自交回归同步。
- 预算/无界/参数不可分保留未完成区域，不用空数组伪装成功；局部接触类型不是重根证明。
- 独立示例分列两穿越、native NURBS、相切、预算和缺界，原始报告保留全部未知域。


### 原生区间证书 / Native interval certificates（2026-12-12，公开有限签收5c3e25bc）

- 原 ParametricCurve 的两项区间证书沿同一 FloatScalar 支持 f32/f64，不另造模型。
- 修 XY 常量 Line 含非有限 Z 仍可获证的问题；完整来源校验保持未知。
- 反向 Line 使用精确互补参数；原生最小正参数不因世界点舍入别名被吞。
- 原精确谓词安全域与向外区间回退明确区分；闭 NURBS 和弧端点策略保持。
- 两个独立示例展示参数对应和 XY 退化三态，含真实调参、种子、原始回执与复制 JS/TS。


### 方向角AD范围 / Angle AD range（2026-12-12，限定公开验收通过）

- 原Dual64/SecondOrderDual64沿完整微分共同归一化，修可表示非零梯度被平方和溢出吞成零、及组合Hessian范围错误。
- 复用规范稀疏梯度/Hessian的已有分配，原libm值/象限保持；原点和不可表示导数继续checked拒绝。
- 独立方向角页面含普通/大/小/轴尺度悬殊四情形，可调方向、尺度、变量空间和阶数；原生/WASM/公开状态分别验收。


### 原生三次偏移 / Native cubic offset（2026-12-12）

- 既有offset_2d在同一ParametricCurve<T>支持f32/f64；Option改Result，Xor保Owner原错。
- 修小尺度误拒绝、斜空间线偏移距离缩短和巨大Z吞掉XY方向；零距离不要求法向。
- 同一Offset法向/错误、Core范数和Bezier正文；返回源参数范围、累计Jet与样点误差。
- 新CubicOffsetOptions提供累计控制点/Jet/深度与取消；不是全域证书或墙钟/总内存保证。
- 公开8039a087三CI、157例430预设2099种子、四线上JS/TS和1996同CI文件已有限签收；生产性能、完整SDK与首个Release仍开放。


### 原生曲线编辑 / Native curve editing（2026-12-12，公开有限签收）

- 原ParametricCurve的切分、截取和闭合互补分支支持原生f32/f64，不另造作者模型。
- 删除固定微区间拒绝与节点1e-6合并；同一插入核修复重复节点的控制点区间。
- 完整圆截取保圆类型；p+1节点保左右断开；数值范围失败不发布成功。
- 两个独立示例页分别展示切分和截取，四种情形各有独立路由，参数/种子可编辑。
- API扩展CurveEditError::NumericRange；其余f64证书、CAD作者与完整Release按原范围继续验收。

*Original Curve editing now shares f32/f64 kernels. Small valid parameter intervals
are accepted, close knots stay distinct and full multiplicity keeps separate limits.
Two focused demos invoke the same native/WASM library, without a frontend kernel.*


- 共同`DifferentiableScalar`迁至Traits；Core浮点合同扩展它，Calculus只拥有Dual和微分调度。
  原`rcmg_calculus::DifferentiableScalar`调用直接改用`rcmg_traits::DifferentiableScalar`。
  同一`ParametricCurve<T>`求值/解析Jet/控制点/固定弧长与`Curve<T>`支持非Copy AD；
  CAD删除私有十族求值、差分Jet和Simpson正文，按批投影变量，冻结NURBS只读活动p+1控制点。
  修复1m长度约束的端点差分偏差；`ParametricCurve::length()`改Result，失败须处理。
  f32有理求值/导数修正旧阈值与差分，不承诺旧错误/舍入逐位相同。固定求积保活动边界微分，
  Dual商法则先抵消后除，避免可表示的`x/x`微分被分母平方/倒数高次幂破坏。
  Shared scalar ownership is Traits; Curve evaluation, analytic jets and fixed length accept forward AD.
  CAD now projects variables into those owners rather than duplicating the mathematics.
  Fixed length returns a Result. Native f64 evaluation does not certify all f64 editing, AD branches,
  arbitrary numerical scales or f64 CAD author storage. See the [current contract](../crates/rcmg-curve/PARAMETRIC_CONTRACT.md).

- 派生BRep验证器纠正原缺失索引、夹点及同向共享边的假成功，Shell/测度复用同一原关联快照，
  全部孔环参与。新增`BRepOperationError::{NonManifoldVertex,InconsistentOrientation}`；
  匹配此错误的消费者须覆盖新变体。`Solid::validate`拒绝重复壳身份。
  `is_manifold`和`check_orientation`的空集合谓词通过，不等同非空Shell/质量认证；
  不证明自交、外向或空腔包含。两独立示例提供原索引JSON、尺寸、翻面和身份拆分。
  Derived validation rejects missing references, pinched vertex links and inconsistent shared-edge uses.
  All hole loops participate in one bounded incidence owner. New error variants require exhaustive
  consumers to adapt; local winding/manifold predicates do not certify embedding or physical solids.

- 通用三角网格测度从CAD归集到Mesh；删除旧`rcmg_cad::measurement`重复正文和
  `MeasurementResult`/`ExactMassProperties`重复数据模型。旧raw调用迁移至
  `rcmg_mesh::measurement::{measure_triangle_surface,integrate_triangle_boundary}`及`*_with_work`，
  原作者`compute_exact_mass_properties`保留认证/离散，返回Mesh规范`BoundaryMassProperties`。
  质心用原`XYZ<f64>`，惯性用列主序`Mat3<f64>`；宿主数组DTO在自身边界显式转换。
  Surface and solid properties now share one Mesh owner. Migrate centroid arrays to XYZ and
  row-major inertia DTOs explicitly to/from Core Mat3; no second compatibility model is retained.
  派生Shell面积包含孔/凹域，质心按面积加权；Solid使用完整有符号矩，闭合声明不冒充证书。
  `Shell::boundary_edges`和质心查询改Result，空/坏输入不静默跳过或返回原点。
  Derived surface/solid queries return explicit errors; empty inputs no longer fabricate zero/origin properties.
  Core补偿求和抽出流式`CompensatedSum`，原sum复用同一舍入正文；根门面公开原`core::reduction`模块。

- Core修复关闭std时未声明libm的问题：该既有no_std数学依赖现明确必需，移除多余`libm`开关；
  使用`default-features = false`即可，不再填写`features = ["libm"]`。依赖图已含同一libm，不新增第二后端。
  Core Rustdoc同步纠正零依赖、泛型大小和repr跨版本ABI的旧声明。


- 既有Monte Carlo积分归集至Calculus：`monte_carlo(f,a,b,&samples)?`取代隐式固定LCG/数量，
  `monte_carlo_with`支持原生f32/f64、借用样本、预算及原回调错误/取消；Stats重复积分删除，原回归迁移。
  Core统一在线均值处理极大常量与异号大数，O(n)/O(1)，不重放回调；浮点舍入/抵消仍不是精度证书。
  Stats圆比例入口改为原XY<T>与预算，Result区分空集、非法点、容量、计数范围与取消；
  积分和圆比例分成两页可调示例，不把低差异数字移位称为独立随机源或提供虚假置信区间。
  Supplied-sample integration now has one Calculus owner. Migrate duplicate Stats calls;
  unit-disk estimation accepts canonical XY points and an explicit budget. No hidden RNG is retained.


- 原三种固定积分规则现返回Result，共用 `integrate_fixed_with`、`FixedRule`及原IntegrationError；
  零/奇分区、非有限边界/函数、累计预算、回调失败与数值域不返回Inf/NaN或panic。
  旧调用 `value = simpson(...)` 改为 `value = simpson(...)?`；原Gauss大域/subnormal回归保留。
  新高级入口为原生f32/f64、借用可失败回调、O(1)工作区；不提供固定规则误差估计。
  CAD面积调用去掉NaN哨兵，仍按原FaceAreaError边界映射，不声称保留全部内部子错误码。
  原数值比较示例保留旧路径/原两个情形ID，增加x⁸/sin、逆向、零域/非法分区/预算情形；
  JSON新增 `function` 和 `max_evaluations` 控件；原裸输入缺省为x²/8192次预算，显式非法值拒绝。
  各规则分别计预算并显示回执；任一拒绝时总体为contains_rejections，对应value为null/求值数明确。
  诊断响应不等于算法成功；既有示例消费者合同与目录预设/WASM分别验收。
  Fixed quadrature rules now return errors and share the existing owner and scalar types.
  Migrate scalar-return calls with `?`; fixed rules provide no error estimate. Legacy Monte Carlo
  ownership and RNG cleanup remain open, so this node does not certify all integration APIs.


- 修复三维checked归一化：有限非零小向量不再被固定阈值误拒绝，Inf/NaN不再返回无效Some。
  原Quat缩放正文归集到Core私有固定维栈内核；XYZ/Vec3/Quat、Geometry checked方向和Curve偏移复用。
  Xor装配删除同义归一化正文，只保原数组协议映射；数据布局与原unchecked算序不变。
  Checked 3D directions now share the existing scaled Core kernel; invalid directions return None.
  二维XY/Vec2现沿同一缩放核；Direction2/3构造拒绝零/非有限，Direction3::cross返回Option，
  平行None；serde保原inner结构，拒绝非单位数据，合法值保位模式。unchecked坐标normalize算序未改。
  Checked 2D normalization and direction construction/cross/serde invariants now have explicit contracts.

- 旧Algo offset模块退役，保留原用途而不保留错误壳名称：常量平移直接Core代数；
  Curve::displace_polyline_turns保显式开闭/原序号，转角权重不是曲率；
  Mesh::displace_vertices_by_face_normals使用原IndexedPolygonMesh<T=f32>，原生f32/f64，
  完整Newell面绕序、索引/预算/取消/数值失败明确，O(V+F+C)，不冒充等距实体壳。
  原十测试用途分别迁移加强；修复凹面前三点法向反向与小三角面积/距离量纲误判。
  Retire misleading Algo offset APIs without dropping their original uses or regression intents.
  Vertex deformation remains distinct from equidistant solid-shell construction (B05 stays partial).

- 采样点行位移归Surface的 `displace_sample_rows`，直接借用原 `XYZ<f32/f64>` 与位移场，
  校验全部行形状、累计行/点预算、有限值、范围、分辨率及取消；错误不返回截断成功。
  删除旧 `rcmg_algo::OffsetSurface/offset_surface`；法向位移调用方显式准备 `normal * distance`。
  这不是连续等距曲面或实体壳偏移；原三测试意图加强为八项合同，独立六情形可编辑示例同步。
  Sample-row displacement moved to its Surface owner without a compatibility facade.
  Shape mismatches no longer silently truncate; this does not certify an equidistant surface or solid.

- 删除 Algo 错误的 `offset_planar_curve`：相邻切线平均不能给出请求的等距边界。
  闭合平面材料直接调用 `rcmg_topo::polygon::offset_polygons`，使用原 `Polygon2<f64>`、显式有符号米制距离与预算；正外扩、负内缩。
  三维共面环通过原 PlaneSurface 投影/恢复，不静默丢弃 Z。
  Replace the removed Algo planar-offset heuristic with the existing Topo material owner;
  return all regions/holes and provenance rather than one displaced point list.

- 曲线采样偏移归集到Curve的`sample_offset_curve`：原生f32/f64、方向/均匀与自适应策略、
  全局输出/求值预算及取消。旧四个采样入口删除；自交修复迁用Topo原材料域，不再跳顶点。
  返回原OffsetCurve的点/参数与实际求值/样点弦差，不保留未经认证的自交bool。
  Curve sampling offsets now use one checked owner API. Migrate old entry points and
  the invalid trim heuristic as described in the Curve README; no implicit material repair.


- 开放折线圆角归集到`rcmg-curve::fillet::fillet_polyline`。删除吞错空Vec的
  `fillet_offset`与重复checked路径；新入口直接借用XYZ点片、返回标准错误并限制总输出点数。
  迁移为`fillet_polyline(&curve.points, radius, chord_tolerance, total_limit)?`。
  Open-polyline fillets now have one checked owner API with a total point budget;
  valid empty paths and failures are distinct. Two old entry points were removed.

- 三维布尔：纯平移保留周期UV；薄面法向与平面三角方向复用Geometry原认证计算。
  两个独立可调演示展示逐孔复制、存储量化、薄交体与空结果。
  3D Boolean: preserve periodic UV under translation, correct thin-face normals and planar mesh winding;
  independent copy-array and precision demos expose real topology and f32 storage limits.
  浏览器停止实际终止计算线程；分类侧栏搜索固定可见。这些演示不证明所有三维布尔输入域已完成。

### 首个Release：有界正确性修订 / Bounded correctness

- B03有限节点：派生BRep六个Euler入口添加单快照记录预算并返回`Result<BRepEditReport,
  BRepOperationError>`。旧tuple/Option/bool调用须迁移到回执的created字段与map，
  外部Shell/Compound应用顶点/边/面映射；不保留假成功兼容层。原有测试逐项迁移。
  `Vertex.edges`改为无向邻接；`euler_characteristic`返回i128并计入孔；拆边同步所有环。
  `Shell::area`、`Solid::volume/surface_area`返回Result，非法引用/边界不再吞成0；
  其一般几何精度仍未因本项完成。原生/WASM/真实交互及固定公开提交CI/Pages有限签收。

- N11有限节点：`adaptive_simpson`、`curve_length`改为Result，调用方必须处理积分终止；
  共同复用Calculus `adaptive_simpson_with`。Curve不再保留忽略容差的递归副本。
  函数求值/深度/舍入/回调错误分别报告。Rust/WASM、真实网页及固定公开提交CI/Pages有限签收。
  原返回值调用迁移为`adaptive_simpson(f,a,b,eps)?`或显式匹配错误，弧长同理；
  新`integrate::adaptive_simpson_with`允许控制预算及保留回调错误。误差是估计，非严格证书。

- 二维Sobol唯一正文归`rcmg-stats::Sobol2`，以Gray码方向数取代冒名Halton。
  删除Game旧`low_discrepancy::SobolSequence`；调用改用Stats原`XY<f64>`点迭代，
  含第0点、最多2^32点，固定数字移位不是Owen scrambling。
- Halton2/3、Hammersley2/单位半球和数字反转唯一正文归Stats `low_discrepancy`；
  Game旧Halton/Hammersley路径移除，直接使用Stats原类型/API。0/1基数、序号超域、
  零总数与有限点集越界明确拒绝，不再非终止、回绕或默认成功；五能力各有独立参数页面。
- GJK查询区分分离、容差内与未决，预算耗尽不再伪装分离；ICP/NDT改为真实刚体/分布配准，
  点云通用Owner归Algo，Autonomous仅适配Pose/里程计。五类初始P0均有有限公开回执；
  版本发行不使其它算法族缺口自动成熟；原生f64/AD/Curve、性能和平台均按各自限定合同使用。
- 文档首页及案例页面共用按唯一catalog分类的侧栏，支持搜索、情形直达和当前项定位，
  手机端复用文档菜单抽屉；新案例登记后自动归入原分类，不维护第二份目录。

### 规范数值合同与解析几何修订

- 原Scalar的π/τ/e归集至`rcmg_traits::FloatConstants`，Core FloatScalar与Scalar共同继承；自定义浮点类型与旧全限定常量路径需按[原Owner合同](../crates/rcmg-traits/README.md)迁移。
- 修正圆/椭圆完整周期、轴/方向角关系和球/圆柱几何量中提前经f32舍入的常量，球的4/3系数在目标精度计算；默认f32数值路径保留。
- 增加原生/WASM共用多尺度解析几何案例及独立相对误差检查。各平台实际资格仍以示例目录分项记录，未据此宣称一般曲线偏移或全部f64数值域完成。

### 新增
- P5 阶段文档：用户指南、API 参考、贡献指南
- 示例代码：robot_ik、physics_simple、cad_features

### 变更
- 更新 README 以反映 P3-P5 阶段进度

---

## 历史开发记录：0.1.0-alpha 草案 — 2026-04-24

以下保留当时的开发说明，未经当前发行流程逐项签收，不能用作注册版本或现有完整能力的证明。

### 新增

#### P0: 架构级缺陷修复
- 修复 Jacobian 矩阵计算错误
- 修复接触流形生成问题
- 完善约束系统基础架构

#### P1: 核心功能实现（24 个 crate）

**L0-L1 核心层**：
- `rcmg-core`: 向量（XY/XYZ/XYZW）、矩阵（Mat2/Mat3/Mat4）、四元数（Quat）
- `rcmg-simd`: SIMD 抽象层（SSE4.1）
- `rcmg-traits`: 通用 trait 定义

**L2 数学基础层**：
- `rcmg-linalg`: 线性代数（LU/QR/SVD 分解、特征值求解）
- `rcmg-calculus`: 微积分（数值微分/积分）
- `rcmg-stats`: 统计学（均值、方差、分布）

**L3 几何描述层**：
- `rcmg-geometry`: 基础几何图元（AABB、Plane、Ray、Axis、CoordinateSystem）
- `rcmg-curve`: 曲线（Bezier、B-Spline、NURBS）
- `rcmg-surface`: NURBS 曲面
- `rcmg-mesh`: 网格处理
- `rcmg-topo`: B-Rep 拓扑结构

**L4 高级算法层**：
- `rcmg-collision`: 碰撞检测（GJK、EPA、SAT）
- `rcmg-constraints`: 约束求解（PGS、Jacobian）
- `rcmg-spatial`: 空间索引（BVH、Octree、KD-Tree）
- `rcmg-optim`: 优化算法（梯度下降、牛顿法）

**L5-L6 领域适配层**：
- `rcmg-physics`: 物理仿真（刚体动力学、摩擦、休眠、岛屿分组）
- `rcmg-robot`: 机器人学（FK/IK、动力学、RRT/RRT* 路径规划）
- `rcmg-cad`: CAD 建模（拉伸、旋转、布尔运算、STEP/IGES/OBJ）
- `rcmg-bim`: 建筑信息模型（IFC STEP 文件 I/O）
- `rcmg-autonomous`: 自动驾驶（Hybrid A* 路径规划）
- `rcmg-game`: 游戏引擎适配层（Transform、Camera）

#### P2: 基础测试覆盖
- 370+ 单元测试（全部通过）
- 文档测试覆盖核心 API
- 集成测试验证跨模块功能

#### P3: 性能优化与扩展

**SIMD 优化**：
- Mat4::mul_simd: 23.69ns → 16.47ns（-30.5%）
- Mat4::mul: 17.76ns → 7.93ns（-55.3%）
- Quat::mul: 12.34ns → 8.15ns（-33.9%）

**数学库扩展**：
- SVD 分解（Jacobi 算法）
- 特征值求解（QR 迭代）
- EPA 算法（穿透深度计算）
- SAT 算法（2D 凸多边形碰撞）

**系统完善**：
- 约束系统：多体支持、优先级系统、过约束检测（68 测试）
- 物理系统：摩擦模型、休眠机制、岛屿分组（52 测试）

#### P4: 领域扩展

**机器人学**：
- 数值 IK 求解器（阻尼最小二乘法）
- 雅可比矩阵计算（数值微分）
- RRT/RRT* 路径规划算法

**自动驾驶**：
- Hybrid A* 路径规划器
- 车辆运动学模型
- 碰撞检测集成

**BIM**：
- IFC STEP 文件解析器
- IFC STEP 文件导出器
- 基础 IFC 实体支持

**CAD**：
- 草图绘制（Profile）
- 拉伸操作（extrude）
- 旋转操作（revolve）
- STEP/IGES/OBJ 文件 I/O

### 性能

| 操作 | 时间 (ns) | 对比 glam |
|------|-----------|-----------|
| Mat4 mul (SIMD) | 16.47 | 7.07 (43%) |
| Mat4 mul (标量) | 7.93 | 7.07 (89%) |
| Quat mul | 8.15 | 4.69 (58%) |

### 文档
- 架构设计文档（CAD-ARCHITECTURE.md）
- 项目状态报告（PROJECT-STATUS-REPORT.md）
- P3 完成报告（P3-COMPLETION-REPORT.md）
- 开发进度报告（DEVELOPMENT-PROGRESS.md）

### 测试统计
- 总测试数：440+
- 代码量：36,655 行
- 模块数：24 个 crate

---

## 历史开发记录：0.0.1 草案 — 2026-04-21

以下是初始开发记录，行数与测试数量仅对应当时快照，不代表现有发行状态。

### 新增
- 初始项目结构
- `rcmg-core` 基础实现（3967 行，65 测试）
- `rcmg-game` 游戏引擎适配层（786 行）
- Xor Engine 集成（完全替换 glam）

### 变更
- 确定分层架构（L0-L6）
- 泛型类型系统（支持 f32/f64/i32/u32）

---

## 版本说明

### 版本号规则

- **主版本号（Major）**：不兼容的 API 变更
- **次版本号（Minor）**：向后兼容的功能新增
- **修订号（Patch）**：向后兼容的问题修复

在1.0之前，不兼容变更通过次版本区分；调用方应固定版本并阅读迁移记录。
当前0.1.0不是全算法族、全部精度域或全部设备后端的生产认证。

### 开发阶段

- **alpha**：早期开发阶段，API 可能频繁变动
- **beta**：功能基本完成，进行稳定性测试
- **rc**：候选发布版本，准备正式发布
- **无预发行后缀**：正式注册版本；具体可用输入域、性能与平台仍以各Owner验收为准

---

## 路线图

后续优先级与实现状态统一维护在[架构规范](../ARCHITECTURE.md)及
[主流能力审计](architecture/mainstream-audit.md)，本页不另立按版本猜测的路线表。

---

## 贡献者

感谢所有为 RCMG 做出贡献的开发者！

- [yszhao91](https://github.com/yszhao91)；具体变更作者与来源见Git历史及各Owner许可记录。
- 贡献方式见[贡献指南](CONTRIBUTING.md)。

---

## 许可证

MIT + Apache 2.0 双许可

---

[Unreleased]: https://github.com/yszhao91/rcmg/commits/main/
