# rcmg-calculus：微分、积分与有终止报告的动力系统求解

更新：2026-12-03。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

本库有实际有限差分、稀疏前向一/二阶自动微分、积分、RK45 事件定位和 BDF DAE。它不是仅有旧示例中的差分/欧拉框架。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 有限差分 | `finite_difference_jacobian` / `try_finite_difference_jacobian`、Hessian 和方向导数入口带选项、实际步长及错误报告；旧标量 diff 函数仍保留。 | [源码](src/finite_difference.rs) |
| 自动微分 | `Dual64`、`SecondOrderDual64`、`SparseGradient`、`SparseHessian`，以及梯度/Jacobian/Hessian 评估；当前是稀疏前向模式。 | [源码](src/autodiff/mod.rs) |
| 数值积分 | `trapezoidal`、`simpson`、`gauss_legendre_5`、`adaptive_simpson`、`monte_carlo`。这些便捷函数不统一返回 checked 报告。 | [源码](src/integrate.rs) |
| ODE 与事件 | `solve_rk45`、`OdeOptions`、`OdeEvent`、`EventDirection`、`OdeSolution`、`OdeTermination` 和 `OdeSolveError`。 | [源码](src/ode/mod.rs) |
| DAE | `solve_bdf`、`DaeSystem`、`DaeLinearSolver` / `DenseDaeLinearSolver`、`BdfOrder` 和 `DaeSolveError`。 | [源码](src/dae/mod.rs) |

## 适用边界

- 没有当前公开反向模式 tape API；不能根据旧模块注释宣称同时完成前向/反向自动微分。
- checked 差分需要检查可表示的实际采样步长；函数评估失败与数值范围失败不能返回零导数伪装成功。
- RK45 事件的方向、二分终止和函数非有限值沿原报告/错误传递；积分或 DAE 成功与给定容差/步数预算相关，不证明任意刚性系统均可求解。

## Rust、FFI 与 Web

Rust：默认 std。源文件有 no_std 条件声明，但当前依赖含 linalg，不能据此承诺整个 no_std 闭包。FFI/Web：当前 JS 多项式示例来自 scalar，并非积分/ODE 的绑定；这些能力缺浏览器示例不等于未实现。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[差分可表示步长](tests/finite_difference_contract.rs)、[事件终止/错误](tests/ode_event_contract.rs)、[大范围高斯积分](tests/gauss_large_domain_contract.rs)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。

## 发行边界

Xor 开发树另有尚未纳入本独立发行的 Fourier/FFT 候选；候选实现与已提交发行接口分开记录，本发行不据此声明 FFT feature。
