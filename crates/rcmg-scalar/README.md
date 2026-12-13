# rcmg-scalar：标量、区间与可诊断实根隔离

更新：2026-12-03。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

本库已实现标量 traits、容差、保守区间、浮点展开式和多项式实根隔离；不是旧规划所写的空壳，也不只包含三角函数。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 标量函数 | `Scalar` 组合 `Trig`、`ExpLog`、`Root`、`Round`、`Sign` 等接口；`ApproxEq`、插值和范围映射保留。 | [源码](src/lib.rs) |
| 通用复数 | `Complex<T>`统一采用num-complex的通用数值类型；实部/虚部同量纲，支持f32/f64等标量；单独使用无需FFT，不新造相同字段的包装。 | [规范导出](src/lib.rs) |
| 统一容差 | `Tolerance`、`ToleranceError`、`Comparison` 明确长度、相对、角度和参数比较合同。 | [源码](src/tolerance.rs) |
| 区间 | `Interval64`、`IntervalError` 提供区间运算；非有限、无界和 NaN 行为按原入口处理，不能当成普通 f64 点值。 | [源码](src/interval.rs) |
| 展开式与符号 | `Expansion64`、`expansion_determinant` 为需要精确浮点符号的算法提供公共核；原Vec在增长/缩放中复用容量，保原分量次序、切片API及可增长精度，不引入另一公共数据模型。 | [源码](src/expansion.rs) |
| 实根隔离 | `Polynomial64`、`isolate_real_roots`、`isolate_expansion_roots`、`RootIsolationReport` 与 `RootIsolationTermination` 保留有界区间、预算和终止身份。 | [源码](src/polynomial/mod.rs) |
| 受认证舍入 | `round_interval_f32_with_cmp` 与 `F32RoundError` 处理区间和比较器共同约束下的 f32 舍入。 | [源码](src/round_certified.rs) |

## 适用边界

- 浮点展开式对其输入的浮点值提供精确符号基础，不是无限精度实数或无预算的大数系统。
- 根隔离报告中的深度限制/未分离区间必须由调用方处理；不能只读估计根值便宣称全部实根已经隔离。重数诊断也需按原报告解释。
- 容差包含不同量纲，不能把所有阈值统一解释为模型长度；算法不替宿主转换米/厘米。
- `Scalar`的π/τ/e已归集为`rcmg_traits::FloatConstants`的继承常量，泛型`T::PI`保留。具体类型取值须导入原Owner，旧`<T as Scalar>::PI`改为`<T as rcmg_traits::FloatConstants>::PI`；不保留第二套常量或兼容转发。自定义后端按[共享合同](../rcmg-traits/README.md)适配。

## Rust、FFI 与 Web

通用复数采用num-complex 0.4.6，默认关闭其std并启用libm，保留Scalar的no_std合同。FFT和完整变换工作区属于Calculus的可选`fft`能力；复数值本身不依赖该后端。

Rust：crate 为 `#![no_std]`，使用 alloc、libm 和 rcmg-traits，并非零依赖。FFI/Web：多项式隔离/采样以及部分几何认证通过原 JS 桥实际使用本库；不代表全部标量方法已有 JS 包装。原生测试、WASM 编译和浏览器用例分别记录。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[闭区间根反例](tests/closed_interval_roots_regression.rs)、[精确运算预算合同](tests/exact_sturm_budget_contract.rs)、[无界区间合同](tests/interval_unbounded_contract.rs)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。
