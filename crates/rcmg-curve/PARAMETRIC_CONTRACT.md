# 原生参数曲线数据与计算合同

`rcmg_curve::ParametricCurve<T = f32>` 是原 CAD 十种曲线的唯一数据 Owner。同一原类型现有原生 **f32/f64** 数据、结构校验、参数域、控制点、求值、Jet、近似弧长、最近参数候选及 `Curve<T>` 适配。f64 标量、常量及计算不经过 f32；未指定且由旧宿主合同约束时仍使用 f32。该进展不表示 CAD 作者/求解器或本类型全部编辑算法已迁移到 f64；共同Curve/AD求值已实现并按本节点验收；CAD双精度作者仍开放；精确切分/截取现由同一FloatScalar实现承接f32/f64，具体平台验收分开登记。

Rust 的默认类型参数不覆盖浮点字面量推断。旧作者需显式写 `let curve: ParametricCurve = ...` 或 `ParametricCurve::<f32>`；需要双精度写 `ParametricCurve::<f64>`。完全省略类型标注的构造表达式可能推断为 f64，不能把默认参数当成全局强制窄化。

## 数据、单位与生命周期

| 表示 | 数据语义 | 原生参数 |
| --- | --- | --- |
| Line | start/end 为 m 世界点，允许常量段 | [0,1] |
| Circle | center/rim 为 m 世界点，normal 为无量纲方向 | [0,τ] rad，回绕 |
| CircularArc | center/start/end 为 m 点；clockwise 为方向策略 | [0,1] |
| Parabola | vertex 为 m 点，axis/lateral 为 m 向量 | 显式无量纲范围 |
| Hyperbola | center 为 m 点，major/minor 为 m 向量，branch 为 ±1 | 显式无量纲范围 |
| RationalQuadratic | 三个 m 控制点，首尾权重1，中间weight无量纲 | [0,1] |
| Ellipse | center 为 m 点，major/minor 为 m 向量 | [0,τ] rad，回绕 |
| EllipticArc | 同椭圆，起止角 rad，clockwise 定向 | [0,1] |
| Bezier | 自有控制点 Vec，位置 m，次数为点数减一 | [0,1] |
| BSpline | 自有控制点、原生节点、正权、次数和closed标记 | [knots[degree],knots[count]] |

纯数据不拥有 CAD 实体、ECS、作者/存档身份或设备资源。`Clone`复制 Vec；只读计算借用原曲线，编辑生成新曲线，不修改作者。输入更新后重新校验；取消/提交和持久化版本仍由宿主事务负责，不能发布一份第二作者。

`is_valid()`检查数学结构、有限数据及参数布局，不使用 CAD 的 1e-6 m 优化准入门槛。B-Spline全部节点须有限非降序，原生域非空，权重有限正值；有理二次weight>-1保证闭区间分母无零点。常量Line/Bezier合法，不等于正则可偏移曲线。

## 运算与适配

