# rcmg-curve：曲线作者、拟合与有覆盖报告的求交

更新：2026-12-12。原生参数曲线在同一 `ParametricCurve<T = f32>` 上扩展 f64 与统一 `Curve<T>`；当前能力/限制见下表和完整合同。原 f32 Owner 迁移证据仍属此前快照，新 f64 节点的运行、WASM和公开发行按新回执分别签收，不表示全数学库或生产成熟度已完成。 / Native f64 extends the existing representation; platform and release verification remain separate.

当前实现包括 Bezier/B-spline/NURBS、圆弧/椭圆弧、渐开线、曲线标架/截面对应、拟合和带未决区域报告的求交。采样偏移存在，但不应描述成已完成任意精确偏置和拓扑修复。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 作者与求值 | `QuadraticBezier`、`CubicBezier`、`BSpline`、`NurbsCurve<T>`、`CircleArc`、`EllipseArc`、`Involute`；公共 `spline_basis` 复用原基函数。 | [源码](src/lib.rs) |
| 通用曲线接口 | `operations::Curve` 提供原生参数域、求值、导数及可选保守界；采样、长度、投影入口复用它。 | [源码](src/operations/curve.rs) |
| 共享控制与微分数据 | `CurveControl`为七种原控制选择语义，`CurveJet<T = f32>`按值保存同一原生参数处的原XYZ位置/前两阶导数；可承载f32/f64及非Copy的Dual，不含求解状态或作者ID。 | [选择器](src/control.rs) · [Jet](src/jet.rs) |
| 局部样条与AD基函数 | `knot_span`借用节点比较并可显式提升f32节点；原`basis_accumulation`以Clone和标准加法支持可微标量，共用一份局部递推。低层策略入口，须先验证节点布局；不是完整曲线AD API。 | [同一内核](src/spline_basis.rs) · [Jacobian/Hessian与预算测试](tests/ad_spline_basis.rs) |
| 原生曲线共同数据 | `ParametricCurve<T = f32>`归集十种表示；同一求值/解析Jet/控制点/固定弧长及Curve接口支持f32/f64和Calculus非Copy AD。精确切分/截取现由同一FloatScalar实现支持f32/f64；三次Bezier偏移亦共用f32/f64及预算/取消；旧交点证书仍f32，CAD双精度作者开放。数学合法域与CAD准入分离。 | [完整合同](PARAMETRIC_CONTRACT.md) · [源码](src/parametric/mod.rs) |
| 冻结样条投影 | `nurbs::FrozenNurbsView`借用原节点/权重并校验布局；同一NURBS核每次只读取活动的degree+1个控制点，失败/取消、逻辑预算明确返回，不复制整份控制网。 | [借用合同](src/nurbs/projection.rs) · [解析与活动集测试](tests/shared_ad_spline.rs) |
| 拟合 | `fit_interpolation`、`fit_bezier_least_squares`、`fit_approximation` 返回 `Result<FitResult<T>,FitError<T>>`；保请求次数、真实 RMS 和最大样本残差。 | [源码](src/fitting.rs) |
| 求交覆盖 | `curve_curve_intersection_with_options` 返回 `CurveIntersectionReport`，区分残差通过的交点与 `UnresolvedCurveRegion`；保原生参数和世界容差单位。 | [源码](src/intersection/types.rs) |
| 标架与截面 | `rotation_minimizing_frames`、闭截面的重采样/对齐/对应、`ClosedSectionOptions` 和错误报告。 | [源码](src/frame.rs) |
| 折线站位 | `PolylinePath<'a, T = f64>`复用`XYZ<T>`/`FloatScalar`；支持自有/借用点列、累计米距离、源段参数/切向、裁剪与等弧长采样。 | [数据](src/polyline/types.rs) · [算法](src/polyline/sample.rs) |
| 偏移与圆角 | `sample_offset_curve`共用恒距/变距、参考方向和Uniform/Adaptive策略，返回Result及累计预算回执。开放折线圆角使用`fillet_polyline`。 | [采样合同](src/offset/types.rs) · [唯一采样体](src/offset/sampling.rs) · [圆角](src/fillet/polyline.rs) |
| 直边笔划构造 | `offset::stroke::{stroke_pieces, stroke_pieces_with}`；原生f64、Miter/Bevel/Square/Round连接及Butt/Square/Round端帽，连续有向轮廓含逐边原边/角/帽来源。净材料裁剪归Topo。 | [合同](src/offset/stroke/types.rs) · [构造](src/offset/stroke/build.rs) |

### 可编辑三次偏移 / Editable cubic offset

