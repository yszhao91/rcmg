# 主流能力、缺口与接口设计 / Mainstream capability audit

核对日期：2026-12-07。本轮 109 个检查项，覆盖27个Owner、10类问题。

**本页是审计与设计快照，不是新算法交付。** 实现、测试、性能、绑定、演示和产品集成分开认定。
RCMG0.2.0已正式有限交付：六项固定工作包关闭，GitHub标签/正式Release/latest/四附件核验，Cargo28新包+DXF0.1与npm0.2latest实际注册安装/JS/TS/Vite/Worker通过，最终三CI与线上页面验收。全库及性能未达项不随版本关闭。
本清单不是全行业所有算法的穷尽证明，也不是函数数、强制新增算法数或完成率。原31项及cga.js逐方法对照与此交叠，不能相加。

| 源码状态 | 检查项 | 含义 |
| --- | ---: | --- |
| 实现存在 / implemented | 39 | 实现正文及入口存在，仅限本行合同，不等于生产/性能已达标 |
| 部分/有缺口 / partial | 40 | 有实现，但合同/完整度/效率/唯一Owner或验证有明确缺口 |
| 未定位公共实现 / not_located | 30 | 在所审Owner导出/源码及多名称检索中未定位公共实现；不把依赖能力/注释当实现 |

审计基线不重跑全库。后续实现仅按各条目的实际证据更新，相关示例关系不是逐算法覆盖。

## 先看这些结论

- 经典MC、二维CDT、BVH/KD、QEM、线段距离、稀疏线代和前向一/二阶AD已有，不能重复列为全部缺失。
- 体积密度ray march已有；通用SDF构建/安全步长命中、MC歧义处理、DC/DMC/Surface Nets及LOD缝合未交付。
- 普通点集DT（T02）：实现存在；同源Voronoi（T03）：实现存在。具体合同/验收见原条目，不能从CDT或宿主算法推断。
- 平面材料布尔（G09）：实现存在；偏移/笔划（G10）：实现存在。原边/孔/来源、数值域和性能限制分别见条目；Curve AD按独立条目核对。
- 首批P0的修复与残留分别按B03/S01/P04/N11/S08记录；局部修复不关闭整族性能、平台、绑定或产品验收。

## 目录与使用

