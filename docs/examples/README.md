# RCMG 示例与验收目录

<!-- 由 tools/examples_catalog.py render 生成；只编辑 catalog.json。 -->

本目录覆盖真实示例入口、数据结构及算法的原模块归属。状态由原始证据登记，不是算法覆盖率、生产成熟度或每个公共函数的演示承诺。

唯一机器源是 [catalog.json](catalog.json)。[模块说明](../modules/README.md)、[架构](../../RCMG_PROFESSIONAL_MATH_ARCHITECTURE.md)及 [Rust/WASM 合同](../WEB_AND_RUST_USAGE.md) 继续各自管理原职责。

## 计数边界

- 一个 Cargo example target 一条；测试、bench、辅助叶和生成物不算示例。
- 共享 Web 宿主的独立算法入口各一条；同入口预设不重复计数。
- 直接模块示例与依赖模块分列；示例存在不等于算法完整或性能达标。
- 构建、运行、交互与线上分别记录；页面生成和 Rustdoc 不作为交互证据。
- 27 项只收原 Owner 代表性公共数据结构和算法入口，不复制全局算法符号目录。

当前 17 条入口：10 个 Cargo Rust 示例（其中 4 个性能测量程序）、1 个独立 Rust 消费者、6 个 Web 算法实验室。27 个子库中 14 个尚无直接示例；已有例子也只覆盖所列合同。

## 分阶段进度

下表通过只表示证据所测快照。Rust 编译与实际运行分开；库级 WASM check 不自动计入示例。相同日志可以支撑多个入口，但不重复加总测试数量。

| 阶段 | 通过 | 未验 | 失败 | 阻碍 | 不适用 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Rust 编译 | 7 | 4 | 0 | 0 | 6 |
| Rust 运行 | 1 | 10 | 0 | 0 | 6 |
| WASM 编译 | 7 | 10 | 0 | 0 | 0 |
| WASM 实际运行 | 6 | 11 | 0 | 0 | 0 |
| 可视化交互 | 6 | 11 | 0 | 0 | 0 |
| 线上 | 6 | 11 | 0 | 0 | 0 |

## 共享构建与验收边界

下列包级测试与制品共享计数，不累加成各示例的测试数量。

- `facade-wasm-geometry-algorithm-cad`（通过）：geometry / algorithm / cad 三组库目标 WASM check；不计作各示例 WASM 编译、运行或可视化通过
- `rcmg-labs-native-r1`（通过）：rcmg-ffi 包 javascript/native 单测总计 16 通过、0失败、0忽略；包含旧 C/几何与新增绑定测试，不是四个 JS 宿主分别运行 16 项，不计作 Rust 示例运行。
- `rcmg-labs-r1-artifact`（通过）：实际浏览器使用 2026-12-02 15:58 UTC r1 构建的 WASM（打包后身份如下）。2026-12-03 三处 chunks_exact/as_chunks 风格修正未重编；本记录不认证最新修改源码或 strict 通过。
  制品 SHA256 `e06a9fc8d10e5b4ce3faa3108607edd1fc2e32cdda1942672d51af9fa66de680`，1588948 字节。
- `rcmg-labs-node-r1`（通过）：新增绑定真实 Node/WASM 合同组总计 10 通过、0失败；矩阵/曲线/BVH/求根共同一组，不按四入口重复加总。
- `rcmg-labs-browser-r2`（通过）：Chrome 158：labs 桌面、labs 390px 键盘、目录桌面、目录 390px 四个场景全部通过；包含四算法预设/编辑/错误恢复和求根深度限制。只是本地实际制品，非公网或全库功能认证。
- `rcmg-labs-strict-r1`（失败）：历史 strict r1 因 curves/matrix/spatial 三处 chunks_exact_to_as_chunks 失败。主线已作机械风格修正，但原失败保留，后继验收未运行。
- `rcmg-labs-strict-r2`（阻碍）：主线 2026-12-03 报告 D 盘约 2.79 GiB，未达到原 12 GiB 构建准入，strict r2 未运行；不是检查通过。源码机械修正不能继承 r1 WASM 构建身份。
- `rcmg-standalone-pages-browser-r1`（通过）：独立local-validation导出的实际Pages站点，在嵌套项目路径下通过桌面实验、390px键盘、桌面目录、390px目录四场景；6个可视化链接均HTTP200并导航到可见锚点。API复用已存12-02产物，WASM为r1，不认证最新源码重编或公网发布。

