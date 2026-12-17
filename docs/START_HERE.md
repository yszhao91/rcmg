# 文档与示例导航 / Documentation and examples

RCMG 提供可复用的数学、数据结构和几何计算。先按任务查能力，再运行相关示例；需要集成时查看模块合同与 API。不必从验收日志开始阅读。

RCMG provides reusable mathematics, data structures and geometry. Start with a task, explore the examples, then consult the module contracts and API for integration.

## 第一次使用 / Getting started

| 目的 / Goal | 入口 / Start here |
| --- | --- |
| 了解范围、安装与最小调用 / Scope, setup and first call | [中文介绍](../README.md) · [English introduction](../README.en.md) |
| 区分 Rust、WASM 与 npm 接口 / Understand delivery boundaries | [Rust / Web 接入](WEB_AND_RUST_USAGE.md) |
| 按问题找算法与数据结构 / Find capabilities by task | [模块分类](modules/README.md) |
| 看效果、调参数、复制调用 / Explore, adjust and copy | [完整示例目录](EXAMPLE_DIRECTORY.md) |

## 示例怎么读 / Reading an example

算法演示从可修改尺寸的约束案例开始，按任务分类直接查找单项算法、综合工作流和源码样例。先看变化，再改参数检查；需要复现时展开完整输入、种子与原始数据。

Workflows demonstrate a connected task; atomic labs explore individual contracts, while source-only entries remain separate.

1. 看“观察重点”，了解这次计算解决的问题与成立条件。
2. 用预设比较典型情况；调参数后运行，或使用可重放的随机种子。
3. 有步骤的案例可切换操作前后；约束案例可叠加比较位置并查看残差变化。
4. 需要接入时打开代码页签；需要排错时打开原始结果与原算法来源。

Read the observation guide, compare presets, then adjust parameters. Step-based examples preserve native snapshots. Constraint examples expose residual history and before/after overlays. Code and raw receipts remain available for integration and debugging.

## 双孔管廊转角对照 / Twin duct corner comparison

在「单项算法」的「建模、拓扑与布尔」中打开[双孔管廊转角对照](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep.html)，四个视图共用同一条空间折线和带两个通孔的 6 × 3 m 截面。

1. 切到俯视，打开「透视孔道」，对比 Round Join 的内壁交线和 Fillet Sweep 的相切圆弧。
2. 将弯道半径从 5 m 改到 4 m。Fillet 的两处切弯和 Mixed 的第二处切弯随之改变。Round 和 Miter 保留原折点。
3. 关闭「空间 B-Rep」切到平面接头，比较 Round、Square、Bevel 和 Miter。重新打开即可返回空间扫掠。

Open the [four synchronized views](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep.html) and change the centerline radius. Only Fillet and the second bend of Mixed follow this setting. Volumes are estimated from display meshes.

## 文档层次 / Reference levels

- **模块说明**解释职责、数据结构、适用范围与限制。模块目录中的说明直接在本站阅读。
- **Rust API**是具体类型、函数与签名的检索入口；完整路径数量不是算法数量。
- **验证记录**保留构建、原生、WASM、交互和线上证据。它用于判断已验证范围，不作为入门教程。
- **历史审计和旧规划**保留在仓库中；当前入口见[文档索引](README.md)，不能据旧报告判断当前能力。

Module references describe responsibilities and limitations; Rustdoc provides exact signatures; verification records document tested snapshots. Historical plans and audits are not current capability claims.

同一入口只在示例目录归类一次；跨领域复用关系仍由模块、算法和结构索引查询。没有 Web 示例的能力仍明确显示缺口，不用源码或 API 数量填补演示覆盖。
