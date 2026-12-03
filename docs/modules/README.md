# RCMG 模块与数据结构分类

根 `rcmg` 是组合入口；下表覆盖当前 workspace 的 **27 个子 crate**，按使用问题分组，每个只列一次。分组是检索方式，不更改依赖层级或算法归属；具体边界以[专业架构规范](../../RCMG_PROFESSIONAL_MATH_ARCHITECTURE.md)和各 manifest 为准。

源码入口说明实际公开的类型和模块，设计链接解释方向与约束。后者可能包含待实现目标，不能据此断言算法完整；示例及验证状态统一查[目录](../examples/catalog.json)。

## 基础数据与数值合同

| 子 crate / 源码 | 主要职责 | 设计说明 |
| --- | --- | --- |
| [rcmg-core](../../crates/rcmg-core/src/lib.rs) | 向量、矩阵、四元数、标量 trait；既有集合、图关系及身份/版本数据结构 | [原语](L1-core/rcmg-core.md) |
| [rcmg-scalar](../../crates/rcmg-scalar/src/lib.rs) | 标量函数、容差、区间、浮点展开式及单变量求根 | [数值合同](L1-core/rcmg-scalar.md) |
| [rcmg-traits](../../crates/rcmg-traits/src/lib.rs) | 数值、向量、矩阵、几何、拓扑和优化能力接口 | [接口](L1-core/rcmg-traits.md) |

## 数值计算

| 子 crate / 源码 | 主要职责 | 设计说明 |
| --- | --- | --- |
| [rcmg-linalg](../../crates/rcmg-linalg/src/lib.rs) | 矩阵分解、线性求解、秩与数值诊断 | [线性代数](L2-math/rcmg-linalg.md) |
| [rcmg-calculus](../../crates/rcmg-calculus/src/lib.rs) | 微分、积分、自动微分、微分方程与事件计算 | [微积分](L2-math/rcmg-calculus.md) |
| [rcmg-stats](../../crates/rcmg-stats/src/lib.rs) | 概率分布、统计量、采样和统计检验 | [统计](L2-math/rcmg-stats.md) |
| [rcmg-tensor](../../crates/rcmg-tensor/src/lib.rs) | 多维数组存储、索引、广播及张量运算 | [张量](L2-math/rcmg-tensor.md) |
| [rcmg-optim](../../crates/rcmg-optim/src/lib.rs) | 优化与非线性最小二乘、局部精化和求解策略 | [优化](L4-algorithms/rcmg-optim.md) |

## 几何表示与拓扑

| 子 crate / 源码 | 主要职责 | 设计说明 |
| --- | --- | --- |
| [rcmg-geometry](../../crates/rcmg-geometry/src/lib.rs) | 图元、坐标系、几何谓词、距离、投影和基础求交 | [几何](L3-geometry/rcmg-geometry.md) |
| [rcmg-curve](../../crates/rcmg-curve/src/lib.rs) | Bézier、B 样条、NURBS 与圆弧的表示、求值和曲线操作 | [曲线](L3-geometry/rcmg-curve.md) |
| [rcmg-surface](../../crates/rcmg-surface/src/lib.rs) | 解析/参数曲面的表示、微分、曲率、连续性和求交 | [曲面](L3-geometry/rcmg-surface.md) |
| [rcmg-mesh](../../crates/rcmg-mesh/src/lib.rs) | 索引/半边网格、邻接、三角化及离散网格处理 | [网格](L3-geometry/rcmg-mesh.md) |
| [rcmg-topo](../../crates/rcmg-topo/src/lib.rs) | B-Rep、边面壳体关系、参数边界、分割与拓扑验证 | [拓扑](L3-geometry/rcmg-topo.md) |

## 查询、组合算法与约束