- `domain/point_at/jet/control_point`使用上表原生参数；参数归一化、周期回绕和圆弧显式端点plateau保持原合同。圆弧`point_at`在端点plateau返回原输入端点，`jet`仍按原解析圆弧计算，不能假设两者逐位相同。
- `CurveJet`保位置和原生参数的一、二阶导数，不是单位切向；`CurveControl::Major/Minor`返回世界点，未定义或越界控制选择返回`None`。
- 原 `CurveJet<T>`直接持有`XYZ<Dual64>`或`XYZ<SecondOrderDual64>`；`ParametricCurve<T>`的同一求值、解析Jet、控制点、固定弧长及`Curve<T>`适配使用`rcmg_traits::DifferentiableScalar`。数据和梯度不经普通浮点回写。AD存储/调度归Calculus，Curve不拥有另一套AD向量/基函数。
- `length()`返回`Result<T,IntegrationError<Infallible>>`，复用Calculus原64段Simpson（65次Jet）估计，范围/预算失败不再伪装普通长度；`fixed_curve_length_with`为可失败提供者的同一适配。无连续误差证书。`nearest_parameter`仍是64种子/最多12步Newton候选，无一般全局最优证明。
- 精确切分/截段先拒绝非法结构。圆/椭圆闭合分段要求两个参数，闭合B-Spline仍显式不支持。负权有理二次求值合法，但当前正权样条编辑结果不能承载一般负权，编辑返回`UnsupportedSignedWeights`；不得夹成正权后宣称精确。
- 交点与自交入口返回原二维候选及双方native参数；保原采样、阈值与精化，不是完整求交覆盖报告，也不认证一般空间曲线的交点。
- `coincident_interval`及`planar_interval_is_degenerate`复用原精确/区间核；`None`是未认证，不能变成无交或非退化。
- `offset_2d`／`offset_2d_with`现由同一FloatScalar正文支持f32/f64，返回Result及三次Bezier、逐段源native区间、完成Jet数和四分样点最大误差（m），不是连续误差证明。累计控制点/Jet/深度/取消/分配失败保留原OffsetError，不发布部分分段。零距离不要求法向；非零沿Z×切向单位方向，原Z保留。净材料、自交重建与连续认证另验。

输入须先通过`is_valid()`再进入`domain/point_at/jet`等热路径；布局错误可能越界。结构合法也不保证所有极端值计算无溢出、数值条件良好或满足特定算法的正则性。f32有理Jet从旧夹域中心差分改为解析NURBS商递推；有理求值采用局部原点和权重缩放，因此不承诺旧错误/舍入逐位相同。投影/编辑的旧阈值不因本节点而全部消失。圆/圆弧使用 Core 缩放范数及方向角，B-Spline 复用原 NURBS 局部求值和解析齐次导数，有理二次复用同一商递推；不将微小半径、节点宽度或权重按 f32 阈值截断。极端条件下的有限范围、一般误差证明及全部旧阈值的产品迁移仍开放。

CAD的`CurveSolverState`保留原优化变量顺序、固定法向/方向/权重及求解准入；Xor缓存键显式消费该策略，曲线数据直接依赖本库。Topo拥有`PlanarArrangementCurve for ParametricCurve`实现，只投影XY并消费本库证书；本库不依赖CAD或Topo。

低层`spline_basis::basis_accumulation`现在直接支持Clone微分标量；原生浮点、区间及CAD可微样条复用同一局部三角递推。策略负责节点映射、零宽判定及算序，内核不另造微分标量trait、向量或曲线。`knot_span`借用原节点且可提升比较精度，次数p时局部递推p(p+1)/2步、暂存p+1个标量；梯度自身分配另计。CAD每次样条采样仅投影p+1个活动控制点，保原冻结f32节点值后以f64计算节点差；未夹持右端取域内单侧，修旧递归在该处双计基区间导致的一、二阶导数错误。重复节点处仅描述所选单侧分支，不承诺一般光滑。CAD每个残差批次只准备一次非NURBS可微曲线；冻结NURBS借用原节点/权重，O(N)验证一次，每次取p+1个活动点，复用同一局部解析Jet。删除CAD私有十族求值、差分Jet、圆弧/样条和64段积分正文。`FrozenNurbsView::jet_with`在点读取前检查逻辑工作容量并保留源读取/取消错误；容量不是墙钟或总内存保证。

原CAD策略中1e-6并非统一量纲：线长/半径/轴长为m，轴叉积范数为m²，normal/权重阈值无量纲，原生参数跨度按各自参数单位。该策略为旧消费者保行为，不是供所有数学情景复用的统一精度策略；其尺度一致性仍需后继修订。原两曲线交点结果保双方必有的参数和切向标记；现有一般`IntersectionPoint<T>`允许平面求交缺失第二参数并含Overlap分类，两者的合法状态不同，本片未将它们强制混用。

## 精度与能力边界