`let result = curve.offset_2d(distance_m, tolerance_m)?;`直接得到同一Owner生成的
`CurveOffsetApproximation<T>`。每段是三次Bezier，`parameter_ranges`保来源native区间，
`maximum_error`是实测样点误差，`evaluations`是累计Jet数。更细预算与取消用
`offset_2d_with(distance, CubicOffsetOptions::new(tolerance), control)`，错误不再被Option丢弃。
这是沿Z×切向的有符号偏移，不等同净材料重建或连续证书；完整合法域见原合同。

*Editable cubic offsets and polyline samples are separate results. They share the
original direction/error owners and native precision; neither claims material cleanup
or continuous certification merely from passing samples.*

### 原生f64切分 / Native f64 split

```rust
use rcmg_core::XYZ;
use rcmg_curve::{ParametricCurve, CurveEditError};
fn main() -> Result<(), CurveEditError> {
    let curve = ParametricCurve::<f64>::Line {
        start: XYZ::new(16_777_216.0, 0.0, 0.0),
        end: XYZ::new(16_777_216.125, 0.25, 0.0),
    };
    let (left, right) = curve.split_at(0.25)?;
    assert_eq!(left.point_at(1.0), right.point_at(0.0));
    assert_eq!(left.point_at(1.0).x, 16_777_216.03125);
    let middle = curve.segment_between(0.25, 0.75)?;
    assert_eq!(middle.point_at(0.0), left.point_at(1.0));
    Ok(())
}
```

曲线点m；Line参数无量纲。B样条截取保原生节点域，圆/椭圆分割用两参数选择互补支路。
结果拥有自己的控制数据，来源未改变。精确表示的切分仍有浮点舍入，样本一致不等于全域证书。

*Input coordinates are meters; Line parameters are dimensionless. The same original
Curve owner handles f32/f64. New pieces own their data and leave the source unchanged.*

### 开放折线圆角 API 迁移

旧`fillet_offset`及`offset::fillet_offset_checked`已由同一Owner的`fillet_polyline`替代；
原`OffsetCurve`只取其`points`即可，不再为圆角包装无关的参数或自交标记。
调用改为`fillet_polyline(&curve.points, radius, chord_tolerance, max_output_points)?`。
原恒半径切圆与圆弧采样正文保留，f32/f64按原精度运算；错误实现标准`core::error::Error`。
总点预算包括首尾端点、直行顶点和所有圆弧采样点，不是每个转角各自重置预算。
空输入在合法参数下返回`Ok(empty)`，失败始终为`Err`，不会再被吞成空数组。
这不是实体滚边、闭合材料域偏移或自交修复，首尾不会隐式接合。

*Migration: replace both old fillet-offset entry points with
`fillet_polyline(&curve.points, radius, chord_tolerance, total_point_limit)?`.
It borrows the existing XYZ slice, preserves endpoints and native scalar precision,
and returns explicit errors. Empty valid input is distinct from failure; the limit
applies to the entire output, not each corner.*

### 采样偏移 API 迁移

`operations::offset_curve`与`offset_curve_2d/3d/variable`统一改用`sample_offset_curve`，
传入原`Curve<T>`、距离回调、`OffsetDirection`、`OffsetOptions`和取消回调。
方向为`CrossTangent(normal)`或`ProjectedReference(reference)`；正值不是一律“向外”。
`Uniform { points }`保固定点数（至少2），`Adaptive`声明弦差、种子段与最大深度。
距离回调须同参同值；探测顺序不是参数递增，FnMut可用于计数或缓存。
所有面板共用总输出/求值预算；不可细分、超差、非有限、方向未定义及取消均返回错误。
零偏移不要求该点正则切向；原作者只借用，f64不经f32采样参数。

结果仍是原`OffsetCurve`的points/parameters，新增evaluations及可选max_sampled_deviation。
删除未经认证的has_self_intersection布尔值。旧`trim_self_intersections`只跳过顶点，已退役；
对于**作者明确闭合的共面环**，直接使用Topo原`project_polygon_contours`、`normalize_polygons`
和`restore_polygon_boundaries`，保留真实交点、全部区域/孔及逐边来源。开放点列仍保持开放，
不能为了裁剪随意补环。任意空间曲线的净材料修复不是此API承诺。

*Migration: use one `sample_offset_curve` API with the original curve, a distance law,
an explicit direction/sampling policy, cumulative budgets and cancellation. Errors never
become empty success. Uniform sampling carries no error estimate; adaptive quarter-point
checks are not a continuous error certificate. For authored closed planar material contours,
use the existing Topo normalization API instead of the retired vertex-skipping heuristic.*

## 适用边界