| 子 crate / 源码 | 主要职责 | 设计说明 |
| --- | --- | --- |
| [rcmg-spatial](../../crates/rcmg-spatial/src/lib.rs) | BVH、KD/Octree 等索引的组织、更新、遍历与统一查询接口 | [空间结构](L4-algorithms/rcmg-spatial.md) |
| [rcmg-algo](../../crates/rcmg-algo/src/lib.rs) | 跨领域几何组合算法，如布尔、偏置、圆角与网格处理 | [几何算法](L4-algorithms/rcmg-algo.md) |
| [rcmg-collision](../../crates/rcmg-collision/src/lib.rs) | 宽/窄相碰撞、连续碰撞、接触与干涉查询 | [碰撞](L4-algorithms/rcmg-collision.md) |
| [rcmg-constraints](../../crates/rcmg-constraints/src/lib.rs) | 几何、运动及接触约束的数据、求解与诊断 | [约束](L4-algorithms/rcmg-constraints.md) |

空间索引负责组织候选，几何核负责实际判定，领域层负责业务适配。求交、距离、线性求解等已有内核必须复用；不能因不同消费者再复制一套算法。

## 领域计算与适配

| 子 crate / 源码 | 主要职责 | 设计说明 |
| --- | --- | --- |
| [rcmg-game](../../crates/rcmg-game/src/lib.rs) | 变换、相机、视锥、采样与程序生成等游戏计算适配 | [游戏](L5-domains/rcmg-game.md) |
| [rcmg-physics](../../crates/rcmg-physics/src/lib.rs) | 刚体数据、积分、岛、休眠及物理世界计算 | [物理](L5-domains/rcmg-physics.md) |
| [rcmg-cad](../../crates/rcmg-cad/src/lib.rs) | 精确几何、特征、装配、制造与交换格式的领域组合 | [CAD](L5-domains/rcmg-cad.md) |
| [rcmg-ai](../../crates/rcmg-ai/src/lib.rs) | 点云处理与可选的可微分/神经几何计算接口 | [AI 几何](L5-domains/rcmg-ai.md) |
| [rcmg-robot](../../crates/rcmg-robot/src/lib.rs) | 运动学、动力学、机器人规划与控制 | [机器人](L6-extensions/rcmg-robot.md) |
| [rcmg-bim](../../crates/rcmg-bim/src/lib.rs) | IFC 数据、空间关系、工程量及文件适配 | [BIM](L6-extensions/rcmg-bim.md) |
| [rcmg-autonomous](../../crates/rcmg-autonomous/src/lib.rs) | 感知、定位、规划、控制与地图相关计算 | [自主系统](L6-extensions/rcmg-autonomous.md) |

这些是计算库边界，不代表完整 CAD、BIM、游戏或机器人产品。文件 IO、宿主交互、实时调度和各 API 的适用域须分别检查。

## 平台与语言

| 子 crate / 源码 | 主要职责 | 设计说明 |
| --- | --- | --- |
| [rcmg-simd](../../crates/rcmg-simd/src/lib.rs) | SIMD 类型和平台分派；未具备指令实现的平台使用已定义的标量回退 | [SIMD](L0-platform/rcmg-simd.md) |
| [rcmg-gpu](../../crates/rcmg-gpu/src/lib.rs) | 可选设备、缓冲区与计算后端接口；后端支持需单独验证 | [GPU](L0-platform/rcmg-gpu.md) |
| [rcmg-ffi](../../crates/rcmg-ffi/src/lib.rs) | C、Python 与显式 JavaScript 绑定，转换数据后调用原内核 | [语言绑定](L0-platform/rcmg-ffi.md) |

## 维护

先更新原架构中对应职责，再修改该子库接口与设计。根 facade 只装配，不承载算法；绑定与领域代码只做必要投影。新增示例记录到单一 `docs/examples/catalog.json`，以实际输出及独立参考结果验收，不通过设计页的勾选计数推断完成。

历史资料入口见[文档索引](../README.md)。本页不恢复已淘汰的 `MODULE-INDEX.md` 或从历史总稿生成另一份模块规范。
