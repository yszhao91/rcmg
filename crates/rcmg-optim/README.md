# rcmg-optim

提供局部非线性优化、带诊断的最小二乘、约束与层级求解，以及可复用工作区和求解器选择策略。几何或业务层提供残差/Jacobian，本库管理迭代和数值求解。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L4-algorithms/rcmg-optim.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_optim::{LeastSquaresConfig, solve_least_squares};
let report = solve_least_squares(
    &[0.0], &LeastSquaresConfig::default(),
    |x| vec![x[0] - 3.0], |_| vec![vec![1.0]],
);
// 使用报告中的终止原因和残差判断结果，不能把函数返回等同于收敛。
let _ = report;
```

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 非线性最小二乘 | `LeastSquaresConfig/Method/Result`、`TerminationReason` | Newton、Gauss–Newton、LM、Dog-Leg、梯度下降及共同诊断 | [源码](src/least_squares/mod.rs) |
| 残差与 Jacobian | `LeastSquaresProblem`、`JacobianMatrix`、`SparseJacobian`、`RobustLoss` | 可失败回调、稀疏/稠密 Jacobian、鲁棒损失和可选 Hessian 来源 | [源码](src/least_squares/mod.rs) |
| 重复求解 | `LeastSquaresWorkspace` | 复用稀疏符号分析及实体块 Schur 计划；报告复用计数 | [源码](src/least_squares/engine.rs) |
| 约束与层级 | `ConstrainedProblem`、`VariableBounds`、`HierarchicalLeastSquaresProblem` | 约束求解、变量边界、优先级任务及各自终止报告 | [源码](src/lib.rs) |
| 小域精化与策略 | `solve_bounded_least_squares_2`、`AutomaticSolverPolicy` | 二维有界局部精化，依据问题 profile 选择现有求解器 | [源码](src/lib.rs) |
| 既有基础入口 | `BFGS`、`GradientDescent`、`NewtonMethod`、`LevenbergMarquardt` | 保留各自模型/配置；不可将同名旧接口和统一框架混为同一签名 | [源码](src/lib.rs) |

## 输入、结果与能力边界

- 残差维数、变量维数及 Jacobian/Hessian 排布须一致；成本、空间量或角度等混合残差由消费者明确尺度，库不会自动推断业务单位。
- `try_solve_least_squares*` 传播调用方求值错误；求解返回的终止原因仍须检查。达到迭代上限、数值秩不足与残差收敛不是同一状态。
- `LeastSquaresWorkspace` 是同一数值 Owner 的缓存工作区，不是第二求解器；复用必须符合矩阵结构及更新合同。
- 这里是局部求解框架，不能承诺任意初值的全局最优、所有非线性约束可行或无限条件数下稳定。原生预算/诊断存在也不代表外部回调无界工作已被限制。
- 不提供旧文档中仅规划的通用全局优化 API；领域约束结构由 Constraints/CAD 等调用方管理。

## 示例与平台

统一目录已登记[独立优化实验](https://yszhao91.github.io/rcmg/examples/showcase-optimization.html)，可以调整输入并查看原内核结果；这不覆盖本库全部求解器、策略和生产负载。现有工作区与策略仍以源码入口和库内合同为准。完整回调签名见最小二乘模块，使用示例不得替换成未实现的泛型 `Optimizer` API；原生、WASM和网页验收范围分别查目录及其证据。

默认 `std`，并依赖共同 Linalg/Calculus 数值核；没有独立 GPU 优化后端的公开承诺。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
