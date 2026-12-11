# rcmg-calculus：微分、积分与有终止报告的动力系统求解

更新：2026-12-12。以下是当前源码入口与合同核对，不是全库完成率。

本库有实际有限差分、稀疏前向一/二阶自动微分、积分、RK45 事件定位和 BDF DAE。它不是仅有旧示例中的差分/欧拉框架。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 有限差分 | `finite_difference_jacobian` / `try_finite_difference_jacobian`、Hessian 和方向导数入口带选项、实际步长及错误报告；旧标量 diff 函数仍保留。 | [源码](src/finite_difference.rs) |
| 自动微分 | `Dual64`、`SecondOrderDual64`、`SparseGradient`、`SparseHessian`，以及梯度/Jacobian/Hessian 评估；当前是稀疏前向模式。 | [源码](src/autodiff/mod.rs) |
| 数值积分 | `trapezoidal`、`simpson`、`gauss_legendre_5`、`adaptive_simpson`、`monte_carlo`。固定规则与采样积分返回Result，自适应高级入口另含误差/终止报告。 | [源码](src/integrate.rs) |
| ODE 与事件 | `solve_rk45`、`OdeOptions`、`OdeEvent`、`EventDirection`、`OdeSolution`、`OdeTermination` 和 `OdeSolveError`。 | [源码](src/ode/mod.rs) |
| DAE | `solve_bdf`、`DaeSystem`、`DaeLinearSolver` / `DenseDaeLinearSolver`、`BdfOrder` 和 `DaeSolveError`。 | [源码](src/dae/mod.rs) |
| 可选复数 FFT | `fft` feature 下的 `FourierPlan<f32/f64>`、`FourierScalar`、`FourierBudget`与RCMG自有`FftDirection`；复数统一采用Scalar的`Complex<T>`，不泄漏后端trait。计划及scratch复用、借用输入、正逆不归一化。计算委托RustFFT。 | [源码](src/fourier.rs) |

## 适用边界

- FFT只接受f32/f64。正向负指数、逆向正指数，往返需除N；非有限值遵循IEEE传播。构造时核对切片布局可表示性，长度不符时不修改输入。预算为元素数，只约束N与常驻scratch，不是第三方planner整体内存上限。
- `rcmg-scalar::Complex<T>`是无FFT依赖的规范数据；`fourier::Complex`直接再导出同一类型，无复制/转换。根SDK通过`fft` feature公开`numerics::calculus::fourier`。

- 没有当前公开反向模式 tape API；不能根据旧模块注释宣称同时完成前向/反向自动微分。
- checked 差分需要检查可表示的实际采样步长；函数评估失败与数值范围失败不能返回零导数伪装成功。
- RK45 事件的方向、二分终止和函数非有限值沿原报告/错误传递；积分或 DAE 成功与给定容差/步数预算相关，不证明任意刚性系统均可求解。

## Rust、FFI 与 Web

Rust：默认 std。源文件有 no_std 条件声明，但当前依赖含 linalg，不能据此承诺整个 no_std 闭包。FFI/Web：正式JS绑定与Showcase JSON接口分别登记。积分、自适应/采样积分及曲线AD已有实际WASM示例；ODE/DAE与FFT尚无专用浏览器示例，不能因此低估其Rust实现，也不能把Showcase当成完整正式SDK。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[差分可表示步长](tests/finite_difference_contract.rs)、[事件终止/错误](tests/ode_event_contract.rs)、[大范围高斯积分](tests/gauss_large_domain_contract.rs)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。

## 共同标量与固定求积 / Shared scalar and fixed quadrature

`DifferentiableScalar` 的唯一公开Owner为 `rcmg-traits`，Calculus只拥有Dual、稀疏梯度/Hessian和求值调度。
`integrate_fixed_with` 的同一正文现可接受这些AD标量，保留活动上下限的一、二阶导数；
两个端点当前数值相同并不意味其边界梯度相同。真正相同的活动端点仍返回零且不调用函数。
普通f32/f64的规则、求值预算及范围错误不变；梯度存储成本另计，有限当前值不是导数精度证明。

*The same fixed-rule kernel accepts primitive and forward-AD scalars and retains
moving-boundary derivatives. Equal primal bounds are not necessarily the same variable.
Budget/callback errors remain explicit; there is no quadrature error certificate or
all-range floating-point derivative guarantee.*

## FFT 使用与边界 / Optional FFT

在 `rcmg-calculus` 依赖中开启 `features = ["fft"]`：

```rust
use rcmg_calculus::fourier::{Complex, FftDirection, FourierBudget, FourierError, FourierPlan};
fn main() -> Result<(), FourierError> {
    let mut samples = vec![Complex::new(1.0_f64, 0.0); 16];
    let mut plan = FourierPlan::new(16, FftDirection::Forward, FourierBudget::default())?;
    plan.process(&mut samples)?;
    Ok(())
}
```

2026-12-04 已执行3项独立 DFT/脉冲/预算合同测试、严格 Clippy 和 wasm32 编译。预算限制变换长度与 scratch 元素数，不承诺 RustFFT 内部 planner 的总分配预算；非有限输入按 IEEE 传播。逆变换后须自行除以 N。当前是 Rust/WASM 编译接口，尚无 FFT 专用 JavaScript 绑定或可视化示例。

