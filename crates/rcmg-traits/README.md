# rcmg-traits：数值、几何与结构策略接口

更新：2026-12-03。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

本库是实际可用的共享接口层。它定义数值/向量/矩阵/几何/拓扑/优化和数据结构策略合同；具体存储与算法正文属于相应实现库。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 数值与代数 | `Zero`、`One`、`Num`，以及 `VectorSpace`、`InnerProduct`、`CrossProduct`、`Matrix`、`SquareMatrix`。 | [源码](src/lib.rs) |
| 原生浮点常量 | `FloatConstants`唯一拥有无量纲π/τ/e；f32/f64使用各自标准常量，Core/Scalar共享该合同。 | [源码](src/num/constants.rs) |
| 共同实数表达式 | `DifferentiableScalar`为原生f32/f64和非Copy的Dual提供同一解析函数、周期、稳定中点与当前值合同；不要求Copy/全序。Core `FloatScalar`扩展此接口，微分存储/调度归Calculus。 | [合同](src/num/differentiable.rs) · [原生实现](src/num/real_impl.rs) |
| 几何与拓扑 | `Transform`、`Interpolate`、`BoundingVolume`、`Topology`、`Mesh` 定义适配端口，不复制几何实现。 | [源码](src/geometry.rs) |
| 优化 | `Objective`、`Constraint` 定义目标与约束接口，求解器由上层数学库实现。 | [源码](src/optim.rs) |
| 结构能力目录 | `LeafStructureBackend`、`LeafStructureCatalog`、`StructureCapability`、`StructureDimensionality`、`StructureUpdateModel` 和成熟度描述。 | [源码](src/structure.rs) |
| 结构选择策略 | `StructureRequirement`、`StructureBackendGuarantees`、`StructureScenarioAdapter`、`StructureSelectionPolicy`、`CapabilityFirstStructurePolicy` 和兼容性诊断。 | [源码](src/structure_policy.rs) |

## 适用边界

`FloatConstants`从既有Scalar常量归集而来，不增加数值包装、动态状态或高精度框架。泛型`T: FloatScalar`或`T: rcmg_scalar::Scalar`可使用`T::PI/TAU/E`；读取具体类型的trait常量时导入`rcmg_traits::FloatConstants`，或写`<f64 as rcmg_traits::FloatConstants>::PI`。旧全限定`<T as rcmg_scalar::Scalar>::PI`应迁移到这一原Owner。自定义浮点类型须以自身精度实现三个常量，再实现Core/Scalar；这属于0.1源码API变化。Core整数Scalar不增加此要求。π/τ用于rad角，不是长度或领域容差。

- trait/能力描述存在，不表示每个后端都满足全部策略要求；必须检查具体后端注册与能力保证。
- 本库不拥有 BVH、Octree、网格或求解器的重复实现；领域适配应实现原接口并复用原 Owner。
- 结构家族目录记录与源码符号不是同一计数口径，不能把条目数量当成全库算法完成率。

## Rust、FFI 与 Web

共同标量合同从 `rcmg_calculus::DifferentiableScalar` 移到 `rcmg_traits::DifferentiableScalar`，
不保留旧空转发。自定义 `FloatScalar` 实现须先实现此trait；普通数值取当前原生精度，
AD的 `value()`仅用于离散分支/诊断，不能回写替代活动变量。`has_differentials`只说明当前所携阶数，
不是全局常量证明；夹域、周期接缝、绝对值零点由具体算法声明分支。

*Use `rcmg_traits::DifferentiableScalar` for shared real expressions; storage and
forward-AD evaluation stay in Calculus. This is a source API migration, not an alias.
Cloning an AD scalar can allocate. Neither the trait nor a finite primal value certifies
derivative accuracy, differentiability at a branch, or representability across all f64 scales.*

Rust：`#![no_std]`，依赖 libm；公共导出已实现，不是待设计空接口文件。FFI/Web：无独立 JS 类包装；作为原算法的泛型/策略依赖参与编译，不因无直接演示而变成“未实现”。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[导出与模块](src/lib.rs)、[数值接口](src/num.rs)、[结构策略合同](src/structure_policy.rs)、[依赖](Cargo.toml)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。