下面按问题展开；每项只指定一个主Owner。完整输入/结果/错误/预算/单位/寿命与宿主关系见
[原权威架构的接口设计](../../RCMG_PROFESSIONAL_MATH_ARCHITECTURE.md#mainstream-contract-design)。
[机器清单](mainstream-audit.json)是本页唯一事实源；可在本仓运行：

```text
python tools/mainstream_audit.py Voronoi
python tools/mainstream_audit.py --status not_located --priority P1
python tools/mainstream_audit.py --check
```

## P0：先纠正已知错误与误导接口

- **N11 数值积分与误差/预算终止**：原自适应/固定规则已有限公开验收，固定成功不提供误差证书；既有采样积分现按Calculus唯一Owner收口，删除隐式LCG和Stats重复正文，原生合同/严格检查通过，MC本节点同源WASM/两独立演示本地通过，公开固定6f5fe3e4三CI/Pages有限通过；生产性能/完整积分框架仍开放。
- **B03 旧Euler删除/合并真实修改**：派生BRep的三处假成功已替换为真实有界原子删除/合并，构造和拆边同步关联、外环/孔环；显式错误、完整稠密映射和孔Euler特征。精确作者BRepTopology仍独立，Euler节点未签收测度；测度由本次独立节点验证。 派生Shell/Solid测度现直接使用Mesh唯一面积/完整体积矩：凹形、孔、空腔、非对角惯性、非法输入与预算已本地回归；无自交及合法壳嵌套仍为调用方前置条件，不是空间认证。 原派生验证器的坏引用/夹点/同向共边假成功已由同一原关联实现纠正并本地有限验收；不增加整实体几何合法性认证。
- **P04 真实Sobol低差异序列**：真实二维32位Sobol与数字XOR移位、f64输出和明确耗尽已公开有限签收；同目录新增Halton/Hammersley与数字反转，Game旧正文移除，新采样候选仍待公开验收。非Owen扰乱，非任意维质量承诺。
- **S01 GJK/EPA/SAT与支撑映射**：GJK固定32轮假无交已替换为米制容差/显式预算三态；静态四点工作集复用Core范数、Geometry最近点及认证符号。内置f32作者/f64相对工作，EPA种子/终止、原生f64形状/严格距离证书及性能仍另验；整族保持partial。
- **S08 局部NDT/ICP与定位姿态应用**：旧返回初值占位已删除；Algo唯一ICP和真实高斯NDT复用Spatial/SVD/Optim，Autonomous只保最小配置适配及完整刚体Pose/里程计。局部解、27邻格分段目标、有限输入；全局SLAM/生产性能/正式绑定未完成。

P0是下阶段算法修复顺序，本轮不靠修掉少量错误冒充全面补齐。

## 按问题查看全部检查项

<details><summary>数值与求解 · 19项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| N01 · `rcmg-core` | [原生标量、向量、矩阵与四元数](../../crates/rcmg-core/src/scalar.rs) | 实现存在 | P1 · f32/f64原生基础存在，不能推断全CAD数据域已f64化。Core固定维缩放核归集XYZ/Vec3/Quat和XY/Vec2的checked归一化，Geometry Direction2/3构造/cross/原inner serde单位不变量本地有限验收；实际Curve与Xor装配/工具消费分别验收。完整AD和其它数值API仍未全部收口。 |
| N02 · `rcmg-scalar` | [向外区间与浮点展开数值核](../../crates/rcmg-scalar/src/interval) | 实现存在 | P1 · 提供明确机器指数域的符号/向外界；不是任意精确几何构造 |
| N03 · `rcmg-linalg` | [稠密LU、QR、SVD、Eigen](../../crates/rcmg-linalg/src/dynamic) | 实现存在 | P1 · 固定/动态入口已有；精度、秩与失败合同逐接口；不表示任意规模高效 |
| N04 · `rcmg-linalg` | [COO/CSR/CSC、稀疏迭代与预条件](../../crates/rcmg-linalg/src/sparse/mod.rs) | 实现存在 | P1 · CG/BiCGSTAB/GMRES/LSQR、ILU0/IC0与LDLT已有；不可再列为全部缺失 |
| N05 · `rcmg-linalg` | [稀疏块、Schur与符号分解复用](../../crates/rcmg-linalg/src/sparse/variable_block_schur.rs) | 实现存在 | P1 · 结构已有；真实求解负载峰值与尾部另验 |
| N06 · `rcmg-scalar` | [多项式求根与根隔离](../../crates/rcmg-scalar/src/polynomial) | 部分/有缺口 | P2 · 已有多项式/认证入口；任意代数曲面系统和精确构造未形成同一完备内核 |
| N07 · `rcmg-calculus` | [可失败有限差分与方向导数](../../crates/rcmg-calculus/src/finite_difference.rs) | 实现存在 | P1 · 可表示步长、错误和报告已有；不能当解析AD |
| N08 · `rcmg-calculus` | [稀疏前向一/二阶自动微分](../../crates/rcmg-calculus/src/autodiff) | 实现存在 | P1 · 原Dual/Jacobian/Hessian真实存在；本片修atan2原平方和导致的非零导数假零及组合Hessian范围失败，完整微分先归一化、复用稀疏Vec。五解析合同及505 scoped原生、158例434预设2131种子与四浏览器JS/TS通过；公开ed0da9b5三CI及2010同CI在线文件签收。并非所有表达式/分支/全f64范围认证。 |
| N09 · `rcmg-traits` | [共用普通浮点/AD接口](../../crates/rcmg-traits/src/num/differentiable.rs) | 部分/有缺口 | P1 · 共同实数合同归Traits，Core/Curve/Calculus直接共用；十族Curve实际AD、解析Jet与CAD批量变量投影已在公开05affb58三CI及真实Pages有限签收，修正1m长度约束和商法则范围反例。不等于完整f64 CAD作者/精确编辑、反向AD或全尺度精度完成。 |
| N10 · `rcmg-calculus` | [反向AD、tape与着色压缩](../../crates/rcmg-calculus/src/lib.rs) | 未定位公共实现 | P3 · 公开文档明确无反向tape；不是已有前向AD的同义词 |
| N11 · `rcmg-calculus` | [数值积分与误差/预算终止](../../crates/rcmg-calculus/src/integrate/adaptive.rs) | 部分/有缺口 | P0 · 原自适应/固定规则已有限公开验收，固定成功不提供误差证书；既有采样积分现按Calculus唯一Owner收口，删除隐式LCG和Stats重复正文，原生合同/严格检查通过，MC本节点同源WASM/两独立演示本地通过，公开固定6f5fe3e4三CI/Pages有限通过；生产性能/完整积分框架仍开放。 |
| N12 · `rcmg-calculus` | [ODE事件与BDF DAE](../../crates/rcmg-calculus/src/ode) | 实现存在 | P2 · 自适应RK45/事件及BDF有状态报告；不等于通用FEM/PDE场求解器 |
| N13 · `rcmg-calculus` | [频域FFT与复数规范数据](../../crates/rcmg-calculus/src/fourier.rs) | 实现存在 | P2 · FFT可选后端RustFFT与原Complex已归集；专用Web绑定/演示待补 |
| N14 · `rcmg-stats` | [概率分布、统计与采样](../../crates/rcmg-stats/src/lib.rs) | 部分/有缺口 | P2 · Normal/Uniform/Poisson与重要性估计仍有独立输入/数值缺口；Sobol/Halton/Hammersley已归集。原圆比例估计现原生f32/f64、XY/预算/取消/Result，积分移至Calculus，原生合同通过但本MC同源WASM/两独立演示本地通过，公开6f5fe3e4三CI/Pages有限通过；不宣称多元统计/估计框架完整。 |
| N15 · `rcmg-optim` | [局部非线性优化与约束最小二乘](../../crates/rcmg-optim/src/least_squares) | 实现存在 | P1 · LM/Newton/信赖域等原核已有；全局最优不属于其保证 |
| N16 · `rcmg-optim` | [通用LP/MILP与全局优化](../../crates/rcmg-optim/src/lib.rs) | 未定位公共实现 | P3 · 未定位独立通用LP/MILP求解器；点在面内部interior_point不能算内点优化法 |
| N17 · `rcmg-traits` | [标量接口和数学原语的残留重叠](../../crates/rcmg-core/src/scalar.rs) | 部分/有缺口 | P1 · Core与Scalar尚有不同数学trait；共用AD接口归集不能掩盖剩余std/libm与适用域差异，先设计归属再删除 |
| N18 · `rcmg-simd` | [CPU SIMD与标量一致入口](../../crates/rcmg-simd/src/lib.rs) | 实现存在 | P2 · 现有F32x4/F64x2等向量与回退；不等于全算法SIMD优化或所有CPU后端实测 |
| N19 · `rcmg-tensor` | [张量索引、广播和矩阵批算](../../crates/rcmg-tensor/src/types.rs) | 实现存在 | P2 · 原CPU f32 Tensor按数据/存储/算术/归约/矩阵分责，新增同形减法供Python原适配；原字段、非法轴/分配合同限制仍保留，不签通用AD/PDE或设备后端。 |

</div>

</details>

<details><summary>数据与空间结构 · 9项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| D01 · `rcmg-core` | [稳定身份、持久版本和依赖缓存](../../crates/rcmg-core/src/generational_arena) | 实现存在 | P1 · 代际ID/结构共享/DAG和依赖缓存存在；业务历史仍归宿主 |
| D02 · `rcmg-core` | [图搜索、拓扑、连通与网络流](../../crates/rcmg-core/src/graph.rs) | 实现存在 | P1 · 已有最短路/MST/拓扑等；图路径不是连续曲面测地线 |
| D03 · `rcmg-spatial` | [BVH、KD、四八叉树、R树等](../../crates/rcmg-spatial/src/lib.rs) | 实现存在 | P1 · 实际后端存在；机器目录的Planned后端不得算实现 |
| D04 · `rcmg-spatial` | [动态范围、扫掠与时空索引](../../crates/rcmg-spatial/src/dynamic_aabb_tree) | 实现存在 | P2 · 构建/更新/查询合同不同，不能仅按结构名称选型 |
| D05 · `rcmg-topo` | [DCEL、半边、B-Rep与radial-edge](../../crates/rcmg-topo/src/planar_arrangement) | 实现存在 | P1 · 数据存在；旧BRep与新Exact事务成熟度不同 |
| D06 · `rcmg-topo` | [广义胞腔/体单元及规范化索引](../../crates/rcmg-topo/src/structure.rs) | 部分/有缺口 | P2 · 结构登记含规划；任意体单元邻接/容差规范化未因有BRep而完成 |
| D07 · `rcmg-spatial` | [稀疏brick、窄带与固定叶SVO](../../crates/rcmg-spatial/src/sparse_voxel) | 实现存在 | P2 · 存储/采样存在；不等于模型到SDF或自适应平衡网格 |
| D08 · `rcmg-mesh` | [渐进/可编辑多分辨率网格](../../crates/rcmg-mesh/src/structure.rs) | 部分/有缺口 | P2 · QEM和渲染LOD已有，但渐进编辑及细分patch/crease结构未齐 |
| D09 · `rcmg-spatial` | [PCA/ICP等真实消费者使用索引](../../crates/rcmg-algo/src/pointcloud/normal/neighborhood.rs) | 部分/有缺口 | P1 · KD/BVH已有，消费者仍见全扫/排序；不能重写索引代替接入 |

</div>

</details>

<details><summary>基础与参数几何 · 13项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| G01 · `rcmg-geometry` | [基本图元距离、投影和线段对](../../crates/rcmg-geometry/src/segment_pair.rs) | 实现存在 | P1 · 线段-线段及有限图元有实际公共核；cga.js全查询组合仍未逐项等价 |
| G02 · `rcmg-geometry` | [射线、解析曲线和曲面求交](../../crates/rcmg-geometry/src/intersection) | 部分/有缺口 | P1 · 分支/重合/切触、环面与尺度边界仍需专项；非空接口不证明全覆盖 原两点定义的线段/射线/整线关系已进入原Release候选：复用同次精确参数和存储投影，连续重合/无界边界不当空集；本片验收与公开发行尚未完成，不改原状态分类。 |
| G03 · `rcmg-geometry` | [2D/3D凸包构造](../../crates/rcmg-geometry/src/lib.rs) | 未定位公共实现 | P1 · 未定位RCMG通用构造API；控制凸包界及宿主ConvexHull形状不能算构造器 |
| G04 · `rcmg-curve` | [原十族参数曲线原生f32/f64](../../crates/rcmg-curve/src/parametric/definition.rs) | 实现存在 | P1 · 同一ParametricCurve十族原生f32/f64求值/Jet、切分/截取、采样及可编辑Bezier偏移已有有限合同；支持原生域、完整区间同一性/XY退化、NURBS向外界和有界平面搜索。解析XY保型偏移公开4a9e434，原二维pair检查报告公开98684aa已有限签收。原XY self改共同Result/Report，复用同一精化，保原生双参数和SelfIntersectionCoverage；只在原XY单射证书成立时完整空结果，本片本地2802项不重复通过、64项原有未执行，公开另验。隐式线/宿主无界代数正在原Release节点迁移：Geometry域证据、N=1Curve报告与两独立演示已为候选，固定源完整验证尚未签收；完整自交/全域根数或材料证书、完整f64 CAD作者、全族精度和生产峰值/长尾仍开放。源码存在或这些演示不等于整族成熟。 |
| G05 · `rcmg-curve` | [十族公共Curve AD与借用状态投影](../../crates/rcmg-curve/src/operations/curve.rs) | 部分/有缺口 | P1 · 公共 Curve 已使用 DifferentiableScalar，有限圆弧有 f32/f64 有界投影。投影的分支选择仍限 FloatScalar，十族借用状态及导数覆盖需分别验证 |
| G06 · `rcmg-surface` | [NURBS/解析曲面与微分](../../crates/rcmg-surface/src/nurbs_differential) | 实现存在 | P1 · 已有原生域/Jet/曲率；参数曲面曲率不等于离散网格曲率场 |
| G07 · `rcmg-surface` | [全局曲线/曲面求交与逆投影](../../crates/rcmg-surface/src/intersection) | 部分/有缺口 | P1 · 局部追踪及有限搜索存在；全分支发现/周期接缝/重合域未整体认证 曲线平面旧同侧漏根和预算静默丢失已在原Curve Owner修正，按一/二原生域复用同一报告，法向尺度不改距离。新搜索/五情形demo公开68b3355f三CI及2060在线文件验收通过；不是根数/重根/重合拓扑认证，曲面全分支和旧二维候选仍开放。 |
| G08 · `rcmg-curve` | [拟合、插值、节点和次数编辑](../../crates/rcmg-curve/src/fitting.rs) | 部分/有缺口 | P2 · 有若干入口；拟合误差/权重/节点升降阶不能从求值接口推断齐全 |
| G09 · `rcmg-topo` | [一般二维多多边形布尔](../../crates/rcmg-topo/src/polygon) | 实现存在 | P1 · 直边f64多轮廓并/交/差/XOR与正规化已实现，含孔/自交/共边/点接触及原边参数；数值未决显式失败，不等于连续曲线BRep或性能达标；后续连续链/共享索引切片在限定两圆4096点负载中配对中位约25ms，整体性能仍开放，见polygon-arc-20261207示例原件 |
| G10 · `rcmg-topo` | [闭轮廓内外偏移与开放stroke](../../crates/rcmg-topo/src/polygon/offset.rs) | 实现存在 | P1 · 常距直边材料外扩/内缩、开放/闭线笔划、四连接/三端帽及来源链已有限验收；孔消失/分裂/合并、自交、默认容量4096点正负偏移通过。不是一般曲线/变宽或3D实体偏移。；2026-12-11移除Algo非等距平面启发式，原两测试沿Topo材料合同迁移并加强支撑线/面积、零维与三维投影检查 |
| G11 · `rcmg-topo` | [轮廓清理与简化/材料保持](../../crates/rcmg-topo/src/planar_arrangement) | 未定位公共实现 | P1 · 未定位独立满足上述合同的公共清理/简化；已有局部去退化不能自动充当完整能力 |
| G12 · `rcmg-algo` | [直骨架、加权骨架和中轴](../../crates/rcmg-algo/src/structure_catalog.rs) | 未定位公共实现 | P2 · 只有邻近剖分规划；骨架是单独查询能力，轮廓偏移可选择其它合法后端 |
| G13 · `rcmg-geometry` | [认证几何谓词与数值域](../../crates/rcmg-geometry/src/certified_predicates.rs) | 实现存在 | P1 · 认证方向/共线等复用Scalar展开；受支持指数域明确，可靠判号不等于精确交点构造 |

</div>

</details>

<details><summary>剖分与对偶 · 8项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| T01 · `rcmg-mesh` | [带孔平面三角化和PSLG CDT](../../crates/rcmg-mesh/src/triangulation) | 实现存在 | P1 · 已有唯一Spade CDT及原子PSLG/来源/预算合同，不重写 |
| T02 · `rcmg-algo` | [普通点集二维Delaunay](../../crates/rcmg-algo/src/delaunay2/mod.rs) | 实现存在 | P1 · 普通f64二维点集DT及原身份/重复cohort、维数、邻接、定位/最近点和原子编辑已有限验收；同源Voronoi按T03独立核验，不以旧复合Planned条目否定新公共实现。不是CDT、三维四面体化或全输入性能保证。 |
| T03 · `rcmg-algo` | [二维Voronoi/无界单元与裁剪](../../crates/rcmg-algo/src/delaunay2/voronoi/mod.rs) | 实现存在 | P1 · 同一DT只读对偶，保原来源/修订、有限段/无界射线/整线及精确共圆零长边；有限凹/孔/多片裁剪唯一复用Topo。Geometry判号与带区间舍入构造分开，构造包围超出显式材料容差拒绝。实现存在和有限验证不等于工业CAD/全输入性能成熟。 |
| T04 · `rcmg-algo` | [加权/正则剖分与Power Diagram](../../crates/rcmg-algo/src/structure_catalog.rs) | 未定位公共实现 | P3 · 未定位；属具体消费者驱动的扩展，不与普通DT重复加为首批必做 |
| T05 · `rcmg-algo` | [三维Delaunay/Voronoi](../../crates/rcmg-algo/src/structure_catalog.rs) | 未定位公共实现 | P2 · 无公开体剖分；二维CDT和四面体谓词均不能代替 |
| T06 · `rcmg-mesh` | [四面体网格、尺寸场与质量细化](../../crates/rcmg-mesh/src/structure.rs) | 未定位公共实现 | P2 · 未定位体网格生成/材料分区/质量细化；需共享体单元及面邻接 |
| T07 · `rcmg-algo` | [Alpha shapes/alpha wrapping与高维剖分](../../crates/rcmg-algo/src/structure_catalog.rs) | 未定位公共实现 | P3 · 未定位；主流扩展列明但不是所有替代后端均须立即实现 |
| T08 · `rcmg-mesh` | [曲面内蕴Delaunay及连续度量](../../crates/rcmg-mesh/src/lib.rs) | 未定位公共实现 | P3 · 未定位；平面点集DT/CDT不等于曲面内蕴剖分，作为后继选项单列 |

</div>

</details>

<details><summary>网格处理与重建 · 12项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| M01 · `rcmg-mesh` | [QEM简化与边界/特征保护](../../crates/rcmg-mesh/src/simplification/qem.rs) | 实现存在 | P1 · 真实QEM已实现；每轮重建候选/特征等成本与规模长尾另查 |
| M02 · `rcmg-mesh` | [Loop/Catmull-Clark及属性接缝](../../crates/rcmg-mesh/src/subdivision) | 实现存在 | P2 · 原细分与部分属性存在；Doo-Sabin/crease/极限曲面不由模块说明自动完成 |
| M03 · `rcmg-mesh` | [网格法向、邻域和平滑](../../crates/rcmg-mesh/src/neighborhood.rs) | 实现存在 | P2 · 有均值/法向/局部清理；不同核和参数的保特征保证逐项核验 |
| M04 · `rcmg-mesh` | [cotan Laplacian、质量矩阵与离散微分](../../crates/rcmg-mesh/src/lib.rs) | 未定位公共实现 | P2 · 未定位完整离散算子；解析曲面曲率及简单均值平滑不是此能力 |
| M05 · `rcmg-mesh` | [Heat/连续曲面测地距离](../../crates/rcmg-mesh/src/lib.rs) | 未定位公共实现 | P2 · 源码头部声称测地距离但未定位实现；图Dijkstra不能等同连续曲面距离 |
| M06 · `rcmg-mesh` | [网格UV、LSCM、切缝与Atlas](../../crates/rcmg-surface/src/analysis/parameterization.rs) | 未定位公共实现 | P2 · 已有点列u参数化和线性UV传递，不是任意网格展开/打包 |
| M07 · `rcmg-mesh` | [各向同性/各向异性重网格化](../../crates/rcmg-algo/src/lib.rs) | 未定位公共实现 | P2 · 重网格化目前见于说明或相近名字，未定位公共算法正文 |
| M08 · `rcmg-mesh` | [ARAP、双调和与约束形变](../../crates/rcmg-mesh/src/lib.rs) | 未定位公共实现 | P2 · 未定位；骨骼动画/双四元数和局部TRS不是几何形变求解器 |
| M09 · `rcmg-geometry` | [广义/快速绕数与三角汤内外](../../crates/rcmg-geometry/src/winding.rs) | 未定位公共实现 | P2 · 平面绕数/闭实体判定已有；未定位广义三角汤/点云快速绕数核 |
| M10 · `rcmg-mesh` | [Poisson/滚球与点云表面重建](../../crates/rcmg-algo/src/pointcloud/mod.rs) | 未定位公共实现 | P2 · PCA/ICP/神经占用MC存在，不等于Poisson或BPA重建 |
| M11 · `rcmg-topo` | [Mesh自交、缝合与流形修复](../../crates/rcmg-topo/src/exact_validation) | 部分/有缺口 | P1 · 有检查/局部清理，旧验证器与全修复不完备；不得把名称当可靠认证 |
| M12 · `rcmg-algo` | [网格布尔](../../crates/rcmg-algo/src/boolean) | 部分/有缺口 | P1 · 四运算存在，闭合/流形准入及另一旧BSP入口不齐；与CAD精确事务分开验 |

</div>

</details>

<details><summary>实体建模与约束 · 10项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| B01 · `rcmg-cad` | [精确B-Rep布尔](../../crates/rcmg-cad/src/exact_brep_boolean.rs) | 部分/有缺口 | P1 · 平面/受支持解析面及复合体有真实事务；一般NURBS及全退化域未齐 |
| B02 · `rcmg-cad` | [画线分区、删除与推拉](../../crates/rcmg-cad/src/direct_body_source) | 部分/有缺口 | P1 · 现代作者链有真实算法；跨曲面/复杂交互和产品验收不能从局部库测试外推 |
| B03 · `rcmg-topo` | [旧Euler删除/合并真实修改](../../crates/rcmg-topo/src/euler_ops.rs) | 实现存在 | P0 · 派生BRep的三处假成功已替换为真实有界原子删除/合并，构造和拆边同步关联、外环/孔环；显式错误、完整稠密映射和孔Euler特征。精确作者BRepTopology仍独立，Euler节点未签收测度；测度由本次独立节点验证。 派生Shell/Solid测度现直接使用Mesh唯一面积/完整体积矩：凹形、孔、空腔、非对角惯性、非法输入与预算已本地回归；无自交及合法壳嵌套仍为调用方前置条件，不是空间认证。 原派生验证器的坏引用/夹点/同向共边假成功已由同一原关联实现纠正并本地有限验收；不增加整实体几何合法性认证。 |
| B04 · `rcmg-cad` | [挤压、旋转、放样与扫掠](../../crates/rcmg-cad/src/lib.rs) | 部分/有缺口 | P1 · 多条能力已实现但输入域分开；一般截面/导引/复杂布尔耦合仍需核验 |
| B05 · `rcmg-surface` | [真正等距曲面/实体壳偏移](../../crates/rcmg-surface/src/operations/editing.rs) | 部分/有缺口 | P1 · 真正等距曲面/实体壳仍partial：凹部/相交/裁剪/拓扑重建未完整。旧Algo点列平移、转角加权与网格位移按Core/Curve/Mesh真实语义迁移，不将顶点变形冒充壳偏移；本轮候选待全验。Surface采样行位移也不是连续等距曲面。 |
| B06 · `rcmg-curve` | [恒半径圆角和倒角](../../crates/rcmg-curve/src/fillet) | 实现存在 | P1 · 恒半径两直边及有限实体特征保留；开放折线圆角归集fillet_polyline，f32/f64原点片、Result及全局点预算；不是一般实体滚边或闭合材料修复 |
| B07 · `rcmg-surface` | [变半径、滚动球与角部过渡](../../crates/rcmg-algo/src/fillet.rs) | 部分/有缺口 | P2 · 变半径旧入口只采若干半径族点；blend/交汇/裁剪不是完整实体过渡 |
| B08 · `rcmg-constraints` | [通用约束求解、秩与冲突诊断](../../crates/rcmg-constraints/src/region_solver.rs) | 部分/有缺口 | P1 · 52 种约束变体已有原生入口，包括有向弓高及两段距离比例与差值。长度事务支持区域求解与失败回滚，任意曲线配对、完整冲突定位与连续拖动性能仍待验收 |
| B09 · `rcmg-cad` | [装配实例、接头与运动学](../../crates/rcmg-cad/src/assembly) | 部分/有缺口 | P2 · 规范层次/机构入口存在；完整生产装配接触、求解效率与各交互需分项验收 |
| B10 · `rcmg-cad` | [CAD交换与作者几何转换框架](../../crates/rcmg-cad/src/lib.rs) | 部分/有缺口 | P2 · STEP/IGES等已有入口，完整模式、来源/精度及真实文件兼容需独立审核，不从导出名推断完备 |

</div>

</details>

<details><summary>SDF与体数据 · 19项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| V01 · `rcmg-geometry` | [原始SDF图元与CSG组合](../../crates/rcmg-game/src/volume/sdf.rs) | 实现存在 | P1 · 现实现位于Game，球/盒/柱/环及组合真实；需按通用距离Owner归集而非再复制 |
| V02 · `rcmg-spatial` | [稠密/稀疏场采样](../../crates/rcmg-game/src/volume.rs) | 实现存在 | P1 · 体素/brick与插值存在；局部索引和m尺寸边界须明确 |
| V03 · `rcmg-algo` | [Mesh/B-Rep到有符号距离场](../../crates/rcmg-spatial/src/sparse_voxel/sdf.rs) | 未定位公共实现 | P1 · 窄带只接收已有距离；缺统一构建、内外未知/开壳政策与动态更新链 |
| V04 · `rcmg-calculus` | [距离重初始化与Fast Marching/Sweeping](../../crates/rcmg-calculus/src/lib.rs) | 未定位公共实现 | P2 · 未定位；存有距离样本不意味着距离场已满足欧氏距离/Eikonal合同 |
| V05 · `rcmg-game` | [体积ray march积分](../../crates/rcmg-game/src/volume/volume_sampling/ray.rs) | 实现存在 | P1 · 已有有界左端密度积分并饱和到1；方向不归一化，t单位不自动为m |
| V06 · `rcmg-geometry` | [SDF sphere tracing与命中精化](../../crates/rcmg-game/src/volume/volume_sampling/ray.rs) | 未定位公共实现 | P1 · 未定位通用安全距离步进/命中/内起点/迭代耗尽报告；体积积分和SSR不能代替 |
| V07 · `rcmg-mesh` | [经典Marching Cubes](../../crates/rcmg-mesh/src/isosurface/extraction.rs) | 实现存在 | P1 · 256表、共享边缓存/预算已实现，Game/AI复用；输出f32，不保证歧义拓扑 |
| V08 · `rcmg-mesh` | [歧义MC/MC33与拓扑正确提取](../../crates/rcmg-mesh/src/isosurface/extraction.rs) | 未定位公共实现 | P1 · 文档明确未提供MC33保证；经典表不能代替 |
| V09 · `rcmg-mesh` | [Dual Contouring与Hermite/QEF管线](../../crates/rcmg-mesh/src/isosurface) | 未定位公共实现 | P2 · 未定位提取管线；复用Linalg求解QEF，不再造线代库 |
| V10 · `rcmg-mesh` | [Dual Marching Cubes](../../crates/rcmg-mesh/src/isosurface) | 未定位公共实现 | P2 · 未定位；与Dual Contouring是不同方法，不混作一个实现 |
| V11 · `rcmg-mesh` | [Surface Nets与多材料标签面](../../crates/rcmg-mesh/src/isosurface) | 未定位公共实现 | P2 · 未定位；连续标量与离散多标签表面须分别规定 |
| V12 · `rcmg-mesh` | [自适应Octree提取与跨LOD接缝](../../crates/rcmg-spatial/src/sparse_voxel_octree) | 未定位公共实现 | P2 · 固定叶SVO已有，但平衡叶/转接格与无裂缝提取未交付 |
| V13 · `rcmg-mesh` | [大体数据多遍/并行提取](../../crates/rcmg-mesh/src/isosurface/extraction.rs) | 未定位公共实现 | P2 · 当前缓存MC不等于Flying Edges/并行多遍；这是效率方案选择，不额外强制每一替代后端 |
| V14 · `rcmg-spatial` | [TSDF融合与分块重建](../../crates/rcmg-spatial/src/sparse_voxel) | 未定位公共实现 | P3 · 未定位TSDF融合/权重/观测更新与重建；普通稀疏体素不能代替 |
| V15 · `rcmg-spatial` | [点/单元关联的标量向量张量场](../../crates/rcmg-mesh/src/isosurface/types.rs) | 部分/有缺口 | P2 · 现有ScalarGrid/brick为不同用途；通用场关联、有效域、梯度与多材料元数据未贯通 |
| V16 · `rcmg-calculus` | [流线/路径线与向量场追踪](../../crates/rcmg-calculus/src/ode) | 未定位公共实现 | P2 · ODE已有，未定位含场插值、域边界、停滞和步数状态的通用场追踪API |
| V17 · `rcmg-mesh` | [网格切片/裁剪/截线的通用查询](../../crates/rcmg-algo/src/boolean) | 部分/有缺口 | P2 · 局部三角/BRep分割已有，场关联、来源和退化完整切片管线待归集 |
| V18 · `rcmg-geometry` | [空间插值/自然邻居与重采样](../../crates/rcmg-spatial/src/sparse_voxel/sdf.rs) | 部分/有缺口 | P2 · 局部规则格/曲线插值已有；点集自然邻居、守恒重采样不能从依赖Spade推断交付 |
| V19 · `rcmg-calculus` | [体数据滤波/形态与距离变换](../../crates/rcmg-calculus/src/lib.rs) | 未定位公共实现 | P3 · Tensor有索引/广播/归约/矩阵乘法，未定位通用三维滤波、形态和距离变换管线；基础采样另见V02 |

</div>

</details>

<details><summary>点云与过程生成 · 5项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| P01 · `rcmg-algo` | [PCA法向和ICP配准](../../crates/rcmg-algo/src/pointcloud/normal) | 实现存在 | P1 · PCA/采样原f32合同归集Algo；ICP原生f32/f64、准备VP索引、门限/容量/真实停止和矩阵RMS。全局配准、完整性能/绑定不因局部ICP完成。 |
| P02 · `rcmg-algo` | [点云滤波、聚类与全局配准](../../crates/rcmg-algo/src/pointcloud) | 部分/有缺口 | P2 · PCA/ICP/采样和Autonomous欧氏聚类存在；GroundSegmentation实际仅高度阈值，未定位完整RANSAC/DBSCAN/FPFH/全局多路配准公共链 |
| P03 · `rcmg-game` | [均匀、体素、Poisson与蓝噪声采样](../../crates/rcmg-algo/src/pointcloud/sampling.rs) | 部分/有缺口 | P2 · 通用点云采样已归Algo；Halton/Hammersley归Stats候选。Game仍有分层/蓝噪声/重要性采样，规范输入、质量/尺度合同及唯一Owner归集未收尾；实现存在不代表分类或性能成熟。 |
| P04 · `rcmg-stats` | [真实Sobol低差异序列](../../crates/rcmg-stats/src/low_discrepancy/sobol.rs) | 实现存在 | P0 · 真实二维32位Sobol与数字XOR移位、f64输出和明确耗尽已公开有限签收；同目录新增Halton/Hammersley与数字反转，Game旧正文移除，新采样候选仍待公开验收。非Owen扰乱，非任意维质量承诺。 |
| P05 · `rcmg-game` | [噪声与纹理场批处理](../../crates/rcmg-game/src/noise_texture.rs) | 实现存在 | P2 · 真实噪声/纹理输出已归集；瓦片拼接与频谱/统计品质分项测 |

</div>

</details>

<details><summary>碰撞与仿真 · 8项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| S01 · `rcmg-collision` | [GJK/EPA/SAT与支撑映射](../../crates/rcmg-collision/src/gjk.rs) | 部分/有缺口 | P0 · GJK固定32轮假无交已替换为米制容差/显式预算三态；静态四点工作集复用Core范数、Geometry最近点及认证符号。内置f32作者/f64相对工作，EPA种子/终止、原生f64形状/严格距离证书及性能仍另验；整族保持partial。 |
| S02 · `rcmg-collision` | [CCD、接触流形与可失败查询](../../crates/rcmg-collision/src/ccd.rs) | 部分/有缺口 | P1 · 有有限形状实现；旋转/一般凸体/退化/预算和一致结果合同未整体完成 |
| S03 · `rcmg-physics` | [RCMG自有物理世界](../../crates/rcmg-physics/src/world.rs) | 部分/有缺口 | P1 · 规范数据和部分积分/约束存在，自动碰撞仍单位球/简化地面；Xor生产仍Rapier |
| S04 · `rcmg-physics` | [SPH、软体、车辆与破坏](../../crates/rcmg-physics/src/lib.rs) | 部分/有缺口 | P2 · Xor有SPH核、质点软体/布料绳索、车辆与破坏实现，尚未作为RCMG规范后端归集并等价验收 |
| S05 · `rcmg-physics` | [FEM/PDE与体积材料求解](../../crates/rcmg-physics/src/lib.rs) | 未定位公共实现 | P3 · 未定位通用有限元装配/边界条件/材料本构/体网格闭环；Tensor和ODE不等于FEM |
| S06 · `rcmg-robot` | [机器人运动学/IK与RRT规划](../../crates/rcmg-robot/src/kinematics.rs) | 部分/有缺口 | P2 · 原Robot FK/位置IK/RRT接口。清查发现旧IK实际为固定Jᵀe；候选改为消费Optim自适应LM与Calculus数值Jacobian，真实FK位置残差签成功。姿态/限位/碰撞耦合与规模性能仍未签收。 |
| S07 · `rcmg-autonomous` | [SLAM、定位控制与规划完整度](../../crates/rcmg-autonomous/src/lib.rs) | 部分/有缺口 | P3 · OccupancyGrid/控制等存在；Pose/里程计已真实复合刚体旋转，ICP/NDT归集Algo；完整SLAM、地面RANSAC和部分控制仍未完成。 |
| S08 · `rcmg-algo` | [局部NDT/ICP与定位姿态应用](../../crates/rcmg-algo/src/pointcloud/icp) | 部分/有缺口 | P0 · 旧返回初值占位已删除；Algo唯一ICP和真实高斯NDT复用Spatial/SVD/Optim，Autonomous只保最小配置适配及完整刚体Pose/里程计。局部解、27邻格分段目标、有限输入；全局SLAM/生产性能/正式绑定未完成。 |

</div>

</details>

<details><summary>平台与产品闭环 · 5项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| X01 · `rcmg-bim` | [BIM/IFC与数量、空间计算](../../crates/rcmg-bim/src/lib.rs) | 部分/有缺口 | P2 · IFC Parser明确只提墙柱梁板名称/GUID；输出零位置/单位旋转且不解几何/placement引用，数量计算与完整IFC支持分开 |
| X02 · `rcmg-gpu` | [GPU计算及CPU/GPU一致合同](../../crates/rcmg-gpu/src/backend.rs) | 部分/有缺口 | P2 · 既有CUDA/CANN假成功已修为明确不可用，默认描述不伪造硬件，失败不写主机切片；零block返回错误，无消费者空WGPU facade退役。真实wgpu数值/性能和Web安全异步仍分别验，整族保持partial。 |
| X03 · `rcmg-ffi` | [Rust/WASM/Python/TS绑定与示例覆盖](../../crates/rcmg-ffi/src/lib.rs) | 部分/有缺口 | P1 · 2026-12-15 目录有 199 个入口、184 个网页实验，其中 173 个 Showcase。不同预设共享算法入口，Rust、WASM、TS 与 Python 仍按实际导出分别验收 |
| X04 · `rcmg-geometry` | [建模/拾取/框选的真实消费路径](../../crates/rcmg-geometry/src/ray_query) | 部分/有缺口 | P1 · 同一数学Owner需要产品Controller实际调用；资源参考查询不自动关闭普通CPU选择缺口 |
| X05 · `rcmg-ffi` | [逐算法强类型TS/脚本API](../../crates/rcmg-ffi/src/javascript) | 部分/有缺口 | P2 · 已有部分强类型FFI及runExample JSON入口；后者不是每个算法的TS Input/Result类型覆盖 |

</div>

</details>

<details><summary>数值与优化 · 1项</summary>

<div class="rcmg-audit-table">

| 编号 / Owner | 能力与原入口 | 状态 | 缺口、边界及顺序 |
| --- | --- | --- | --- |
| N20 · `rcmg-ai` | [神经前向、可微与隐式表示](../../crates/rcmg-ai/src/neural) | 部分/有缺口 | P2 · 点云归集Algo后显式保留AI实际能力：MLP前向、SDF/占用结构与可微入口。MLPLayer zip维度不检查、训练/形状合同/性能未完整验收；不是通用深度学习训练引擎。 |

</div>

</details>

## 公共合同设计

以下是设计合同，不是新可调用函数；不创建新crate、不导出todo/空结果实现。所有检查项已追到其中一组，原权威规划继续约束依赖与迁移。

<details><summary>数值、线代、微分与优化 · numerics</summary>

**职责**：Core/Scalar/Linalg/Calculus/Optim/Stats/Tensor/SIMD各守原Owner

**原数据与必要扩展**：XYZ&lt;T&gt;、DenseMatrix/Vector、CSR/COO/CSC、Complex&lt;T&gt;、Dual64/SecondOrderDual64、FloatConstants；已有数据不重建

**入口与关系**：直接复用solve_sparse_system/try_evaluate_*等原checked入口；缺的统一误差/耗尽报告在原Owner扩展，不包一层通用Solver

**精度、单位与合法域**：同一表达式原生f32/f64或非Copy可微标量；Jacobian/Hessian的变量身份和稀疏布局不得丢失

**结果、错误、寿命与预算**：每个误差字段写量纲；数值容差/秩阈值不同于世界长度。非有限、奇点、线性失败、耗尽/取消分开；不返回零向量冒充成功

**设计入口**：复用solve_sparse_system_with_workspace / try_evaluate_value_jacobian_hessians / solve_constrained

**输入**：原矩阵/算子、变量片、残差回调与Owner options

**结果**：原报告/稀疏导数；耗尽与数值失败保原状态

</details>

<details><summary>身份、图、空间与拓扑结构 · structures</summary>

**职责**：Core身份/图；Spatial查询索引；Topo拓扑；Mesh索引网格

**原数据与必要扩展**：GenerationalHandle/ScopedGenerationalHandle、RevisionId、原AABB/BVH与各索引、HalfedgeMesh/PlanarArrangement/ExactBRep

**入口与关系**：使用原查询ports、checked构建/refit和工作回调；场景数据只投影原Bounds/索引/源版本，不复活BoundsIndex包装

**精度、单位与合法域**：索引不拥有宿主作者；查询必须绑定同一数据快照/修订，拓扑变更给完整来源cohort及映射

**结果、错误、寿命与预算**：持久句柄校验scope/generation/revision；查询候选与真实命中分开。构建、更新、查询容量与暂存计费；过期数据不能当未命中

**设计入口**：复用try_build_with_options / refit_checked / query ports

**输入**：原数据借用/Arc快照、原Bounds、源身份和修订

**结果**：原索引或源ID结果；更新成功才换代，拒绝不破坏旧索引

</details>

<details><summary>基础几何、曲线与曲面 · analytic-geometry</summary>

**职责**：Geometry原语/谓词；Curve曲线；Surface曲面

**原数据与必要扩展**：原XY/XYZ、Ray/Line/Segment、ParametricCurve&lt;T&gt;、CurveJet&lt;T&gt;、PlaneSurface&lt;T&gt;及NURBS，不新建AD曲线镜像

**入口与关系**：保原point/jet/domain和Curve语义；公共Curve支持同一可微类型，参数导数必需，数值近似显式选择；借用描述符+按原字段槽读取变量

**精度、单位与合法域**：输入原生参数；位置m、角rad、方向/权重无量纲。开放夹域、周期回绕、端点单侧、重复节点及分段不可微状态写明

**结果、错误、寿命与预算**：几何合法与求解准入分离；原生f64不经f32。判号证书不等于构造精确。全分支未解决区与真空交集分别报告；最近点候选不冒充全局证书

**设计入口**：原ParametricCurve::point_at/jet、Curve::derivative及checked求交；设计借用字段投影

**输入**：原曲线/曲面、原生参数与只读变量片，不每次map出完整Dual控制网

**结果**：XYZ/CurveJet及原未解决区间报告；parameter-Jet与控制变量Jacobian分开

</details>

<details><summary>二维材料域、布尔、轮廓和偏移 · regions</summary>

**职责**：Topo区域事务；Geometry谓词/环；Curve侧边与连接

**原数据与必要扩展**：原Polygon2&lt;T=f32&gt;/XY承担单环；Topo PolygonSet/Region/Boundary/EdgeSource承担材料/孔与来源，BooleanOp已由Algo归Topo。Curve只持有向构造轮廓及逐边来源，不另造Scene/坐标模型。

**入口与关系**：后续G09/G10已提供polygon_boolean[_with]/normalize_polygons/offset_polygons[_with]/stroke_polylines[_with]；本设计审计本身不算实现。

**精度、单位与合法域**：闭环不重复尾点；自交/嵌套按EvenOdd或NonZero正规化；正负偏移、miter/bevel/square/round与butt/square/round合同分开；任意平面复用PlaneSurface&lt;f64&gt;

**结果、错误、寿命与预算**：空区域合法；边/点接触与有面积结果分别表示。输出孔与外环方向、生成片及原边参数谱系保留；不随意epsilon焊接。内缩消失/分裂/合并及工作预算必须报告

**设计入口**：Topo polygon::{polygon_boolean, polygon_boolean_with, normalize_polygons, offset_polygons, offset_polygons_with, stroke_polylines, stroke_polylines_with}

**输入**：借用环与来源、操作、填充规则、距离m/弦高m/连接端帽、limits和取消

**结果**：多连通材料集、孔/外环与全来源映射、接触关系；合法空集与失败区分

</details>

<details><summary>DT、Voronoi、凸包与体剖分 · proximity</summary>

**职责**：Algo邻近剖分原登记；Mesh提供唯一CDT/索引拓扑；Geometry提供谓词

**原数据与必要扩展**：输入借用XY/XYZ与显式源ID；同坐标重复点保完整cohort；关系结果只存原点索引/邻接，不能拥有另一份坐标池或公开Spade句柄

**入口与关系**：设计build_delaunay_2d/dual_cells/clip_cells；普通DT和Voronoi共享同一修订的原边/面、对偶关系；凸包归Geometry原语构造合同

**精度、单位与合法域**：少于3点、共线/共圆、精确重复/正负零、无界单元合法关系显式表示；不随机jitter。受约束CDT与普通欧氏Voronoi不同

**结果、错误、寿命与预算**：有限边/射线分型，不用任意大框伪装无界；裁剪复用Topo区域内核。外心舍入及零长对偶边不隐瞒；3D/加权/内蕴剖分是后继合同，不能混算2D完成

**设计入口**：设计build_delaunay_2d / dual_cells / clip_cells

**输入**：借用XY&lt;f64&gt;及源ID；同一快照、重复cohort/退化政策、裁剪区域

**结果**：唯一三角/半边关系与Voronoi对偶索引视图，有限边/无界射线及单元；裁剪借Topo结果

</details>

<details><summary>离散算子、网格处理与重建 · mesh-processing</summary>

**职责**：Mesh规范网格/离散算子；Linalg求解；Topo边界验证；Algo点云适配

**原数据与必要扩展**：复用IndexedTriangleMesh、IndexedPolygonMesh、HalfedgeMesh、VertexNeighborhoods及属性结构；先在原类型扩展必要f64/借用能力，不保Algo第二网格模型

**入口与关系**：设计离散算子装配、参数化、形变、重网格与重建入口；QEM/Loop/Catmull-Clark等原入口保持，缺的只在对应Owner补

**精度、单位与合法域**：输入流形/开壳/三角汤合法域按算子声明；按面角UV、材料、crease、边界和来源不因焊接丢失。连续测地与边图最短路是不同方法

**结果、错误、寿命与预算**：原地操作若失败需保输入；更倾向借输入返回结果与old→new映射。误差是QEM/近似/认证分别注明，重建和简化不承诺原BRep精确形体。Mesh不可依赖Topo或AI；须依赖这些数据的复合事务由Algo/调用方装配，输入为原坐标/法向借用，不复制领域对象。

**设计入口**：复用简化/细分；设计离散算子、UV/形变/测地/重建的原Owner入口

**输入**：原索引/半边网格、按面角属性、边界/约束及工作区；f64扩展原类型

**结果**：规范网格/矩阵/场与old→new映射；不覆盖材料/UV接缝，不转成CAD作者

</details>

<details><summary>建模、几何约束和装配 · cad-constraints</summary>

**职责**：CAD作者数学事务；Constraints通用约束；Optim/Linalg/Calculus求解；Topo拓扑

**原数据与必要扩展**：原ExactBRep/定义实例、约束图/自由度/接头、Curve/Suface和源ID；不将Xor文档、UI对象或ECS放入公共内核

**入口与关系**：现有checked事务与try残差/Jacobian/Hessian直接消费原Owner；作者层只映射数据、权限/active scope和历史提交

**精度、单位与合法域**：每操作先核输入版本/作用域，提交一次；三角显示边不等于拓扑边。距离m/角rad/面积m²/体积m³与方程归一化分别审计

**结果、错误、寿命与预算**：失败/未解决不写作者、不换Scope、不返回空成功；推拉/偏移/交线/修补的支持域/谱系/回滚写明；旧Euler与NDT式占位不能注册成可用工具

**设计入口**：复用原checked拓扑/作者数学事务及try残差/求解接口

**输入**：原定义/实例/拓扑、作用scope、修订、参数和显式权限策略

**结果**：候选拓扑/求解报告/来源变更；只有完成结果可由Xor一次提交历史

</details>

<details><summary>标量/向量场、SDF、光线步进与等值面 · fields-contouring</summary>

**职责**：Geometry距离/取样协议与追踪；Spatial场数据/采样；Algo模型→SDF构建；Mesh提取/接缝；Linalg QEF；Calculus重初始化/场积分

**原数据与必要扩展**：复用ScalarGrid、VoxelGrid、SparseVoxelField/NarrowBandSdf、SVO及IndexedTriangleMesh；补必需的采样有效域/未知状态/梯度/误差和场关联，不造第二体素仓库；ScalarGrid仅借用视图，不是第二体素仓库。若原NarrowBandSdfSample需供更低层复用，只将纯取样数据归Geometry并扩展原类型，不复制同义Sample

**入口与关系**：设计原样本合同和静态回调驱动signed_distance/trace_distance/extract_isosurface；Geometry不依赖Spatial或Mesh，模型构建由Algo组合现有Owner。体积积分保原try_ray_march；不为各论文造同义trait

**精度、单位与合法域**：区分值/距离/密度/标签；origin/spacing为m，梯度按坐标frame正确变换。未观测不等于0；开壳只允许明确无符号/未知符号。距离下界/Lipschitz担保才能安全sphere trace

**结果、错误、寿命与预算**：Hit/Miss/Unresolved/错误与取消分开；MC/DC/DMC/SurfaceNets拓扑/尖锐/标签政策不同。Hermite与QEF退化有诊断；LOD共享全局采样身份、邻接与转接面，邻块缺失不能假装无裂缝

**设计入口**：设计模型距离构建、trace_distance及共用提取入口；保原try_ray_march

**输入**：原场借用/静态采样回调、有效域/误差/梯度、ray参数域、iso/标签、method与limits

**结果**：距离/命中或明确Miss/Unresolved；网格/来源/LOD诊断，不暴露GPU设备或后端句柄

</details>

<details><summary>点云、配准、采样和过程场 · pointcloud-procedural</summary>

**职责**：Algo点云通用计算；Game过程场/专有策略；Spatial邻域；Stats随机序列

**原数据与必要扩展**：复用XYZ点片、原PCA/ICP报告、源点索引、Core刚体变换；Autonomous重复Pose/ICP须适配原数值/配准Owner

**入口与关系**：复用实际ICP/PCA并设计checked滤波/特征/全局配准扩展；随机输入显式算法ID/版本/seed和域，Sobol不能以Halton替身实现

**精度、单位与合法域**：变换明确source→target及坐标frame；旋转必须参与。点法向/颜色/权重与来源绑定；半径/间距m，密度m^-2或m^-3

**结果、错误、寿命与预算**：预处理、索引建立/复用、对应、数值求解分阶段测量；输出未收敛/欠约束/超预算，禁止返回初始猜测伪装成功；场景规则仅为策略输入

**设计入口**：扩展原PCA/ICP为可失败/带诊断消费链，不另包同义配准器；设计缺的原Owner算子

**输入**：原XYZ点片及属性/源索引、邻域查询回调、frame、seed/算法版本、预算

**结果**：source→target的原Core刚体变换、残差/迭代/终止与来源；不返回初值假装完成

</details>

<details><summary>碰撞、动力学、机器人与连续场 · simulation</summary>

**职责**：Collision查询；Physics仿真；Constraints接触/关节；Robot/Autonomous专有控制

**原数据与必要扩展**：复用Collider/RigidBodyDescriptor/State、稳定ID、接触/关节数据、原kinematic图与Core变换；Xor仅映射ECS/Rapier句柄

**入口与关系**：原可运行宿主后端保留；自有World按能力逐项完成再切换，不把Rapier引为RCMG运行依赖。FEM/软体等先定实际消费者和离散数据

**精度、单位与合法域**：m、s、kg及力/惯量等量纲成套；固定步/子步/热启动、事件及确定性范围明确；GJK/CCD耗尽不是分离证据

**结果、错误、寿命与预算**：查询先有可失败/未解决合同，再构造接触与仿真。批量/岛/缓存及非零工作量预算可观察；薄壳/混合姿态/大尺度与长期能量、实际负载单独验

**设计入口**：在原World/查询/关节入口设计checked step/batch query，不增加第二World

**输入**：原Collider/RigidBody/关节/场状态、m/s/kg参数、dt秒、子步与预算

**结果**：状态更新/事件和终止诊断；查询未解决不能生成虚假接触或直接判分离

</details>

<details><summary>平台、绑定、注册与Xor边界 · integration</summary>

**职责**：FFI只适配；GPU后端只计算；RCMG Owner判可用性；Xor管资源/设备/作者/交互

**原数据与必要扩展**：复用原规范数据与能力目录，不另造每语言版本的几何模型；数组布局、索引宽度、u64身份与结果状态显式编码

**入口与关系**：Rust/wasm-bindgen/TS/Python入口薄映射同一checked函数；只有JSON runExample不算每算法强类型API。算法仅设计时不导出空实现函数

**精度、单位与合法域**：u64身份用BigInt或十进制串，不能静默过JS Number；借用不越任务/内存增长生命周期。CPU闭包不自动是GPU shader，GPU合同须独立ABI/采样一致性

**结果、错误、寿命与预算**：可用性必须有实际后端，设计/候选不可注册Available。统一验收Git包身份，三库外部消费者不混RCMG SHA；CI/Pages/注册包、性能与产品各自签收

**设计入口**：原Owner typed函数的Rust/WASM/TS/Python映射与实际可用性查询

**输入**：规范Input/Result、明确数值/索引/ID编码、生命周期与实际后端

**结果**：同一状态/错误；计划项无伪造可调用函数。不同语言共享同一语义而非各自算法

</details>

## 下一阶段顺序

1. 设计审计基线保留；旧AD/offset候选原件保留，G09/G10按后续真实源码和独立节点推进，不把候选/接口数当算法完成。
2. 修/退役P0假成功及身份错误；核真实消费者与最小反例
3. 数据合同和原类型扩展、公共Curve f64/AD与取消/预算语义按依赖收口
4. 二维材料布尔/正规化/偏移/清理；普通DT+Voronoi同一对偶及裁剪
5. 模型距离/SDF、可失败追踪、可靠等值面与体数据规模，再按实际需求选DC/DMC等后端
6. 离散算子/UV/重建/形变及体网格；物理内核和专有扩展按消费者推进
7. 每个有限节点同步真实示例/绑定/外部消费者/性能并按归属双端发布，不等全库做完才提交

## 证据与边界

全仓检索范围为11,697个Git跟踪Rust/WGSL生产路径文件；内联或部分测试目录可能命中，已对关键命中读正文与Owner导出。
零命中仅支持“所审范围未定位”，不是不存在任何等价实现的数学证明。算法族分类、源码审查和真正跑通分别记录。
条目数只表示此清单边界；新增主流语义项应先补入同一清单，替代后端不自动变成强制工作包。

## 参考基准

- [CGAL Package Overview](https://doc.cgal.org/latest/Manual/packages.html)：6.2.1。
- [libigl Tutorial](https://libigl.github.io/tutorial/)：在线教程，检索2026-12-07；不猜发行标签。
- [Open3D Geometry/Pipelines](https://www.open3d.org/docs/release/tutorial/geometry/index.html)：0.19.0。
- [VTK Flying Edges/Surface Nets/Delaunay APIs](https://vtk.org/doc/nightly/html/classvtkFlyingEdges3D.html)：nightly各页分别9.7.20261206/9.7.20261204；首页缓存9.7.20261027，不伪装同一制品。
- [Spade](https://docs.rs/spade/2.15.1/spade/)：2.15.1（既有Cargo锁）。
- [Sphere Tracing](https://experts.illinois.edu/en/publications/sphere-tracing-a-geometric-method-for-the-antialiased-ray-tracing/)：Hart 1996。
- [Dual Contouring of Hermite Data](https://people.eecs.berkeley.edu/~jrs/meshpapers/JuLosassoSchaeferWarren.pdf)：Ju/Losasso/Schaefer/Warren 2002。
- [cga.js 作者项目](https://github.com/yszhao91/cga.js/tree/75d64283f6a03d3da369733bd135eefd1d8e2ccf)：75d64283f6a03d3da369733bd135eefd1d8e2ccf。
- [Dual Marching Cubes](https://doi.org/10.1109/VISUAL.2004.28)：Nielson 2004，DOI核对；出版页机器人检查，未完整读取该页正文。
- [iOverlay official source](https://github.com/iShape-Rust/iOverlay/tree/88895f195236a07a501cc6ef0e5abf67e4dc6c7d)：9.2.1 / 88895f195236a07a501cc6ef0e5abf67e4dc6c7d。
- [Clipper2 official offset source](https://github.com/AngusJohnson/Clipper2/blob/21ebba05db8894f0c7217ad35ea518080f324946/CPP/Clipper2Lib/src/clipper.offset.cpp)：2.0.1 / 21ebba05db8894f0c7217ad35ea518080f324946。
- [PCL Normal Distributions Transform](https://github.com/PointCloudLibrary/pcl/blob/3346843ea6b97697a1577293aa9cdf236b5c7ffb/registration/include/pcl/registration/impl/ndt.hpp)：1.15.1 / 3346843ea6b97697a1577293aa9cdf236b5c7ffb。

## English reading note

This is a bounded, source-reviewed capability checklist, not a claim of complete mathematical coverage or production readiness. Status counts describe semantic checks rather than functions or required backends. Existing implementations, partial contracts, frozen candidates, placeholders and unlocated public APIs are distinguished. Runtime, performance, binding and demo evidence remain independent.
