# rcmg-collision

提供宽相候选、凸体 GJK/EPA、二维 SAT、有限形状的连续碰撞、接触流形及干涉/间隙分析。物体运动积分和求解调度不属于本库。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L4-algorithms/rcmg-collision.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_collision::sphere_sphere_ccd;
use rcmg_core::XYZ;
let hit = sphere_sphere_ccd(
    XYZ::new(0.0, 0.0, 0.0), XYZ::new(10.0, 0.0, 0.0), 1.0,
    XYZ::new(5.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0), 1.0,
);
assert!(hit.has_collision);
assert!((hit.toi - 0.3).abs() < 1e-5);
```

这里的 velocity 表示归一化时间段 `[0, 1]` 内的位移。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 宽相 | `BroadPhasePair`、`SweepAndPruneOptions` | `sweep_and_prune_pairs`；AABB 候选配对与错误报告 | [源码](src/broad_phase.rs) |
| 凸体 | `SupportFunction`、`GJK`、`EPA`、`PenetrationInfo` | 支撑映射相交与穿透求解 | [源码](src/gjk.rs) |
| 二维凸多边形 | `Polygon2D`、`Rectangle`、`SATResult` | SAT 分离轴、穿透深度及有向最小平移 | [源码](src/sat.rs) |
| 连续碰撞 | `TimeOfImpact` | 球-球、射线-球、AABB-AABB 的有限运动模型 | [源码](src/ccd.rs) |
| 接触与三角形 | `ContactPoint`、`ContactManifold`、`TriangleIntersection` | 球/AABB 流形和三角形相交 | [源码](src/lib.rs) |
| 空间分析 | `InterferenceChecker`、`ClearanceAnalysis`、`PreparedClearanceSurface` | 干涉与间隙分析，准备后复用查询数据 | [源码](src/interference/mod.rs) |

## 输入、结果与能力边界

- 宽相结果只是候选；精确几何接触应由相应窄相入口完成。GJK/EPA 需要合法凸支撑映射，SAT 接受二维凸多边形，不是任意凹体自动分解器。
- 现有 `GJK::intersects` 固定最多 32 次迭代并返回 bool；额度耗尽也返回 false，不能把该结果作为有完备性证明的“不相交”认证。
- 球体平移 CCD 的初始接触/重叠返回 `t=0`，同心接触法向不唯一时约定 +X；半径非负，位置与整段位移用同一空间单位。
- 当前 CCD 入口不等于任意旋转凸体、曲面或全部浮点指数范围的连续碰撞。请按具体形状、运动和数值域选择，不因有一个 CCD 名字推广到所有运动。
- 间隙分析准备数据和源几何须保持一致；碰撞接触的求解、摩擦冲量及刚体生命周期由 Constraints/Physics 的对应合同承担。

## 示例与平台

原生源码示例为 [collision_detection.rs](https://github.com/yszhao91/rcmg/blob/HEAD/examples/collision_detection.rs)，覆盖球、包围盒与二维 SAT。目录记录了该示例编译检查，尚未登记这项示例的独立运行/Web 交互验收；不能把库测试混算为示例运行。

当前没有 Cargo feature 开关，使用 Core/Geometry/Spatial；旧文档中的 `parallel`/`serde` 选项不可复制使用。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
