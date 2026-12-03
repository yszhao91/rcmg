# rcmg-curve：曲线作者、拟合与有覆盖报告的求交

更新：2026-12-03。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

当前实现包括 Bezier/B-spline/NURBS、圆弧/椭圆弧、渐开线、曲线标架/截面对应、拟合和带未决区域报告的求交。采样偏移存在，但不应描述成已完成任意精确偏置和拓扑修复。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 作者与求值 | `QuadraticBezier`、`CubicBezier`、`BSpline`、`NurbsCurve<T>`、`CircleArc`、`EllipseArc`、`Involute`；公共 `spline_basis` 复用原基函数。 | [源码](src/lib.rs) |
| 通用曲线接口 | `operations::Curve` 提供原生参数域、求值、导数及可选保守界；采样、长度、投影入口复用它。 | [源码](src/operations/curve.rs) |
| 拟合 | `fit_interpolation`、`fit_bezier_least_squares`、`fit_approximation` 返回 `Result<FitResult<T>,FitError<T>>`；保请求次数、真实 RMS 和最大样本残差。 | [源码](src/fitting.rs) |
| 求交覆盖 | `curve_curve_intersection_with_options` 返回 `CurveIntersectionReport`，区分残差通过的交点与 `UnresolvedCurveRegion`；保原生参数和世界容差单位。 | [源码](src/intersection/types.rs) |
| 标架与截面 | `rotation_minimizing_frames`、闭截面的重采样/对齐/对应、`ClosedSectionOptions` 和错误报告。 | [源码](src/frame.rs) |
| 偏移与圆角 | `offset_curve_2d/3d`、变距偏移返回采样点/参数；`fillet_offset_checked` 为单独的 checked 圆角入口。 | [源码](src/offset.rs) |

## 适用边界

- NurbsCurve 构造有断言前置，不是对任意非法作者数据均返回 Result 的解析器；节点、次数、权重和原生域必须按原接口满足。
- 拟合 error 是 RMS，max_error 是输入采样参数处最大距离，均不是连续 Hausdorff 界。当前生成多项式曲线，weights 为 None。不能吞掉线性求解失败或未达容差。
- 求交报告完整只指参数搜索区域在给定几何容差内被排除或覆盖，不是互异根数、接触重数或重合区间拓扑的完整认证；unresolved 非空不能解释为无交点。
- 曲线偏移输出为采样折线；旧自交检查/裁剪按 XY 投影扫描，不能证明一般 3D、自接触、嵌套环或共线重叠拓扑已正确处理。
- 旧 operations::offset_curve 假定 XY 平面法向，不能与更明确的 offset 模块入口混称精确空间偏置。

## Rust、FFI 与 Web

Rust：crate 自身为 no_std+alloc，但依赖闭包需另核，不能由根属性推断全部可无 std。FFI/Web：sampleBezier3 复用 f64 NURBS 求值仅覆盖四控制点三次 Bezier；不是通用 NURBS 作者、拟合或求交 JS API。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[节点/权重尺度](tests/spline_numeric_contract.rs)、[拟合真实残差](tests/fitting_contract.rs)、[求交覆盖合同](tests/intersection_checked_contract.rs)、[保守界合同](tests/intersection_bounding_contract.rs)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。