- `CircleArc<T>/EllipseArc<T>`的圆心、半径/长短半轴使用m，起止角使用rad；`evaluate(t)`的归一化t无量纲，法向为无量纲方向。完整周期使用共享`T::TAU`，f64不再经f32周期常量；不新增曲线模型，也不把闭合回归当作一般曲线偏移或退化输入认证。
- NurbsCurve 构造有断言前置，不是对任意非法作者数据均返回 Result 的解析器；节点、次数、权重和原生域必须按原接口满足。
- 拟合 error 是 RMS，max_error 是输入采样参数处最大距离，均不是连续 Hausdorff 界。当前生成多项式曲线，weights 为 None。不能吞掉线性求解失败或未达容差。
- 求交报告完整只指参数搜索区域在给定几何容差内被排除或覆盖，不是互异根数、接触重数或重合区间拓扑的完整认证；unresolved 非空不能解释为无交点。
- 曲线偏移输出为采样折线；旧自交检查/裁剪按 XY 投影扫描，不能证明一般 3D、自接触、嵌套环或共线重叠拓扑已正确处理。
- `stroke`不同于上述旧采样偏移：输入`XY<f64>`折线与正半宽m，生成的有向轮廓不是净材料。每次生成有输入/顶点/工作预算与取消；连续重复点忽略但保原索引，无非零段的路径为空。圆角按m弦高离散，尖角超限采用Square截角；不是解析BRep或完整曲线偏移。按Positive绕数裁剪后才是净材料，最终外扩/内缩/笔划统一调用`rcmg_topo::polygon`。成熟构造来源及许可见[NOTICE](NOTICE)。
- 采样offset保留原生f32/f64参数与方向；均匀采样没有误差估计，自适应以半请求误差作四分样点通过阈值、报告实测弦差，不是连续误差证书或净材料边界。
- 路径不改变拓扑作者，不自动闭合或焊点；内部拐角通过`PolylineVertexSide`选择入段/出段，终点取入段。样本段索引只属于原路径快照，坐标/长度/间距使用m，重复段拒绝。闭截面及两处CAD路径阵列已消费同一内核；WASM、产品进程与性能须按各自证据核验，不能由归集源码推断整个Path能力完成。

## 原生双精度与公共 Curve / Native f64 and shared Curve

```rust
use rcmg_core::XYZ;
use rcmg_curve::{Curve, ParametricCurve, sample_curve};
let curve = ParametricCurve::<f64>::Line {
    start: XYZ::new(16_777_216.0, 0.0, 0.0),
    end: XYZ::new(16_777_216.125, 0.25, 0.0),
};
assert!(curve.is_valid());
assert_eq!(Curve::derivative(&curve, 0.5), XYZ::new(0.125, 0.25, 0.0));
assert_eq!(sample_curve(&curve, 3)[1].x, 16_777_216.0625);
```