## 示例入口

状态顺序：Rust 编译 / Rust 运行 / WASM 编译 / WASM 运行 / 交互 / 线上。

| ID / 标题 | 类型 | 直接模块 | 六阶段状态 |
| --- | --- | --- | --- |
| `cad_features` · 轮廓拉伸与网格输出 | `rust_example` | rcmg-cad | 通过 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `collision_detection` · 球、包围盒和二维 SAT | `rust_example` | rcmg-collision | 通过 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `geometric_constraints` · 几何约束残差 | `rust_example` | rcmg-constraints | 通过 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `math_advanced` · SVD、特征值与 LU | `rust_example` | rcmg-linalg | 通过 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `physics_simple` · 单刚体重力积分 | `rust_example` | rcmg-physics | 通过 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `robot_ik` · 三关节逆运动学 | `rust_example` | rcmg-robot | 通过 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `segment_pair_checked_measure` · 认证线段距离 CPU 测量 | `performance_probe` | rcmg-geometry | 未验 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `segment_pair_measure` · 三种线段距离入口 CPU 测量 | `performance_probe` | rcmg-geometry | 未验 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `polygon_public_profile` · 公开多边形三角化 CPU 测量 | `performance_probe` | rcmg-mesh | 未验 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `subdivision_profile` · Catmull–Clark 网格细分 CPU 测量 | `performance_probe` | rcmg-mesh | 未验 / 未验 / 未验 / 未验 / 未验 / 未验 |
| `rust_consumer` · 独立 Rust facade 消费者 | `rust_consumer` | rcmg-geometry, rcmg-mesh | 通过 / 通过 / 通过 / 未验 / 未验 / 未验 |
| `web_segment_pair` · 三维线段最近点实验室 | `web_lab` | rcmg-geometry, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `web_polygon` · 带孔多边形三角化实验室 | `web_lab` | rcmg-mesh, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `web-transform` · 齐次矩阵与点变换 | `web_lab` | rcmg-core, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `web-bezier` · 三次曲线与控制点 | `web_lab` | rcmg-curve, rcmg-core, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `web-bvh` · BVH 层次与区域查询 | `web_lab` | rcmg-spatial, rcmg-core, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |
| `web-roots` · 多项式实根隔离 | `web_lab` | rcmg-scalar, rcmg-ffi | 不适用 / 不适用 / 通过 / 通过 / 通过 / 通过 |

## 数据结构与算法模块

下表是原 Owner 的代表性入口导航，不复制算法实现、全仓符号索引或功能认证表。依赖模块使用 `support_modules` 记录；只有直接展示才进入 `example_ids`。