| 接口 | f32 | 原生 f64 |
| --- | --- | --- |
| 数据、is_valid/domain/control_point | 支持，保原合同 | 支持，原生精度 |
| point_at/jet | 同一解析核，修复旧有限差分端点偏差 | 十种表示解析导数，有理曲线复用NURBS内核 |
| length/nearest_parameter | 弧长Result；64段估计/64种子12步候选 | 同预算估计/候选，缩放范数及相对停止判断；无全局证书 |
| operations::Curve<T> | 原适配 | 支持同一采样/长度消费者，导数保 native 参数 |
| conservative_bounds | Line/Bezier/原正权BSpline | 同一NURBS区间核；闭合终点并入，容量或其它表示仍未知 |
| 精确切分/截取及闭合互补 | 同一实现，合法微区间不再固定拒绝 | 原生f64；保源节点域、次数/权重，详见下文 |
| 三次Bezier偏移逼近 | 同一方向公式，移除固定长度/速度拒绝，失败改Result | 原生f64，累计预算/取消和源区间，样点误差不冒充连续证明 |
| 完整区间同一性/XY退化证书 | 原有限合同保留，拒绝非法来源 | 同一FloatScalar正文；已证明/未证明分开，见下文 |
| 旧二维交点候选 | 既有有限范围 | 旧Vec入口仍f32；通用Curve求交报告另有原生泛型入口 |
| 公共AD求值、Jet、控制及固定弧长 | 同一表示/Owner支持非Copy AD | CAD共享实际求值核；作者存储仍f32，不等于完整f64 CAD编辑 |

`Curve::tangent`要求该点导数有限且非零；数学结构合法不代表各点均正则。
`map_scalar`显式转换每个标量，保表示、次数、方向和 closed 元数据；新 Vec 自有，不改原曲线。
这是精度/标量映射，不是单位转换：不能将法向、参数及权重一律乘世界长度比例。映射后调用方重新校验。

Core原`Scalar`提供原生`from_f64`；`FloatScalar`扩展Traits共同实数合同及原尾数位/EPSILON和浮点能力。六个共同解析函数与周期映射的普通浮点实现归Traits，AD实现归Calculus。
外部自定义标量实现需补齐这些能力；没有用默认 `from_f32` 桥接掩盖精度损失。
本节点原生/产品/WASM/公开发行的实际验收状态按回执登记，新增可调用方法本身不证明所有平台已验收。

当前源码以no_std+alloc组织，但依赖闭包仍启用std；关闭本包默认feature不能当成独立纯no_std平台验收。公开发行、WASM和产品消费者以节点实际证据为准。

## 分支、数值范围和迁移 / Branches, range and migration

`use rcmg_calculus::DifferentiableScalar`改为`use rcmg_traits::DifferentiableScalar`；
根装配入口从`rcmg::numerics::calculus::DifferentiableScalar`迁至`rcmg::core::DifferentiableScalar`，仍是原Traits类型。
`let length = curve.length();`改为`let length = curve.length()?;`并保留原错误。
`Curve<T>`不再要求T为Copy；保守界方法仍限定原生浮点，AD当前值不是区间证书。
CAD保留原实体/固定变量/容差及回写边界，不因计算归集改变作者精度或存档身份。

周期、重节点、夹域和显式端点平台只定义当前分支；`jet.first/second`是原曲线在映射后参数处的内侧导数，不是夹域映射复合函数的微分。`point_at`的端点平台AD可与圆弧内侧`jet`导数不同，不能拿一个当另一个的可微证书。
原生参数导数与控制变量梯度不是同一量纲。所有AD中间量仍是f64，有限当前值不保证梯度不下溢或所有极端输入精度；检查入口拒绝非有限项，不提供任意精度证明。

*The same original Curve representation evaluates primitive and non-Copy forward-AD
scalars. CAD projects its own variables and calls the Curve/Calculus owners; it retains
f32 author storage. Fixed length now returns a Result. Frozen NURBS coefficients are
borrowed and only the active p+1 controls are fetched. Branch derivatives, floating-point
range, exact f64 editing and conservative interval certification are separate contracts.*


## 原生精确编辑 / Native exact-representation editing

