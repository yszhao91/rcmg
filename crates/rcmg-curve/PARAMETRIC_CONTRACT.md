# 原生参数曲线数据与计算合同

`rcmg_curve::ParametricCurve` 是原 CAD 十种曲线的唯一数据 Owner。当前本体及其数学方法使用 **f32**；`CurveJet<f64>`、`NurbsCurve<f64>`等既有接口支持双精度，不能据此宣称此枚举及 CAD 求解已经支持 f64。本片原地迁移后继续扩展原类型，不另建宿主同义模型。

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
- `length`是原64段Simpson估计；`nearest_parameter`是64种子及最多12步Newton候选。均无一般误差/全局最近点证明。
- 精确切分/截段先拒绝非法结构。圆/椭圆闭合分段要求两个参数，闭合B-Spline仍显式不支持。负权有理二次求值合法，但当前正权样条编辑结果不能承载一般负权，编辑返回`UnsupportedSignedWeights`；不得夹成正权后宣称精确。
- 交点与自交入口返回原二维候选及双方native参数；保原采样、阈值与精化，不是完整求交覆盖报告，也不认证一般空间曲线的交点。
- `coincident_interval`及`planar_interval_is_degenerate`复用原精确/区间核；`None`是未认证，不能变成无交或非退化。
- `offset_2d`返回三次Bezier分段及四分样点实测最大误差（m），不是连续误差证明。16层预算耗尽仍超差或参数不能继续二分时返回`None`；失败时不发布部分分段。原偏移族、尺度/拐角和自交材料重建仍各有未完成合同。

输入须先通过`is_valid()`再进入`domain/point_at/jet`等热路径；布局错误可能越界。结构合法也不保证所有极端值计算无溢出、数值条件良好或满足特定算法的正则性。原f32求值/投影/编辑仍含旧数值阈值，全面尺度及原生f64数学实现继续开发，不以本片Owner搬迁关闭这些问题。

CAD的`CurveSolverState`保留原优化变量顺序、固定法向/方向/权重及求解准入；Xor缓存键显式消费该策略，曲线数据直接依赖本库。Topo拥有`PlanarArrangementCurve for ParametricCurve`实现，只投影XY并消费本库证书；本库不依赖CAD或Topo。

原CAD策略中1e-6并非统一量纲：线长/半径/轴长为m，轴叉积范数为m²，normal/权重阈值无量纲，原生参数跨度按各自参数单位。该策略为旧消费者保行为，不是供所有数学情景复用的统一精度策略；其尺度一致性仍需后继修订。原两曲线交点结果保双方必有的参数和切向标记；现有一般`IntersectionPoint<T>`允许平面求交缺失第二参数并含Overlap分类，两者的合法状态不同，本片未将它们强制混用。

`ParametricCurve`当前尚未实现既有`operations::Curve<T>`通用trait。完成本片原f32数据/数学Owner归集后，原地泛型化、通用能力适配及私有AD复用继续按依赖顺序验收；源目录统一不能代替这些接口已接通的证据。

当前源码以no_std+alloc组织，但依赖闭包仍启用std；关闭本包默认feature不能当成独立纯no_std平台验收。公开发行、WASM和产品消费者以节点实际证据为准。
