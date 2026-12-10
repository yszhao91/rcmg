# RCMG 模块目录 / Module directory

按使用问题查找 **27 个子 crate**，下方子库目录每个模块只列一次，高层能力可以组合多个模块。根 `rcmg` 是组合入口；分组不改变依赖层级或算法归属。维护层级见[当前架构](../../ARCHITECTURE.md)与[源码能力登记](../../src/architecture.rs)，示例状态只维护在[统一目录](../examples/catalog.json)。

Find **27 child crates** by the problem you need to solve. Each appears once in the crate directory below; higher-level capabilities can combine several modules. The root `rcmg` is a facade; these groups do not change ownership or dependencies. Design pages may include future goals. Source, target compilation, runtime and acceptance are separate evidence; consult the [example catalog](../examples/catalog.json).

数据结构与算法分开查找：表示/存储回答“数据是什么”，操作回答“对数据做什么”，领域适配回答“谁提供业务规则”。详细分类与审核合同见[架构双轴分类](../../ARCHITECTURE.md#按表示和操作分别分类--representations-and-operations)。各节只列代表性入口，不以条目数量换算覆盖率。

## 约束、建模与装配入口 / Solving, modeling and assembly

RCMG 提供基础数学，也提供可独立消费的高层计算入口。下表定位当前公开模块，具体子能力的输入域、限制和成熟度仍以原 README/API 为准，不表示完整产品能力或所有绑定均已交付。

| 要完成的计算 / Task | 数据与操作 / Data and operations | 原公共入口 / Existing API |
| --- | --- | --- |
| 数值计算与求解 / Numerical computing | 稠密/稀疏存储、分解、微分/积分、优化和终止报告 / storage, factorization, differentiation, integration, optimization and termination | [Numerics 门面](../../src/numerics.rs)与下方数值子库 |
| 几何约束 / Geometric constraints | 约束描述、残差/Jacobian、DOF/秩、冲突和修复规划；核对各求解器支持域 / constraints, residuals, Jacobians, DOF/rank and conflict diagnostics | [Constraints](../../crates/rcmg-constraints/README.md) · [公共门面](../../src/algorithmic.rs) |
| 直接建模 / Direct modeling | 原生直接几何、稳定引用及几何修改；编辑器的鼠标与工具状态由宿主承担 / native source, stable references and geometric edits | [CAD modeling::direct](../../crates/rcmg-cad/src/api/modeling.rs) · [CAD 当前能力与限制](../../crates/rcmg-cad/README.md) |
| 参数化与特征建模 / Parametric and feature modeling | 参数/表达式、特征与重建，实体/曲面构造和局部修改 / parameters, expressions, feature rebuilds and shape operations | [CAD modeling::parametric / solid / generated / edit](../../crates/rcmg-cad/src/api/modeling.rs) |
| 装配与运动 / Assembly and motion | 配合、装配求解与运动学；不把机器人接口名称等同完整装配能力 / mating, assembly solving and kinematics | [CAD assembly](../../crates/rcmg-cad/src/api/assembly.rs) · [Constraints](../../crates/rcmg-constraints/README.md) · [Robotics](../../crates/rcmg-robot/README.md) |

[宿主代码下沉边界](../../ARCHITECTURE.md#rcmg-sdk-与-xor-宿主边界)明确哪些计算归 SDK、哪些交互和运行时职责留在 Xor。现有 Web 示例与这些原生能力覆盖不同，未绑定或未展示项继续保持可见。

## 数据与变换 / Data and transforms

| Crate / source | 数据结构与算法 / Data structures and algorithms | 设计 / Design |
| --- | --- | --- |
| [rcmg-core](../../crates/rcmg-core/src/lib.rs) | `XYZ`/`XYZW`、向量/矩阵/四元数，图、并查集、代际句柄和版本关系 / vectors, matrices, quaternions, graphs, disjoint sets, generational handles, revisions | [Core](../../crates/rcmg-core/README.md) |
| [rcmg-traits](../../crates/rcmg-traits/src/lib.rs) | 数值、向量、矩阵、几何、拓扑及优化能力接口 / numerical, vector, matrix, geometry, topology and optimization traits | [Traits](../../crates/rcmg-traits/README.md) |

## 几何查询 / Geometric queries

| Crate / source | 数据结构与算法 / Data structures and algorithms | 设计 / Design |
| --- | --- | --- |
| [rcmg-geometry](../../crates/rcmg-geometry/src/lib.rs) | 图元、认证方向谓词、checked 距离区间、投影和求交 / primitives, certified orientation, checked distance intervals, projection and intersections | [Geometry](../../crates/rcmg-geometry/README.md) |

## 平面与网格 / Planar regions and meshes

| Crate / source | 数据结构与算法 / Data structures and algorithms | 设计 / Design |
| --- | --- | --- |
| [rcmg-mesh](../../crates/rcmg-mesh/src/lib.rs) | 索引/半边网格、严格原子 PSLG/带孔三角化、来源/材料域、带预算 Loop/Catmull–Clark 细分与属性 / indexed/half-edge meshes, strict atomic PSLGs, holes, provenance/regions, budgeted subdivision and attributes | [Mesh](../../crates/rcmg-mesh/README.md) |

## 曲线与曲面 / Curves and surfaces

| Crate / source | 数据结构与算法 / Data structures and algorithms | 设计 / Design |
| --- | --- | --- |
| [rcmg-curve](../../crates/rcmg-curve/src/lib.rs) | Bézier、B 样条、NURBS、圆弧的表示、求值和操作 / Bézier, B-splines, NURBS, arcs, evaluation and curve operations | [Curve](../../crates/rcmg-curve/README.md) |
| [rcmg-surface](../../crates/rcmg-surface/src/lib.rs) | 解析/参数曲面、二阶 NurbsSurfaceJet、主曲率/方向、连续性和有限求交 / analytic/parametric surfaces, second-order jets, principal curvature/directions, continuity and bounded intersections | [Surface](../../crates/rcmg-surface/README.md) |

存在求交接口不代表一般曲面求交已完备。原生参数域、返回的部分结果、预算和未解决状态须按接口处理。

Intersection APIs do not establish completeness for arbitrary surfaces. Respect native parameter domains, partial results, budgets and unresolved states.

## 几何修改与拓扑 / Modification and topology

| Crate / source | 数据结构与算法 / Data structures and algorithms | 设计 / Design |
| --- | --- | --- |
| [rcmg-topo](../../crates/rcmg-topo/src/lib.rs) | B-Rep、边面壳体关系、参数边界、分割和拓扑验证 / B-Rep, edge/face/shell relationships, parameter boundaries, splitting and validation | [Topology](../../crates/rcmg-topo/README.md) |
| [rcmg-algo](../../crates/rcmg-algo/src/lib.rs) | 布尔/几何组合、网格处理和通用点云；偏置/圆角能力须逐接口审查 / Boolean/composite operations and mesh processing; inspect each offset/fillet contract | [Algorithms](../../crates/rcmg-algo/README.md) |

`offset_curve` 目前只将点列沿给定常量法向平移，不是通用轮廓 offset/stroke；不能据此声称已处理连接、端帽、自交及拓扑修复。

`offset_curve` currently translates points along a supplied constant normal. It is not a general contour offset/stroke implementation with joins, caps, self-intersection handling or topology repair.

## 空间与碰撞 / Spatial queries and collision

| Crate / source | 数据结构与算法 / Data structures and algorithms | 设计 / Design |
| --- | --- | --- |
| [rcmg-spatial](../../crates/rcmg-spatial/src/lib.rs) | BVH、KD/Octree 的组织、更新，射线/盒候选和预算遍历 / BVH, KD/Octree construction/updates, ray/box candidates and budgeted traversal | [Spatial](../../crates/rcmg-spatial/README.md) |
| [rcmg-collision](../../crates/rcmg-collision/src/lib.rs) | 宽/窄相、连续碰撞、接触和干涉 / broad/narrow phase, continuous collision, contacts and interference | [Collision](../../crates/rcmg-collision/README.md) |

空间索引组织候选，几何核完成实际判定，领域提供数据投影及专有规则。候选查询成功不能代替精确命中、全部接触或完整 CCD 验收。

Spatial indexes organize candidates, geometry kernels decide actual relations, and domains supply projections/rules. Successful candidate queries do not certify exact hits, all contacts or complete CCD.

## 数值与约束 / Numerics and constraints

| Crate / source | 数据结构与算法 / Data structures and algorithms | 设计 / Design |
| --- | --- | --- |
| [rcmg-scalar](../../crates/rcmg-scalar/src/lib.rs) | 标量函数、容差、向外舍入 Interval64、Expansion64 和有界精确符号求根 / scalar functions, tolerances, outward intervals, expansions and bounded exact-sign root isolation | [Scalar](../../crates/rcmg-scalar/README.md) |
| [rcmg-linalg](../../crates/rcmg-linalg/src/lib.rs) | checked SVD/对称特征分解、线性求解、秩和收敛诊断 / checked SVD/symmetric eigensolvers, linear solving, rank and convergence diagnostics | [Linear algebra](../../crates/rcmg-linalg/README.md) |
| [rcmg-calculus](../../crates/rcmg-calculus/src/lib.rs) | 微分、积分、自动微分、ODE 和事件 / differentiation, integration, automatic differentiation, ODEs and events | [Calculus](../../crates/rcmg-calculus/README.md) |
| [rcmg-stats](../../crates/rcmg-stats/src/lib.rs) | 分布、统计量、采样和统计检验 / distributions, statistics, sampling and tests | [Statistics](../../crates/rcmg-stats/README.md) |
| [rcmg-tensor](../../crates/rcmg-tensor/src/lib.rs) | 多维数组、索引、广播和张量运算 / multidimensional arrays, indexing, broadcasting and tensor operations | [Tensor](../../crates/rcmg-tensor/README.md) |
| [rcmg-optim](../../crates/rcmg-optim/src/lib.rs) | 优化、非线性最小二乘、局部精化和求解策略 / optimization, nonlinear least squares, local refinement and solver strategies | [Optimization](../../crates/rcmg-optim/README.md) |
| [rcmg-constraints](../../crates/rcmg-constraints/src/lib.rs) | 几何/运动/接触约束数据、求解和诊断 / geometric, motion and contact constraints, solving and diagnostics | [Constraints](../../crates/rcmg-constraints/README.md) |

## 领域适配 / Domain adapters

| Crate / source | 数据结构与算法 / Data structures and algorithms | 设计 / Design |
| --- | --- | --- |
| [rcmg-game](../../crates/rcmg-game/src/lib.rs) | 变换、相机、视锥、采样和程序生成适配 / transforms, cameras, frusta, sampling and procedural generation | [Game](../../crates/rcmg-game/README.md) |
| [rcmg-physics](../../crates/rcmg-physics/src/lib.rs) | 基础刚体、积分、约束岛、休眠与领域适配；当前 PhysicsWorld 不是完整通用物理引擎 / baseline rigid-body integration, islands, sleeping and domain adapters; current PhysicsWorld is not a complete general engine | [Physics status and limits](../../crates/rcmg-physics/README.md) |
| [rcmg-cad](../../crates/rcmg-cad/src/lib.rs) | 精确几何、特征、装配、制造和交换格式 / exact geometry, features, assembly, manufacturing and exchange formats | [CAD](../../crates/rcmg-cad/README.md) |
| [rcmg-ai](../../crates/rcmg-ai/src/lib.rs) | 可微分/神经几何接口；通用点云属于Algo / differentiable/neural geometry; common point clouds belong to Algo | [AI geometry](../../crates/rcmg-ai/README.md) |
| [rcmg-robot](../../crates/rcmg-robot/src/lib.rs) | 运动学、动力学、规划和控制 / kinematics, dynamics, planning and control | [Robotics](../../crates/rcmg-robot/README.md) |
| [rcmg-bim](../../crates/rcmg-bim/src/lib.rs) | IFC、空间关系、工程量和文件适配 / IFC, spatial relationships, quantity calculations and file adapters | [BIM](../../crates/rcmg-bim/README.md) |
| [rcmg-autonomous](../../crates/rcmg-autonomous/src/lib.rs) | 感知、定位、规划、控制和地图相关计算 / perception, localization, planning, control and map computations | [Autonomous systems](../../crates/rcmg-autonomous/README.md) |

以上是计算库边界，不是完整 CAD、BIM、游戏或机器人产品。文件 IO、宿主交互、实时调度和生产精度/性能须分别验证。

These are computational-library boundaries, not complete CAD/BIM/game/robotics products. File IO, host interaction, realtime scheduling, production accuracy and performance require separate validation.

## 平台与绑定 / Platforms and bindings

| Crate / source | 数据结构与算法 / Data structures and algorithms | 设计 / Design |
| --- | --- | --- |
| [rcmg-simd](../../crates/rcmg-simd/src/lib.rs) | SIMD 类型与平台分派；未实现指令路径的平台采用原标量回退 / SIMD types and dispatch, with defined scalar fallbacks | [SIMD](../../crates/rcmg-simd/README.md) |
| [rcmg-gpu](../../crates/rcmg-gpu/src/lib.rs) | 设备、缓冲区和计算接口；含占位后端，非已验 GPU 加速 / device, buffer and compute interfaces; includes placeholder backends, not validated GPU acceleration | [GPU](../../crates/rcmg-gpu/README.md) |
| [rcmg-ffi](../../crates/rcmg-ffi/src/lib.rs) | C、Python 和显式 JavaScript 绑定；仅适配数据后调用原核 / C, Python and explicit JavaScript bindings over the original kernels | [FFI](../../crates/rcmg-ffi/README.md) |

Rust 原生、Rust 编译到 WASM、7 个正式 JS API 和 115 个 Web 案例是不同覆盖范围，不从一个推导另一个。109 个消费者案例的独立消费者与原 SDK 使用同一份算法，不扩大 npm API 声明。平台支持见[接入说明](../WEB_AND_RUST_USAGE.md)，案例与缺口见[原目录](../examples/catalog.json)。

Native Rust, Rust targeting WASM, seven production JS APIs and 115 interactive Web cases have different coverage. The 109 additional cases are independent consumers of the same kernels, not new npm APIs. One does not establish the others. See the [integration guide](../WEB_AND_RUST_USAGE.md).

## 维护 / Maintenance

变更先确定唯一模块归属、数据合同、单位、容差、预算和错误语义，再补独立参考结果与实际消费者。新增示例只登记到原 `docs/examples/catalog.json`，不在设计页复建完成率。历史资料见[文档索引](../README.md)。

For changes, establish ownership, data contracts, units, tolerances, budgets and error semantics, then verify independent references and real consumers. Register examples in the existing catalog; do not duplicate progress ledgers in design pages. See the [documentation index](../README.md) for historical material.