`split_at(T)`、`segment_between(T,T)`、`split_closed_at(T,T)`和
`closed_segment_between(T,T,branch)`在原`ParametricCurve<T>`上使用同一`FloatScalar`
正文支持f32/f64，不经f32存储或参数转换。这里“精确”指返回原曲线的同类型/有理样条
子表示，不指任意精度、连续误差界或不产生浮点舍入。Bezier与弧段子曲线域为[0,1]；
抛物线/双曲线/B样条保原生子域。截取按两参数升序，不偷偷反向；全域返回原曲线副本。
开放切分须严格在域内，圆/椭圆闭合切分须两不同参数，闭合B样条仍显式不支持。

节点仅按原生值相等识别重数，不再用1e-6合并近邻节点。Boehm节点插入保留原几何；
p+1重节点左右可以不连续，切分保两份真实单侧端点而不焊接。正权齐次计算统一缩放
权重并用局部原点，避免大世界坐标乘大权重；无法表示的输出返回`NumericRange`。
负权有理二次仍返回`UnsupportedSignedWeights`，不会改权后冒充精确编辑。
有限输入不保证任何指数范围内都可编辑；端点平台导致实际圆弧切点重合时明确拒绝。

删除旧1e-5相对参数宽度/1e-8跨度拒绝，f32调用也可保留合法微小区间；这不是新的世界
容差。下游排列证书仍按原独立区间身份/向外界认证，不从截段成功或舍入端点推出证书。
编辑为新曲线分配存储，原作者不变；点数/次数由调用方持有，Bezier工作O(n²)、暂存O(n)，
重复节点插入工作O(p(n+p))、存储O(n+p)；本便捷入口没有墙钟/取消合同，不声称生产峰值。

