# rcmg-constraints

同时提供几何/关节/接触约束数据、局部约束区域求解、结构分解与冲突诊断。一般非线性迭代复用 Optim，数值分解复用 Linalg。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L4-algorithms/rcmg-constraints.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_constraints::GeometricConstraint;
use rcmg_core::XYZ;
let c = GeometricConstraint::Distance {
    point1: XYZ::new(0.0, 0.0, 0.0),
    point2: XYZ::new(3.0, 4.0, 0.0), distance: 5.0,
};
assert!(c.compute_violation().abs() < 1e-6);
```

计算残差与自动求出一组满足约束的变量是不同步骤。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 约束数据 | `Constraint`、`ConstraintType`、`GeometricConstraint` | 距离/角度/几何关系、启用状态、优先级和刚体关联 | [源码](src/lib.rs) |
| 动态关系 | `JointConstraint`、`ContactConstraint`、`CoulombFriction`、`RigidBodyState` | 关节、接触、惯性和摩擦求解数据 | [源码](src/lib.rs) |
| 接触冲量 | `SequentialImpulseSolver`、`SolverConfig` | 顺序冲量；保留既有 PGS 名称兼容入口 | [源码](src/solver/pgs_v2.rs) |
| 有界互补 | `BoundedLcpProblem`、`BoundedLcpSolution` | `solve_bounded_lcp` 和显式选项/错误 | [源码](src/complementarity/mod.rs) |
| 结构分析 | `ConstraintIncidenceGraph`、稀疏 Jacobian、块/区域结构 | 关联图、DM 分解、区域快照与秩分析 | [源码](src/structure/mod.rs) |
| 冲突/修复与局部解 | 冲突子集、最小修复搜索、`RegionConstraintProblem` | 调用真实可行性 oracle；按提交策略更新局部区域 | [源码](src/region_solver.rs) |

## 输入、结果与能力边界

- 几何关系表达式提供残差；实体布局、变量投影、单位缩放、固定自由度和写回权限由领域调用方提供，不在通用核内依赖编辑器类型。
- `SequentialImpulseSolver` 的既有 `PGSSolverV2` 名称不代表通用有界 LCP 算法；后者的唯一入口是 `solve_bounded_lcp`。
- 结构秩/局部 Jacobian 分析不能单独证明非线性问题全局可行。冲突搜索依赖真实可行性判定，子集极小不等于基数最小，预算终止也不能当“没有冲突”。
- `solve_constraint_region[_with_workspace]` 具有区域报告与提交策略，调用者须检查求解/提交状态，不能把所有候选解无条件写回作者数据。
- 约束引用中的索引属于原实体表；删除/重排后需由消费者同步映射。此库不自带 CAD 文档、完整游戏世界或独立 UI。

## 示例与平台

[geometric_constraints.rs](https://github.com/yszhao91/rcmg/blob/HEAD/examples/geometric_constraints.rs) 展示当前关系类型的残差。目录记录编译检查；自动区域求解、结构诊断和 Web 交互有不同覆盖范围，目前没有本库独立 JS 导出。

当前清单没有自定义 Cargo feature；公共优化和数值能力沿 Core/Linalg/Optim/Collision 依赖接入。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
