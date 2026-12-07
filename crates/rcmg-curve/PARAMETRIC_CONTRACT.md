# 原生参数曲线数据与计算合同

`rcmg_curve::ParametricCurve<T = f32>` 是原 CAD 十种曲线的唯一数据 Owner。同一原类型现有原生 **f32/f64** 数据、结构校验、参数域、控制点、求值、Jet、近似弧长、最近参数候选及 `Curve<T>` 适配。f64 标量、常量及计算不经过 f32；未指定且由旧宿主合同约束时仍使用 f32。该进展不表示 CAD 作者/求解器或本类型全部编辑算法已迁移到 f64；AD 归集继续单独开发。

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
- 原 `CurveJet<T>` 是无标量运算约束的数据结构，可直接持有原 `XYZ<Dual64>` 或 `XYZ<SecondOrderDual64>`；不新建微分Jet或向量。其泛型数据与代数可以保留控制变量的Jacobian/Hessian，但不表示 `ParametricCurve<Dual64>::point_at/jet` 已有公共实现。CAD现有可微残差已直用这两项原数据；私有曲线求值、差分Jet和递归样条仍按同一AD节点迁移。
- `length`是原64段Simpson估计；`nearest_parameter`是64种子及最多12步Newton候选。均无一般误差/全局最近点证明。
- 精确切分/截段先拒绝非法结构。圆/椭圆闭合分段要求两个参数，闭合B-Spline仍显式不支持。负权有理二次求值合法，但当前正权样条编辑结果不能承载一般负权，编辑返回`UnsupportedSignedWeights`；不得夹成正权后宣称精确。
- 交点与自交入口返回原二维候选及双方native参数；保原采样、阈值与精化，不是完整求交覆盖报告，也不认证一般空间曲线的交点。
- `coincident_interval`及`planar_interval_is_degenerate`复用原精确/区间核；`None`是未认证，不能变成无交或非退化。
- `offset_2d`返回三次Bezier分段及四分样点实测最大误差（m），不是连续误差证明。16层预算耗尽仍超差或参数不能继续二分时返回`None`；失败时不发布部分分段。原偏移族、尺度/拐角和自交材料重建仍各有未完成合同。

输入须先通过`is_valid()`再进入`domain/point_at/jet`等热路径；布局错误可能越界。结构合法也不保证所有极端值计算无溢出、数值条件良好或满足特定算法的正则性。原 f32 求值/投影/编辑仍保原数值阈值以维持真实作者行为。f64 圆/圆弧使用 Core 缩放范数及方向角，B-Spline 复用原 NURBS 局部求值和解析齐次导数，有理二次复用同一商递推；不将微小半径、节点宽度或权重按 f32 阈值截断。极端条件下的有限范围、一般误差证明及全部旧阈值的产品迁移仍开放。

CAD的`CurveSolverState`保留原优化变量顺序、固定法向/方向/权重及求解准入；Xor缓存键显式消费该策略，曲线数据直接依赖本库。Topo拥有`PlanarArrangementCurve for ParametricCurve`实现，只投影XY并消费本库证书；本库不依赖CAD或Topo。

低层`spline_basis::basis_accumulation`现在直接支持Clone微分标量；原生浮点、区间及CAD可微样条复用同一局部三角递推。策略负责节点映射、零宽判定及算序，内核不另造微分标量trait、向量或曲线。`knot_span`借用原节点且可提升比较精度，次数p时局部递推p(p+1)/2步、暂存p+1个标量；梯度自身分配另计。CAD每次样条采样仅投影p+1个活动控制点，保原冻结f32节点值后以f64计算节点差；未夹持右端取域内单侧，修旧递归在该处双计基区间导致的一、二阶导数错误。重复节点处仅描述所选单侧分支，不承诺一般光滑。求解器全状态准备、有限差分Jet/积分及其余私有数学仍分别开放；此低层端口不是`ParametricCurve<Dual64>`完整公共求值。

原CAD策略中1e-6并非统一量纲：线长/半径/轴长为m，轴叉积范数为m²，normal/权重阈值无量纲，原生参数跨度按各自参数单位。该策略为旧消费者保行为，不是供所有数学情景复用的统一精度策略；其尺度一致性仍需后继修订。原两曲线交点结果保双方必有的参数和切向标记；现有一般`IntersectionPoint<T>`允许平面求交缺失第二参数并含Overlap分类，两者的合法状态不同，本片未将它们强制混用。

## 精度与能力边界

| 接口 | f32 | 原生 f64 |
| --- | --- | --- |
| 数据、is_valid/domain/control_point | 支持，保原合同 | 支持，原生精度 |
| point_at/jet | 保原值；有理二次/样条沿用旧有限差分策略 | 支持；十种表示解析导数，有理曲线复用 NURBS 内核 |
| length/nearest_parameter | 原64段/64种子12步策略 | 同预算估计/候选，缩放范数及相对停止判断；无全局证书 |
| operations::Curve<T> | 原适配 | 支持同一采样/长度消费者，导数保 native 参数 |
| conservative_bounds | Line/Bezier | Line/Bezier；其它暂返回未知，不借用无效证书 |
| 精确编辑、偏移、交点/重合证书 | 既有有限范围 | 尚未泛型化，不提供这些方法 |
| 公共AD曲线求值/私有数学迁移 | 未归集 | 未归集，不能以 f64 或原数据适配当作 AD 完成 |

`Curve::tangent`要求该点导数有限且非零；数学结构合法不代表各点均正则。
`map_scalar`显式转换每个标量，保表示、次数、方向和 closed 元数据；新 Vec 自有，不改原曲线。
这是精度/标量映射，不是单位转换：不能将法向、参数及权重一律乘世界长度比例。映射后调用方重新校验。

Core 原 `Scalar` 新增原生 `from_f64`；`FloatScalar` 明确扩展有符号、常量、负号、余数合同及原生尾数位/EPSILON、双曲函数。
外部自定义标量实现需补齐这些能力；没有用默认 `from_f32` 桥接掩盖精度损失。
本节点原生/产品/WASM/公开发行的实际验收状态按回执登记，新增可调用方法本身不证明所有平台已验收。

当前源码以no_std+alloc组织，但依赖闭包仍启用std；关闭本包默认feature不能当成独立纯no_std平台验收。公开发行、WASM和产品消费者以节点实际证据为准。