Enable the `fft` feature on `rcmg-calculus`. Plans reuse scratch storage and borrow the caller's f32/f64 samples. Both directions are unnormalized; divide a round trip by N. Native contract tests and wasm32 compilation are verified, while a dedicated JS binding and visual FFT example remain open.

## 固定规则积分的明确结果 / Checked fixed quadrature

原 `trapezoidal/simpson/gauss_legendre_5` 保留原规则，现返回 `Result<f64, IntegrationError<Infallible>>`。
零分区、奇数Simpson、非有限边界/函数、求值预算或不可表示的中间数值不再返回NaN/Inf或panic。
零域不调用函数，逆向参数保留积分符号；既有大域和subnormal合同保留。
`integrate_fixed_with` 借用可失败回调，原生f32/f64、`FixedRule`及累计求值预算；
回调取消/错误保留原E。固定规则没有误差估计，不以误差0冒充误差证书。
O(分区数)时间/O(1)工作区，归约复用Core；并不保证所有有限函数值的加权中间量均可表示。
Monte Carlo现在消费外部样本，原隐式LCG和Stats重复积分已移除；本项仍不认定整个积分/Stats API已成熟。

```rust
use rcmg_calculus::{FixedRule, integrate_fixed_with};
let value = integrate_fixed_with(
    |x: f64| Ok::<_, core::convert::Infallible>(x*x),
    0., 1., FixedRule::Simpson { intervals: 32 }, 33,
).expect("valid interval and callback");
assert!((value-1./3.).abs()<1e-12);
```

Fixed rules now return errors instead of non-finite success values or panics. Callback errors,
including caller cancellation, retain their original type. A successful fixed rule provides no
error estimate. Native precision, real consumer adaptation and Web demos are verified separately.
[参考SciPy 1.18 fixed_quad](https://docs.scipy.org/doc/scipy/reference/generated/scipy.integrate.fixed_quad.html)
的固定规则/无误差估计区分；沿用RCMG原公式/五点表，没有复制SciPy实现或新增运行时依赖。


## 外部样本积分 / Supplied-sample integration

`monte_carlo(f,a,b,&samples)`不再接收隐藏固定种子的样本数量；高级
`monte_carlo_with`还接收可失败回调和有限预算。原`Stats::MonteCarlo::integrate`迁移至此；
积分唯一Owner仍是Calculus，Stats只产生样本或执行本域统计估计。f32/f64不先缩窄，
样本借用且不改写，空集、非有限/越界样本、预算和回调错误明确拒绝；零域不求值，保有向域符号。
样本按a+u×(b-a)映射；反转区间会改变同一u对应的位置，有限非对称样本不保证结果恰好取负。
Core在线均值单遍/O(1)，避免极大常量先求和或逐项除n的中间溢出；
仍有浮点舍入/抵消，非精确平均/超累加器。检出的非有限中间量，以及非零浮点均值在域缩放时下溢为0，会明确失败；不认证均值自身舍入所丢的小量。

```rust
let samples=[0.1_f64,0.3,0.5,0.7,0.9];
let value=rcmg_calculus::monte_carlo(|x| x*x,0.,1.,&samples).unwrap();
assert!((value-0.33).abs()<1e-14);
```

The integral consumes caller-supplied unit samples; it does not own a random generator.
Uniform independent sampling is the caller's statistical assumption. Deterministic Sobol inputs
can demonstrate the estimate but provide no automatic confidence interval, independence or error certificate.
Native and WASM examples are consumers of this same kernel, not the formal whole-library JS SDK.
[PBRT第四版§2.1](https://pbr-book.org/4ed/Monte_Carlo_Integration/Monte_Carlo_Basics)
区分样本假设、估计和方差；本节点未复制其源码或新增随机数依赖。


## 方向角微分 / Angle differentiation

`Dual64::atan2(y,x)`与`SecondOrderDual64::atan2(y,x)`保原函数的值/象限，在原AD操作数及稀疏导数上作共同正尺度归一化，避免直接坐标平方/四次方造成可表示导数被误算为零或非有限。内部消费已有梯度/Hessian Vec逐项除数，复用分配，不先构造可能溢出的倒数。checked求值对零点或不可表示导数继续显式拒绝。

```rust
use rcmg_calculus::{SecondOrderDual64, evaluate_value_jacobian_hessians};
let result = evaluate_value_jacobian_hessians(&[1.0, 1.0], |p| {
    let scale = SecondOrderDual64::constant(1e200);
    vec![(p[0].clone() * scale.clone()).atan2(p[1].clone() * scale)]
}).expect("valid representable angle derivatives");
let gradient = result.jacobian.to_dense().unwrap();
assert!((gradient[(0, 0)] - 0.5).abs() < 1e-14);
```

The same forward AD owners preserve representable angle gradients and composed Hessians across the tested scales. Derivatives with respect to dimensionless parameters differ in units from derivatives with respect to world coordinates. Undefined origins, branch differentiability and arbitrary-expression/all-range certification are not silently accepted.

原生解析合同见[atan2范围测试](tests/atan2_range_contract.rs)；独立[可调尺度演示](https://yszhao91.github.io/rcmg/examples/showcase-atan2-differentiation.html)的原生、WASM与公开状态按示例目录分别验收。只引用CppAD stable-2025的数学合同/测试方向，不复制第三方正文或新增运行时依赖。