参考：[OCCT BSplCLib](https://occt3d.com/dev/doc/refman/html/class_b_spl_c_lib.html)和
Piegl/Tiller《The NURBS Book》A5.1节点插入的公开数学方法。未复制OCCT源码或增加依赖。

*The same original f32/f64 representation is subdivided with de Casteljau/Boehm
operations. Native knot identity is exact equality; nearby knots are not merged.
Full multiplicity preserves a discontinuity. Results own their control data and never
modify the source. Exact representation is not exact floating-point arithmetic or
continuous certification. The legacy f32 minimum parameter-span rejection is removed.*


## 三次偏移迁移 / Cubic offset migration

旧 `curve.offset_2d(distance,tolerance)` 的Option改为
`Result<CurveOffsetApproximation<T>,OffsetError>`。原`.ok_or(...)`改为保留Owner原因的
`.map_err(...)`或`?`。Xor真实Bezier作者适配同步，不重写原作者或借显示折线替代结果。
`CubicOffsetOptions::new(tolerance)`使用16384个输出控制点（每段4点，重复端点重复计）、
100000次Jet、16层默认预算；`offset_2d_with`可显式配置，并在每次Jet前调用取消函数。
这与折线采样的输出语义不同，但错误与法向公式共用原Offset Owner。

`parameter_ranges`逐段对应来源native域；输出Bezier的新参数是[0,1]。原作者被借用，
输出自己持有控制点。零距离保持原曲线值；非零方向为单位化Z×P'，不是3D速度缩短后的
XY位移。先处理XY方向，巨大Z不能先吞掉可表示的XY分量。圆弧显式端点按原point_at保真，
导数仍按内侧Jet；不承诺跨平台/重节点的全局光滑性。

递归缓存端点、中点及四分点，下一层只补八分点；拒绝面板不分配Bezier数组，所有输出
try_reserve并区分Allocation。最大误差只统计被接受面板的1/4、1/2、3/4位置差，不能作为
完整连续误差、最少分段、净轮廓或任意曲线正则性证书。预算不是总字节或墙钟保证。

*The existing cubic approximation now shares f32/f64 kernels and returns a Result.
It preserves native source ranges, owns editable Bezier controls and reports cumulative
Jet work. Fixed world-scale rejections are removed. A zero offset needs no normal;
nonzero offsets follow normalized Z×tangent and preserve Z. Sampling error is not a
continuous certificate, and the source author remains unchanged.*

## 完整区间证书 / Full-interval certificates

原 `coincident_interval` 与 `planar_interval_is_degenerate` 直接接收 f32/f64 原类型、
原生参数区间与 m 容差。先校验全部来源（含 Z）、区间有限且非零、在原域内；非法数据
不能因 XY 看似恒定获证。`Some(true)` 是该方法所定义的证明，`None` 是未知，绝非
不重合、无交或非退化。Bezier/NURBS 的宽控制盒不能证明非退化。

同一性只认证相同原表示的同区间/反向区间，或来源端点精确反向的 Line 及精确互补参数。
沿 Scalar 原 Expansion64 的加减判对应，参数在 [0,1]，不以舍入的 `1-u` 或世界点相等
替代证明。最小正 f64 参数也须保留；大坐标舍入端点别名不赋予拓扑身份。

退化只衡量完整 **XY 投影**，不是三维弧长。Line 在原 f32 及已证 f64 EFT 运算域精确比较
直径与容差，能证明真假；f64 域外使用原向外 Interval64，并在平方前按正容差归一化。
区间跨阈值仍未知，不能抬高世界容差。f64 EFT 原量为零或 2^-100..2^100；此为四因子
运算的安全域，不是几何合法性范围。Bezier/NURBS 复用原完整控制界，只认证包含成立。
原闭 NURBS 的 domain-end→start 与圆弧显式端点平台保持，显示采样从不充当证书。

两个独立网页实验分别调 A/B native 区间与显示间距、XY 范围/尺度/容差，保完整原始结果。
它们不表示旧二维交点候选、任意曲线连续求交或 CAD 作者已全面迁移到 f64。

*Full-interval identity and XY-degeneracy use the original f32/f64 types. Unknown
is not false. Exact parameter correspondence is distinct from rounded world-point
aliasing; an XY-constant curve can still have nonzero 3D length. Outward bounds
remain unresolved at uncertain thresholds. No sampled display is used as a proof.*

## 一般平面求交 / Curve–plane search

`curve_plane_intersection(&dyn Curve<T>, &Plane<T>, tolerance_m)` 及 with_options
借用原 Curve/Geometry 数据，返回原共同 `CurveIntersectionReport<T,1>`。`N=1` 仅有
曲线 native 参数；曲线对报告默认 `N=2`。未解决域统一用 `ranges`，没有平面伪参数。
同侧端点不能排除整段；仅整个原生区间的保守界经 Scalar 向外平面投影可排除。

提供者须保曲线数据合法及求值确定。平面原点有限 m，法向有限非零无量纲；不改原平面
系数，以最大分量的向外区间缩放。候选的 `abs(dot/max_component)<=tolerance_m` 是
垂直残差满足请求的充分条件，不能拿法向缩放偷偷改变距离单位。类型由局部切向估计。
同号近零不是额外交点；明确异号括区或逐点向外投影不能排除零时才提出残差合格候选。
相切根已存在的 native 子域继续查界，不重复发布端点附近的同号样点。

有限总区域/深度/每域候选迭代与各 native 参数阈值沿原 Options；无保守界、到预算或
不可再分都返回原区间及原因。区间只被保守排除或由已发布点在空间容差内覆盖时才关闭。
它不声明精确互异根计数、重根阶、相切/重合拓扑，亦不把 AD 当前值当作区间证书。
ParametricCurve 的 Line/Bezier 与 NurbsCurve 已有原界；其它可求值表示缺界时仍合法，
报告保持未知。旧二维 Vec 候选及完整空间自交仍为独立合同，不能拿本结果冒充拓扑认证。

*The same bounded search supports native f32/f64. Endpoint signs alone never exclude
a region. Whole-curve bounds, checked residual candidates and unresolved domains have
different meanings. Exhaustion is not disjointness; tolerance coverage is not exact
root counting, multiplicity or overlap certification.*

## 原生域保真与B-Spline界 / Native domain and spline bounds

周期曲线在 `[start,end)` 内直接保留原参数。大起点/周期下的 `value-start` 和余数可能
丢掉低位，不能对已在域内的值再做该运算。`domain end` 仍沿原商分支回到 start；AD
保当前分支与混合Hessian，未改变域外浮点回绕，也不声称任意巨大参数的精确约简。

Parametric B-Spline的求值现与NURBS共享同一内核，旧“小分母回退因此不能给界”的
说明已过时。`Curve::conservative_bounds`直接复用原正权 `interval_evaluation_bounds`，
没有采样包围盒或重建作者；原生f32/f64通过Scalar唯一value投影到向外f64界。
closed终点仍是真实start点，跨该点的界显式合并它，不假设控制网端点已经连续闭合。
合法但超过原核容量（最多63阶、4096 spans、65536控制点）仍未知；不把容量不足判为
几何非法。负权、域外/零区间和其它未认证表示不伪造界。

*Within a periodic native half-open domain, the parameter is preserved directly.
The endpoint and external-remainder branch policies remain distinct. The original
ParametricCurve B-Spline now consumes the same positive-weight NURBS interval kernel;
closed endpoint mapping is included in its bounds. Missing/capacity-limited bounds
remain unknown, and bounds do not certify all evaluator rounding or full intersections.*


## 解析偏移与侧向拾取

`offset_analytic_2d`的正值统一为XY的Z×T左侧；Circle/Arc真实normal和clockwise决定内外，
不能把“正值总向外”的产品语义带入通用核。它保原解析类型/native域，返回自有结果而不改来源。
直线的XY投影须非零（Z保持），圆/弧须是平行XY的支持圆；弧端支持半径一致性按64个标量epsilon
的相对比例核对，不添加世界m阈值。半径≤0为InvalidDomain，不能伪造反转圆。
数值范围、分辨率及不支持的表示显式区分；不证明自交清理/材料域或全空间曲面等距。
`offset_distance_2d`明确采用支持直线/支持圆；其它表示沿原nearest_parameter候选投影左法向，
不暗中声称有限弧或非凸曲线的全局距离。Xor原圆弧正值向外约定在调用边界显式映射。


## 原二维曲线对的覆盖报告

`ParametricCurve<f32>::intersections_with(other,tolerance_m)`改为
`Result<CurveIntersectionReport<f32>,CurveIntersectionError>`，沿原共同数据，不再发布第二份交点DTO。
它查询原来源的XY投影，输出Z=0；原XYZ/控制点/权重/原生域须合法有限，不改作者数据或参数。
正容差按原请求使用，不能抬为1e-6。无效输入/非有限求值/数值范围与空结果分开。

非退化Line-Line直接消费Geometry同次认证、ties-even坐标和双侧参数；请求精度不足以容纳
原f32存储时保ParameterResolution。原共享端点和几乎平行的合法交点不再被世界阈值删掉。
实际Disjoint可完整返回；Overlap返回两个真实边界点并保未认证域，不能用两点覆盖整个连续重合轨迹。
角度分类仍是局部切向估计，不是相切重根证书。

其它表示保原解析/分段候选，并使用同一有界最小二乘正文精化XY残差；
完整原生参数矩形始终保UncertifiedCoverage。固定每侧最多384分段、最多147456片对；
这是访问片对的界，不是任意输入次数/控制点数量的总运算量界或性能保证。
空候选不能解释为Disjoint，也不证明根数/唯一性/自交/材料区域。自交与隐式直线入口沿下节共同检查报告处理，平台/完整根认证分别记录。

Topo策略直接接收同一检查报告；查询错误是Error，未解决范围是Warning并保原生数据，
且增量移除/替换后从当前Records再投影诊断，不缓存跨来源旧警告。认证Line策略沿原证据路径。
Xor查询响应区分有限曲线complete_within_tolerance/partial、线性集合complete_linear_relation及partial_storage；
连续重叠和无界边界直接投影Geometry证据，不给无界参数轴填假范围。原Metric裁剪/延伸仍消费候选，
不声称全域根已枚举；实际错误向上传递，不再unwrap_or_default伪造无命中。


## 原生XY自交报告

`ParametricCurve<f32>::self_intersections(tolerance_m)`返回同一Result/Report，原Z须有限、输出Z=0。
无效来源或非正/非有限容差明确InvalidInput，不再抬到1e-6m；畸形节点须在domain索引前拒绝。
交点保原生有序t1/t2；旧分段访问、非邻资格、周期首尾与同段/相邻段覆盖缺口分别处理。
仅非零XY Line和原Bezier的X/Y单调坐标证明允许完整空结果；Z单调不能证明XY投影单射。
其它情形保完整原生参数方形及SelfIntersectionCoverage。没有候选不等于无自交；首尾闭合不等于内部交叉。

分段候选在原叶参数域内调用同一Optim精化，不保第二份Newton。区间求交保持原1/8收敛目标；
自交仅候选模式按请求世界误差复验，在f32存储限制下不强制更严的内部目标，但始终保未认证范围。
去重须同时核对几何距离与两个原生参数，不用世界误差直接作为参数阈值。
原精化端点夹域/越界拒绝测试迁到共同核，未删除；完整自交认证和大规模性能不在此片签收。

Topo策略直接消费报告，默认未实现策略是未知；丢弃坏候选后保覆盖缺口，缺双参数或查询失败为明确错误。
覆盖只保同一Records并沿原生命周期移除/替换，不保过期来源；自交诊断只列一个来源ID。

*The native f32 XY self-query now returns the same checked report. Invalid sources/tolerances are errors;
only an established XY injectivity proof permits complete empty output. Other branches retain
SelfIntersectionCoverage. Refinement is shared, but candidate acceptance cannot grant interval coverage.
Original parameters and source data are preserved; generic 3D/f64 queries retain their own contracts.
The original implicit-line entry now uses the checked single-curve-axis contract below.*


## 原隐式线检查报告 / Implicit-line query

`intersections_with_line(&line, domain, tolerance_m)`借用原ParametricCurve::Line的start/end，
直线参数为`start+(end-start)t`，不接收在f32中预先相减后的方向。domain直接采用Geometry的
LineParameterDomain；零XY方向、非法来源或非正/非有限容差为错误。原Z须有限、输出Z=0。
返回共同Result/`CurveIntersectionReport<f32,1>`，唯一范围属于有限曲线，不伪造无限线范围。
交点t1为曲线原参数，t2为直线原两点参数，非距离；Line分支使用Geometry精确关系和统一
存储投影。连续重合仍保未认证覆盖，不能把两个边界说成全部离散根。

非线性分支精确提升原f32系数至同一泛型f64模型供搜索，并沿唯一曲线—平面核获取候选。
有保守界时使用默认16,384区域/80层/32次局部迭代预算；缺界时最多384原采样域各用同一
公共有界精化，原生范围未获证始终保留UncertifiedCoverage。降回f32的原参数/求值、线性
重建残差和请求容差再次核对；原周期政策只认领接缝，不按空间epsilon合并不同原生根。
这不是完整非线性根数/阶数/重合拓扑认证，不签任意f64作者编辑或CAD拓扑修改。

*The implicit-line API now borrows the original two-point Line and returns a checked one-axis
report. It shares Geometry incidence/projection and the common plane search, with no private Newton
or tolerance floor. Nonlinear coverage remains explicitly unresolved; display clipping never narrows
an unbounded computation domain.*


原`CurveIntersection`公开导出已撤销，原裸Vec调用迁移至上述Result/Report及
`IntersectionPoint<T>`。解析候选内部只保双方原生参数种子；最终空间点/接触分类
由共同Owner处理，不携带第二套结果数据。有限与隐式Line入口共用同一存储投影和
原Curve局部接触政策，修正共线端点接触在两入口被分别标为Tangent/Transversal的问题。
本分类仍为局部切向估计，不新增重根阶数或连续重合证书。