[十种原生曲线交互示例 / Ten native curves](https://yszhao91.github.io/rcmg/labs.html#showcase-parametric-native)
显示同一原类型的f64求值、原生域导数和显式窄化f32后的差异；可改曲线族、原点、尺寸、采样位置、权重并按种子重放。
该链接以实际部署状态为准；数值/平台签收仍查示例目录，不把窄化对比当作正确性证明。
See the [full contract](PARAMETRIC_CONTRACT.md) for native domains, units, legacy f32 policy and methods not yet available for f64/AD.

## 路径站位的泛型使用

```rust
use rcmg_core::XYZ;
use rcmg_curve::{PolylinePath, PolylinePathLimits};
let points = [XYZ::new(0_f64, 0., 0.), XYZ::new(3., 0., 0.), XYZ::new(3., 4., 0.)];
let path = PolylinePath::new(&points, 0., PolylinePathLimits::default())?;
let point = path.sample(5.)?;
assert_eq!(point.position_m, XYZ::new(3., 2., 0.));
# Ok::<(), rcmg_curve::PolylinePathError>(())
```

同一实现支持`XYZ<f32>`与`XYZ<f64>`，默认标量为f64；不新增宿主专用坐标包装。`new`复制点列、`from_owned`接管Vec、`borrowed`借用不可变点列；构建O(n)、查询O(log n)、裁剪O(log n+k)、按段数均分O(n+k)。自有路径常驻约4n个标量，借用仅额外n个累计距离。最大间距采样还核对实际舍入后的相邻站位差，必要时在输出预算内继续细分，不保证最少样本数。它是浮点接口；无法表示的源段长度与无法区分的输出样本分别报告，不宣称认证弧长或连续曲线误差界。

## Rust、FFI 与 Web

### 0.1源码API迁移：直接使用Curve数据Owner

`CurveControl`及`CurveJet`从CAD归集到`rcmg_curve::{CurveControl, CurveJet}`；CAD约束入口不再兼容导出。既有默认`CurveJet`仍是三个`XYZ<f32>`，显式`CurveJet<f64>`使用原生双精度。位置使用m，导数的参数单位由原曲线声明；单位切向不是一阶导数。具体选择器在某表示不存在或控制索引越界时，原曲线接口返回`None`。

原`ParametricCurve`及其编辑/交点/偏移结果从CAD归入`rcmg_curve`，旧CAD数据导出撤销；CAD保留`CurveSolverState`优化布局与准入，Topo拥有原trait实现。原类型已支持f32/f64基础计算；f64编辑/偏移/证书、完整AD曲线数学仍开放，不能把CAD原f32作者状态当成整个数学类型的精度限制。详见[原生曲线合同](PARAMETRIC_CONTRACT.md)。已有精度案例用`NurbsCurve<T>`组成同一Jet并以独立二次多项式核对；数据叶节点的四预设与各次Owner迁移须分别验收。

Rust：crate 自身为 no_std+alloc，但依赖闭包需另核，不能由根属性推断全部可无 std。FFI/Web：sampleBezier3 复用 f64 NURBS 求值仅覆盖四控制点三次 Bezier；不是通用 NURBS 作者、拟合或求交 JS API。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

本次折线站位的原生解析专项、两份原生/WASM同源预设及源码/制品摘要见[路径验收附件](../../docs/examples/evidence/path-stationing-20261204.json)；浏览器、线上发布及性能未验。

[节点/权重尺度](tests/spline_numeric_contract.rs)、[拟合真实残差](tests/fitting_contract.rs)、[求交覆盖合同](tests/intersection_checked_contract.rs)、[保守界合同](tests/intersection_bounding_contract.rs)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。

原十种f32参数曲线Owner迁移的独立编译、实际WASM、Chrome及复制程序验收见[本节点公开证据](../../docs/examples/evidence/parametric-owner-20261206.json)。该证据限定此前提交与有限输入；本轮原生f64/统一Curve适配不继承旧快照的平台验收，AD与连续误差证明仍开放。

## 折线转角加权位移 / Turn-weighted polyline displacement

`displace_polyline_turns(&PolylinePath, base_distance, turn_gain, direction, max_output_points, control)`
直接借用原生f32/f64路径。距离为 `base_distance*(1+turn_gain*||t_out-t_in||)`；
转角量无量纲，**不是连续曲率**。首点重复才闭合，开放端点使用单侧切向。
保原顶点序号和闭合端点，不净化相交、合并或产生材料域。非零位移遇自返尖点/未定义
方向明确拒绝，零距离保原坐标；输出预算/取消/不可表示的位移也明确返回。

The original checked PolylinePath is borrowed without introducing another author model.
Turn weighting is dimensionless, open endpoints are one-sided and closure is explicit.
This is vertex displacement rather than a cleaned equidistant contour or continuous-curvature offset.

### 区间证书 / Interval certificates

`curve.coincident_interval(&other, native_a, native_b, tolerance_m)` 和
`curve.planar_interval_is_degenerate(native_a, tolerance_m)` 沿原类型支持 f32/f64。
`Some(true)` 与 `None`（未认证）不同；XY 退化不是三维长度为零。重合只认证原表示/
精确反向参数对应，舍入后的世界点相同不构成证明。[完整合法域](PARAMETRIC_CONTRACT.md#完整区间证书--full-interval-certificates)。

*Native ranges and meter tolerances are explicit. Unknown is not false; rounded
endpoint equality is not identity. Full-interval bounds are not sampled tests.*

### 曲线与平面 / Curve–plane search

```rust
use rcmg_core::XYZ;
use rcmg_curve::{ParametricCurve,curve_plane_intersection,CurveIntersectionError};
use rcmg_geometry::Plane;
fn main()->Result<(),CurveIntersectionError>{
    let curve=ParametricCurve::<f64>::Line{start:XYZ::new(0.,-1.,0.),end:XYZ::new(1.,1.,0.)};
    let report=curve_plane_intersection(&curve,&Plane::xz(),1e-6)?;
    assert!(report.is_complete_within_tolerance());
    assert_eq!(report.intersections.len(),1);
    Ok(())
}
```

原 `Plane<T>` 数据与 `Curve<T>` 直接消费，不建立第二平面类型。坐标/几何容差为 m；
参数阈值沿曲线 native 域。返回同一 `CurveIntersectionReport<T,1>`；曲线对默认域数2。
未知域在 `region.ranges` 内，预算耗尽不是无交。点是平面残差复验的候选；完整只表示
空间容差覆盖，不认证互异根数、相切阶数或重合区间拓扑。

*The plane API now returns a checked shared report instead of a failure-ambiguous Vec.
Conservative whole-interval bounds control exclusion. Same-side endpoints do not prove
separation. Unknown native ranges remain explicit. This is tolerance coverage, not a
certificate of multiplicity or overlap topology; native f32/f64 share the same kernel.*

### 原生周期参数 / Periodic native parameters

已在半开域内的参数直接保留；不让大跨度余数运算提前回绕。真正的周期终点仍回起点。
B-Spline同一 `ParametricCurve<T>` 现在可给原正权NURBS完整界，含显式闭端点；
不需要另建NurbsCurve或业务包装才能供通用求交消费。其它表示/超预算仍保持未知。
[合法域与精度](PARAMETRIC_CONTRACT.md#原生域保真与b-spline界--native-domain-and-spline-bounds)。

*Native values inside a periodic domain are no longer rewritten by remainder rounding.
The existing B-Spline data type now reuses certified positive-weight NURBS bounds;
endpoint mapping and interval-capacity limits remain explicit.*


## 保解析类型的XY偏移

原 `ParametricCurve<T>::offset_analytic_2d(distance)` 对Line/Circle/CircularArc返回同一表示，
f32/f64同一正文、长度m、正值沿Z×T左侧。Line可保斜空间段原Z，圆/弧要求平行XY；
其它表示返回原OffsetError新增的UnsupportedRepresentation，不暗中变为折线/拟合曲线。
圆半径消失/越界、无方向、非有限/数值分辨率明确失败；零距离是同一表示的合法恒等。
`offset_distance_2d(point)`对Line用无限支持线、圆弧用支持圆；其它表示只在既有最近参数候选处投影，
不是一般非凸曲线的全局最近证明。源数据不变，原生域/normal/clockwise保留。
该接口与 `offset_2d` 的Bezier逼近、sample_offset_curve的采样折线、Topo材料offset职责不同。
Xor只作原图元/身份转换及原圆弧“正值向外”的命令符号适配，已去除宿主私有范数/固定世界阈值。
本轮最终原生/真实CAD历史、WASM和独立网页验收进行中；接口存在不等于Release完成。


## 二维求交的质量与精度

原f32二维`intersections_with`现在返回共同检查报告，见[参数合同](PARAMETRIC_CONTRACT.md#原二维曲线对的覆盖报告)。
[线段关系](https://yszhao91.github.io/rcmg/examples/showcase-planar-line-query.html)与
[Bezier候选](https://yszhao91.github.io/rcmg/examples/showcase-planar-bezier-query.html)分开演示。
原生f64三维共同Curve查询仍使用`curve_curve_intersection_with_options`，不把二维投影冒充空间求交。
原二维pair已在公开98684aa有限签收；无界线、完整正式绑定及注册包门继续原计划。


## 自交报告与独立示例

原f32 `self_intersections`改用共同Result/Report；正容差不抬高，原XY投影、双参数与未确认范围保留。
只在XY单射证据成立时签完整空结果，不把Z单调或采样无交冒充证明。默认Topo策略也保未知。
独立[自交示例](https://yszhao91.github.io/rcmg/examples/showcase-planar-self-query.html)展示回折、单调、
空候选、不同Z、微小尺度与首尾闭合，可编辑控制点、尺度、方向与种子。
自交已在公开527bef9有限签收；下述隐式线本地节点单独验收，不复用旧CI作为新实现证据。


## 隐式线与无界域 / Implicit lines and unbounded domains

`intersections_with_line`现返回`Result<CurveIntersectionReport<f32,1>, _>`，原曲线域
是唯一有限轴；查询线域直接使用Geometry的`LineParameterDomain`（Segment/Ray/Infinite）。
输入是原两点的Line，不提前在f32作差。精确线性关系及舍入误差检查归Geometry，
原二维pair和本入口共用结果投影；删除旧`CurveIntersection`重复公共结果。
完整连续重叠可有无界边界，不能用空点集或伪造[0,1]表达。非线性候选复用原曲线—
平面搜索，原生参数/周期身份保留，完整曲线未知区间不因未命中而删除。
本节点本地通过，公开固定源另验；不是全根认证、完整CAD或正式Release。

*Implicit-line queries now use the checked shared report and Geometry-owned native
linear domains. Exact linear sets preserve unbounded overlap. Nonlinear candidates
retain unresolved native coverage, rather than treating an empty candidate list as
proof of separation. The original finite-pair path shares the same checked projection.
The duplicate public `CurveIntersection` result has been removed.*
