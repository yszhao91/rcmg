# rcmg-linalg：稠密、稀疏线性代数与诊断

更新：2026-12-03。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

本库已包含固定维度和动态维度分解、checked 谱分解、稀疏直接/迭代求解、块消元及秩诊断。旧文档把它标成“未实现”或仅列 LU/QR/SVD，均低估了当前能力。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 固定维度分解 | `LUDecomposition3/4`、`QRDecomposition3/4`、`SVD3`、`Eigen2/3`；checked 入口返回 `SpectralDiagnostics` / `SpectralError`。 | [源码](src/lib.rs) |
| 动态稠密系统 | `DenseMatrix`、`DenseVector`、`DenseLu`、`DenseCholesky`、`DenseQr`、`DensePivotedQr`、`DenseSvd` 和 `solve_linear_system` / `solve_least_squares`。 | [源码](src/dynamic/mod.rs) |
| 谱与秩 | `Eigen2::try_new_symmetric`、`Eigen3::try_new_symmetric`、`SVD3::decompose_checked`，以及 `analyze_dense_rank` / `estimate_dense_rank`。 | [源码](src/eigen/fixed2.rs) |
| 稀疏数据与直接解 | `CooMatrix`、`CsrMatrix`、`CscMatrix`、`BlockCsrMatrix`、`VariableBlockCsrMatrix`、符号分析、排序和 `SparseLdlt`。 | [源码](src/sparse/mod.rs) |
| 迭代与预条件 | `solve_conjugate_gradient`、`solve_bicgstab`、`solve_gmres`、`solve_lsqr`；Jacobi、ILU0、IC0 与矩阵自由 `LinearOperator`。 | [源码](src/sparse/mod.rs) |
| 业务可复用求解 | 阻尼/自适应最小二乘、鞍点系统、固定/变长块 Schur、稀疏工作区和消元计划复用。 | [源码](src/adaptive_least_squares.rs) |
| Jacobian | `Jacobian3/6`、`JacobianMatrix`、`NumericalJacobian` 与泛型线性求解接口。 | [源码](src/jacobian_trait.rs) |

## 适用边界

- 优先消费 checked 分解和报告；对称特征分解有对称输入前置，不能当成一般非对称复特征值求解。
- 迭代报告的未收敛、崩溃或数值范围失败必须传出；递推残差变小不自动证明解可表示或系统已解。
- 稀疏方法及预条件器有结构/正定性等前置；具体容量、停止和复用身份以相应选项/报告为准，不能将一种求解器用于所有矩阵。
- 矩阵布局和标量类型由原类型决定；此库没有“所有分解自动 GPU/SIMD 加速”的合同。

## Rust、FFI 与 Web

Rust：公开入口已存在并有定向合同测试。当前 crate 没有 `no_std` feature/根属性声明，不将 alloc 使用解释成完整 no_std 支持。FFI/Web：JS `transformPoints4` 使用基础矩阵核，不是本库稠密/稀疏求解器的全量绑定；编译可用与 JS 暴露分开。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[谱分解合同](tests/spectral_contract.rs)、[二维特征分解合同](tests/eigen2_contract.rs)、[迭代数值合同](tests/iterative_numeric_contract.rs)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。
