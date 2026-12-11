# rcmg-core：数学类型与通用结构基础

更新：2026-12-11。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

本库不仅包含向量、矩阵与四元数，还维护通用图、并查集、带代句柄、修订及派生缓存和结构工厂。它依赖 rcmg-simd、rcmg-traits和libm，不是零依赖库。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 坐标与代数 | `XY/XYZ/XYZW/XYA/XYZA`、`Vec2/Vec3`、`Mat2/3/4`、`Quat`；坐标字段与向量包装访问方法要区分。 | [源码](src/lib.rs) |
| 变换与分解 | `ScaleRotationTranslation`、`TrsDecompositionError` 和 checked TRS/逆变换路径保留非法、奇异及范围错误。 | [源码](src/mat4_checked_trs.rs) |
| 图和连通性 | `DirectedGraph` / `DirectedGraphAnalysis`、`DisjointSet`、`RollbackDisjointSet`、`solve_offline_dynamic_connectivity`、`SegmentTreeSchedule`。 | [源码](src/directed_graph.rs) |
| 有身份的存储 | `GenerationalArena`、`ScopedGenerationalArena` 及句柄类型；删除后陈旧句柄按原错误合同处理。 | [源码](src/generational_arena.rs) |
| 修订与派生缓存 | `RevisionDag`、分支/修订元数据和 `RevisionDerivedCache`；缓存地址、晋升和失效有明确身份模型。 | [源码](src/revision/mod.rs) |
| 结构策略与工厂 | `StructureBackendFactory`、`StructureFactoryRegistry` 和后端注册复用 traits 中的能力/兼容性合同。 | [源码](src/structure_factory.rs) |
| 公共数值归约 | `reduction::norm` 先缩放再平方，`reduction::sum`补偿累加、`reduction::mean`单遍在线平均及`MeanError`；避免极大常量的中间溢出，不提供精确舍入证书。 | [源码](src/reduction.rs) |
| 非 Copy 标量的数据与代数 | 原 `XYZ<T>` 的构造、映射、分量访问与按值迭代不要求 `Scalar/Copy`；加减、点积、叉积等只要求实际标准运算及必要的 `Clone`。可直接承载 Calculus 原 Dual，不引入另一套微分向量。 | [原数据](src/xyz.rs)、[基础代数](src/xyz/algebra.rs) |

## 适用边界

- Mat3/Mat4 以列组织；XYZ 的 .x 字段与 Vec3 的 .x() 方法不同。归一化便捷方法和 checked 查询不是同一数值准入级别。
- `XYZ<T>` 的 `Copy/Clone`、布局及分配成本取决于 `T`：Dual 拥有稀疏梯度，不能直接作为GPU顶点或假定复制免费。坐标索引合法域为0、1、2，越界读写会panic，不静默访问z。常量、浮点几何与原地算术仍保各自原有标量约束；本片不把 `Vec3/Mat4` 等其它结构宣称为全部可微。
- `FloatScalar`继承原Owner `rcmg_traits::FloatConstants`，泛型角常量直接使用`T::PI/TAU`，不先经f32再提升。自定义浮点后端须补齐原生π/τ/e；整数Scalar保持原约束，具体迁移见[Traits合同](../rcmg-traits/README.md)。
- `Mat4Simd` 在 x86 使用原 SSE 路径，其余目标使用标量实现；存在该类型不表示所有矩阵默认启用 SIMD。
- 缩放范数避免可表示范数的中间平方溢出，但非有限输入或最终结果超域仍需调用方处理。
- 结构目录描述的是家族/后端合同，不是自动发现所有 Rust 公共符号，也不构成全部算法完成率。

## Rust、FFI 与 Web

Rust：默认 std，bytemuck/serde可选；libm是现有no_std数学分支的明确依赖，关闭默认feature即可编译该入口，原多余libm开关已移除。关闭自身 std 不替代全部依赖闭包的 no_std 验证。FFI/Web：基础矩阵/坐标被七个 JS 桥复用；图、修订、工厂不因此自动拥有 JS API。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[TRS 合同](tests/checked_affine_trs.rs)、[图顺序策略](tests/graph_order_strategies.rs)、[分配结构合同](tests/allocated_structures.rs)、[具体类型速查](https://github.com/yszhao91/rcmg/blob/main/docs/RCMG-API-REFERENCE.md)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。


### checked归一化 / Checked normalization

`XY/XYZ::try_normalize`、`Vec2/Vec3::try_normalize`、`Quat::try_normalize`复用Core的固定维缩放内核；
`Direction3::try_from_vec`和Curve偏移直接消费。零与非有限返回None，不用绝对长度阈值误拒绝小尺度。
有限非零输入即使平方下溢或原长度溢出仍可归一化；没有逐分量连续方向误差证书。
本节点只验原生f32/f64，完整AD合同仍按原Gate3继续完成。
原`normalize`为调用方负责前置条件的IEEE便捷运算，`normalize_or_zero`显式选择失败回退零。
Geometry方向构造/cross/serde的失败与单位不变量见其README；这不意味着所有数值API或AD均完成。

Checked native f32/f64 normalization shares the existing scaled Core kernel. Zero/nonfinite
inputs return None. Checked direction and Curve consumers do not replicate normalization.
Unchecked constructors and complete AD contracts remain separate acceptance work.