| 模块 / 层 | 公共数据合同 | 算法入口 | 直接示例 / 缺口 |
| --- | --- | --- | --- |
| [rcmg-simd](../../docs/modules/L0-platform/rcmg-simd.md) / L0 | F32x4 / F64x2 / I32x4 / U32x4 | 向量逐分量运算与平台分派 | **缺少直接示例** |
| [rcmg-gpu](../../docs/modules/L0-platform/rcmg-gpu.md) / L0 | GpuBackend / BufferDescriptor / BufferHandle | compute / batch_ops / kernels；后端须独立验收 | **缺少直接示例** |
| [rcmg-ffi](../../docs/modules/L0-platform/rcmg-ffi.md) / L0 | CVec3 / CVec4 / CQuat / CMat4；JS 平铺数组合同 | c_api / python / javascript；只适配原内核 | `web_segment_pair`, `web_polygon`, `web-transform`, `web-bezier`, `web-bvh`, `web-roots` |
| [rcmg-core](../../docs/modules/L1-core/rcmg-core.md) / L1 | XYZ / XY / XYZW / Mat2 / Mat3 / Mat4 / Quat；structure_catalog | 向量矩阵运算、图关系及身份/版本数据结构 | `web-transform`, `web-bezier`, `web-bvh` |
| [rcmg-scalar](../../docs/modules/L1-core/rcmg-scalar.md) / L1 | Interval64 / Expansion64 / Tolerance | 区间向外算术、polynomial 求根与认证数值 | `web-roots` |
| [rcmg-traits](../../docs/modules/L1-core/rcmg-traits.md) / L1 | VectorSpace / InnerProduct / Matrix / BoundingVolume / Topology | 接口与策略合同；不另持有算法实现 | **缺少直接示例** |
| [rcmg-linalg](../../docs/modules/L2-math/rcmg-linalg.md) / L2 | Eigen2 / Eigen3 / LUDecomposition3 / SVD3 / Jacobian3 | 矩阵分解、线性求解、秩分析与最小二乘 | `math_advanced` |
| [rcmg-calculus](../../docs/modules/L2-math/rcmg-calculus.md) / L2 | OdeOptions / OdeSample / OdeSolution / OdeEvent | diff / integrate / ode / autodiff / fourier | **缺少直接示例** |
| [rcmg-stats](../../docs/modules/L2-math/rcmg-stats.md) / L2 | Normal / Uniform / Poisson / MonteCarlo / ImportanceSampling | 分布、统计量及采样 | **缺少直接示例** |
| [rcmg-tensor](../../docs/modules/L2-math/rcmg-tensor.md) / L2 | Shape / Tensor（数据、形状、步长） | 索引、广播与张量运算 | **缺少直接示例** |
| [rcmg-geometry](../../docs/modules/L3-geometry/rcmg-geometry.md) / L3 | Point3 / Segment3 / AABB / Plane / Triangle3 | distance / projection / intersection / segment_pair / winding | `segment_pair_checked_measure`, `segment_pair_measure`, `rust_consumer`, `web_segment_pair` |
| [rcmg-curve](../../docs/modules/L3-geometry/rcmg-curve.md) / L3 | CubicBezier / QuadraticBezier / BSpline / NurbsCurve / CircleArc | 原生参数求值、微分、fitting / intersection / offset | `web-bezier` |
| [rcmg-surface](../../docs/modules/L3-geometry/rcmg-surface.md) / L3 | NurbsSurface / PlaneSurface / TrimmedSurface / TrimLoop | nurbs_differential / analysis / intersection / operations | **缺少直接示例** |
| [rcmg-mesh](../../docs/modules/L3-geometry/rcmg-mesh.md) / L3 | HalfedgeMesh / HalfEdgeMesh / PlanarPolygonVertex / PolygonTriangulationOptions | triangulation / constrained / subdivision / simplification / neighborhood | `polygon_public_profile`, `subdivision_profile`, `rust_consumer`, `web_polygon` |
| [rcmg-topo](../../docs/modules/L3-geometry/rcmg-topo.md) / L3 | BRep / TopoMesh / EdgeIndex / FaceIndex / PreparedParameterLoop | exact_brep / pcurve_domain / planar_arrangement / tessellation / validation | **缺少直接示例** |
| [rcmg-algo](../../docs/modules/L4-algorithms/rcmg-algo.md) / L4 | BooleanEngine / BooleanOp / MeshVertex / MeshTriangle | boolean / offset / fillet / mesh_processing | **缺少直接示例** |
| [rcmg-spatial](../../docs/modules/L4-algorithms/rcmg-spatial.md) / L4 | BVH / BvhIndex / PackedRTree / KdTree / OctreeIndex / DynamicAabbTree | 统一查询端口、构建、更新、遍历及工作预算 | `web-bvh` |
| [rcmg-optim](../../docs/modules/L4-algorithms/rcmg-optim.md) / L4 | BFGS / GradientDescent / NewtonMethod / LevenbergMarquardt | least_squares / constrained / local_refinement / solver_policy | **缺少直接示例** |
| [rcmg-collision](../../docs/modules/L4-algorithms/rcmg-collision.md) / L4 | Polygon2D / SATResult / PenetrationInfo / TimeOfImpact | GJK / SAT / EPA / ccd / broadphase / contact_manifold | `collision_detection` |
| [rcmg-constraints](../../docs/modules/L4-algorithms/rcmg-constraints.md) / L4 | GeometricConstraint / Constraint / SolverConfig / RigidBodyState | 残差、迭代求解、秩和冲突诊断 | `geometric_constraints` |
| [rcmg-game](../../docs/modules/L5-domains/rcmg-game.md) / L5 | Transform / PerspectiveCamera / OrthographicCamera / Frustum | animation / noise / pcg / sampling / ballistics | **缺少直接示例** |
| [rcmg-physics](../../docs/modules/L5-domains/rcmg-physics.md) / L5 | RigidBody / PhysicsWorld / Island / PhysicsMaterial | Integrator、积分、岛、休眠与物理世界调度 | `physics_simple` |
| [rcmg-cad](../../docs/modules/L5-domains/rcmg-cad.md) / L5 | Profile；api 专业子域与 structure_catalog | api / extrude / 精确特征、布尔、装配与交换格式 | `cad_features` |
| [rcmg-ai](../../docs/modules/L5-domains/rcmg-ai.md) / L5 | ICPResult / ICPReport / ICPTermination / PointCloudError | pointcloud 配准、法向与采样；可选 differentiable / neural | **缺少直接示例** |
| [rcmg-robot](../../docs/modules/L6-extensions/rcmg-robot.md) / L6 | Joint / JointType / KinematicChain / RobotJacobian | 运动学、动力学、RRTPlanner / RRTStarPlanner | `robot_ik` |
| [rcmg-bim](../../docs/modules/L6-extensions/rcmg-bim.md) / L6 | IfcEntity / IfcWall / QuantityItem / SpatialRelation | ifc_io / quantity / spatial | **缺少直接示例** |
| [rcmg-autonomous](../../docs/modules/L6-extensions/rcmg-autonomous.md) / L6 | GridMap / Waypoint / AStarPlanner / HybridAStarPlanner | planning / control / localization / mapping / perception | **缺少直接示例** |

## 路径与维护

`source.root=rcmg` 以独立库根为基准；在 Xor 源树中对应 `rcmg/`。`source.root=xor` 以 Xor 根为基准；独立导出时 `examples/oss-rcmg-*`搬入 RCMG 根的同名 `examples/`。原始验收附件留在 Xor，未假装随库分发。

`visual_url` 是部署站点根相对地址，可供 Pages 目录建立链接；有 URL 不等于已部署。所有线上状态仍须实际访问和交互证据。

从独立 RCMG 根执行；默认 `standalone` 只查本包，绝不回溯 Xor 祖先目录：

```text
python tools/examples_catalog.py check
python tools/examples_catalog.py summary
python tools/examples_catalog.py render
```

从 Xor 源树根执行时必须显式指定布局：

```text
python rcmg/tools/examples_catalog.py check --layout xor
python rcmg/tools/examples_catalog.py render --layout xor
```

独立导出不携带的 Xor 验收原件计为 `recorded_external`：保留历史状态和范围，但本机没有重新核验该证据。源文件、绑定、宿主与 Cargo 目标不能因此跳过。已带 `xor-export` 元数据的导出库禁止使用 `--layout xor` 借用外部文件。

校验器核对 workspace、Cargo example 目标、重复入口、源文件、模块关联、证据路径及摘要一致性。它不执行 Cargo，不推断编译/运行结果，也不修改算法。源码或构建身份改变后，由实际验收者更新对应 checks，不能自动继承旧结果。

新增示例先复用原数据结构和算法，以用户任务组合输入、输出、错误与交互；不要给每个函数另造一页。性能程序的 std::time/CLI 输出需要 Web 宿主适配，有界输入及 Worker 调度不能改变数值精度或用 JS 复制 Rust 内核。
