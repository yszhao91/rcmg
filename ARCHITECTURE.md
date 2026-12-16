# RCMG 模块化与能力所有权规范

当前版本规划：[0.2.0二维区域、剖分与对偶](docs/releases/0.2.0.md)，开发中且未发行；机器队列位于原审计JSON的`execution_policy.release_0_2`。0.1.0发行事实和算法逐项状态分别维护。

## 首个可靠Release执行范围（2026-12-10）

用户授权按成熟度建议顺序完成首个Release。沿本规范、主流审计JSON和示例catalog执行，
不新建平行能力账本。版本号在API收口后确定；不得将preview或Git推送冒充正式发行。

1. 修复P0五类正文：积分终止、Euler假成功、Sobol身份、GJK未知当无交、NDT/ICP占位及位姿；每项算法/示例/负控同节点，状态据证更新。
2. 收口数据Owner/公开API与旧offset，审查重复结构、错误、单位、预算、身份和真实消费者；禁止用删入口、删测试冒充算法修复。
3. 完成承诺范围的f64、Curve/AD和CAD适配；保留尚未验收候选，不抢签。
4. 按真实负载建立正确性、峰值内存、性能分布/回退门；无实测不得承诺性能。
5. 核对Rust/WASM/feature矩阵，正式JS/TS绑定与showcase区分，实际外部消费者验证。
6. 按依赖顺序打包、发布crates.io/npm，同一制品安装调用通过；源码/版本/许可/类型声明可追溯。
7. README/中英文/API/示例目录/变更记录从唯一事实源同步；案例有参数、种子、复杂情形、原回执及复制代码。
8. 多平台/浏览器CI、依赖审查、兼容与问题/安全报告流程完成，最后创建Release并核对各渠道。

0.1.0的原限定正确性、Owner/API、f64/Curve/AD、130mm八孔负载、平台与绑定范围已有分节点验收。
29个Rust包与npm正式0.1.0均已注册，官方归档、独立原生/full+fft/WASM及七接口运行通过，
消费者锁与官方归档校验和一致。中英文接入和分类示例由同一源码维护。
以上是本版本的有界交付范围；最终Tag与GitHub Release状态以公开发行记录为准，
不能由源码推送或测试数量推断整个算法库已经生产成熟。
初审108项；点云归集后补入原先遗漏的AI神经族，当前109项仍不是全部生产成熟证明。
DT/Voronoi、SDF/等值面等后续能力按同清单推进，不用页面数或测试数代替成熟度。


## 目标

RCMG 采用“实现唯一归属、稳定门面访问、领域只做适配、边界自动检查”的深模块架构。
模块化不等于把代码切成大量小文件。每项通用能力必须有唯一 owner crate，其他模块只能依赖或适配，禁止复制实现。

**首要架构原则：RCMG 的能力分类、层级组织和唯一 Owner 是 Xor/RCMG 全部可复用计算与算法引擎的权威基准。**
范围包括数学、几何、物理仿真、优化、机器人、过程生成、渲染/可见性、音频及其它可复用计算域；示例不构成封闭清单。新增能力、旧实现迁移和缺口补齐都必须先按表示、操作和领域分类，明确唯一 Owner、公共合同及宿主适配。
若分类或 crate 层级无法承载，先审查并补充 RCMG 架构、能力 Owner 登记和 crate 边界，再实现代码；不得因 Xor 已有调用方或 RCMG 尚无对应入口就把通用实现留在产品层。可复用完整引擎归 RCMG Owner；物理引擎可参考 Rapier、Jolt、PhysX，但 RCMG 物理内核必须由本库内部实现，不将这些引擎作为运行时依赖。引用/移植须记录版本、许可证、来源、平台、精度/单位、性能和生命周期。Xor 保留作者身份/历史、ECS/Actor 生命周期、产品策略、资源、设备和运行时装配，不复制通用计算。

**稳定数据合同是每个 RCMG Owner 的首要产物。** 先定义 RCMG 自有输入/结果/状态/身份/错误及量纲、合法域、所有权/生命周期、容量、更新和版本合同，再实现算法。产品 DTO 只能在适配边界投影到这些规范数据；不得将 Xor 组件类型带入 RCMG，不得重复定义语义相同的公用合同，也不得把单位留给调用者猜测。校验数据在边界完成，热路径只接受有效状态。

**数据结构必须覆盖真实场景，并先审查相互关系。** 新增结构要列明与原结构的继承/组合、借用/持有、引用身份、更新与派生关系；既有结构不足时在唯一 Owner 扩展，不按每个算法、宿主或数值精度再造一套。Rust 直接复用 `XYZ<T>`、`Quat<T>` 等泛型及原 `FloatScalar`；`XYZ<f32>` 与 `XYZ<f64>` 选择的是标量精度，不是两种需各自维护的几何模型。

| 数据角色 | 原有归属与合理关系 | 必须明确的场景合同 |
|---|---|---|
| 标量、复数、向量、矩阵与姿态 | Core/Scalar 的原类型供所有域组合使用；复数由Scalar统一采用通用`num-complex::Complex<T>`，不经FFT后端创建第二种类型 | 精度、量纲、坐标系、角度约定；窄化只在已声明边界发生 |
| 参数曲线、离散点列、曲面与网格 | Geometry/Curve/Surface/Mesh 各管原表示；采样网格从原几何派生 | 开放/闭合、参数域、连续性、采样误差、顶点/属性索引及接缝；UV参数不能默认为米距离 |
| 顶点/边/环/面/壳/体关系 | Topo 的拓扑引用指向所属几何；实例变换与共享定义分别处理 | 稳定身份、方向、外环/孔环、材料域、关联有效性和修改事务，不能从显示三角猜作者拓扑 |
| 长度站位、空间索引及其它准备缓存 | 原 Owner 从有效源快照派生，不能成为第二作者 | 缓存覆盖的源版本、借用或复制、修改后失效、内存与查询成本；样本索引只对原快照有效 |
| 物理、机器人、CAD等领域数据 | 在本域组合原几何、拓扑、数值与稳定引用 | 多形状/多实例、约束、状态/配置、事件与提交/取消；不复制通用类型和计算 |
| CLI/MCP、文件与WASM交换数据 | 末端适配原规范类型，运行内核保持同一份 | Schema/版本、序列化精度、错误与预算；显式映射宿主身份，显示数据不反向覆盖原数据 |

通用路径的结构与归属：`rcmg-curve::PolylinePath<'a, T = f64>` 是组合原 `XYZ<T>` 点列和派生米制累计距离的已验证路径，定义在 `crates/rcmg-curve/src/polyline/types.rs`，不是另一套向量或文档作者。`new`复制输入、`from_owned`接管已有Vec、`borrowed`借用不可变点列；累计距离由同一准备过程校验。作者变更后重建，样本段索引只指向该份路径快照，持久化身份/修订仍归宿主。铁路、闭合截面及RCMG CAD/Xor CAD路径阵列已改调用同一内核；入段/出段切向策略显式区分，闭合截面去掉重复接缝输出。UV修剪的参数折线、Topo图行走状态和显示点列职责不同，保留各自数据。验收范围见曲线README及Xor算法查重记录，不由归集源码推断全部产品、WASM或性能完成。

本页说明现行模块规则与后续结构规划，不是“全部依赖和实现已通过”的验收清单。机器规则由 [architecture 入口](src/architecture.rs)、[crate 分层规则](src/architecture/boundary.rs)和[能力 Owner 登记](src/architecture/capability.rs)维护；具体 API 查源码与 Rustdoc。示例/平台验收见[统一目录](docs/examples/catalog.json)，历史路线见[专业规划](RCMG_PROFESSIONAL_MATH_ARCHITECTURE.md)。

## 现行依赖门禁规则

### 复数与频域变换合同（2026-12-04）

- `rcmg-scalar::Complex<T>` 是规范复数入口，直接采用 num-complex 0.4.6 的通用值类型和数学操作；`re/im` 使用同一量纲，数值精度由T决定。Scalar保持no_std，数学函数使用libm；单独使用复数不引入FFT。复用成熟类型，不再自建相同字段/代数的包装。
- 一维复数频域变换归 Calculus，能力族登记 `FourierTransforms`。`FourierPlan`借用调用方复数切片、独占可复用scratch；方向由RCMG的`FftDirection`定义，正向负指数、逆向正指数，两者不归一化。有限输入可发生IEEE溢出，非有限值遵循传播；长度不符在修改前拒绝。预算只覆盖N/scratch元素数，不能冒充第三方planner总内存上限。
- `FourierScalar`只接受f32/f64；内部数值后端与其trait保持私有。RustFFT 6.4.1 的 `FftNum` blanket实现约束较宽，不能直接作为RCMG的浮点准入合同。[官方trait](https://docs.rs/rustfft/6.4.1/rustfft/trait.FftNum.html)、[通用复数类型](https://docs.rs/num-complex/0.4.6/num_complex/struct.Complex.html)；两库许可均MIT/Apache-2.0，具体版本以锁和验收记录为准。
- Xor保留采样率Hz、窗口/尾部、矩形窗及半谱除N的业务适配；FFT正文只有Calculus Owner。`xor-audio`与WASM原生消费者使用同一规范数据，依赖/feature变化、整数负控、往返精度、状态原子性及真实音频消费者分别验收后再登记完成。

| 层 | 职责 | 依赖规则 |
|---|---|---|
| Foundation | 标量、trait、SIMD 原语 | 只能依赖 Foundation |
| Core | 稳定值类型、错误、基础数据结构 | 只能依赖 Foundation/Core |
| Mathematics | 线代、微积分、统计、张量、通用优化 | 仅 Foundation/Core/Mathematics |
| Geometry | 图元、曲线、曲面、网格、拓扑、空间索引 | 仅 Foundation 至 Geometry |
| Algorithm | 约束、碰撞、通用几何算法 | 仅 Foundation 至 Algorithm |
| Domain | CAD、物理、机器人、BIM 等语义适配 | 仅 Foundation 至 Algorithm，禁止领域之间直接依赖 |
| Integration | GPU、FFI 外围集成 | 默认仅 Foundation/Core/Mathematics/Integration；仅 FFI 可额外消费 Geometry、rcmg-algo 和 rcmg-cad。任何登记层均不可依赖 FFI |

### FFI 是出站绑定，GPU 保持原依赖限制

`rcmg-ffi` 是末端 Integration 消费者。[Cargo 清单](crates/rcmg-ffi/Cargo.toml)的 `javascript` 特性按需启用几何、网格、曲线、空间、拓扑，以及 0.2 的 `rcmg-algo` 点集和 0.3 的 `rcmg-cad` 平面约束。后两项各自点名登记。CAD 提供原约束图、局部尺寸事务和诊断，FFI 仅负责索引、数组和生命周期。默认特性、C 和 Python 不因此启用草图求解器。

`rcmg-gpu` 和其他 Integration 包没有该例外，仍不能依赖 Geometry/Algorithm/Domain。所有已登记 crate 都禁止反向依赖 `rcmg-ffi`；根 facade 的可选装配不属于这里的子 crate 层级。规则防止算法内核反过来依赖绑定，不要求删掉真实绑定、复制算法或新增无意义适配层。

[依赖集成测试](tests/architecture_boundaries.rs)扫描实际清单，核对 FFI 消费几何层、Algo 和 CAD 的正向路径。负控遍历其它算法和领域库，禁止 GPU 借用相同例外，禁止所有子库反向依赖 FFI。

## 唯一能力归属

- 无量纲浮点常量的公共合同与原生f32/f64实现归`rcmg-traits`；Core/Scalar共同继承同一合同，保持现有Foundation依赖方向。公开调用与数值范围见[数值类型合同](crates/rcmg-traits/README.md)及[曲线参数合同](crates/rcmg-curve/PARAMETRIC_CONTRACT.md)。
- 标量容差、区间、展开式、认证数值原语只属于 `rcmg-scalar`。
- 稠密、稀疏、分块线性代数和线性求解只属于 `rcmg-linalg`。
- 自动微分、数值微分、积分、ODE/DAE 只属于 `rcmg-calculus`。
- 无约束、最小二乘、SQP、增广拉格朗日等优化只属于 `rcmg-optim`。
- 约束描述、通用约束图、LCP/NCP 只属于 `rcmg-constraints`。
- 认证几何谓词和基础相交只属于 `rcmg-geometry`。
- 曲线、曲面、网格、拓扑分别由 `rcmg-curve`、`rcmg-surface`、`rcmg-mesh`、`rcmg-topo` 拥有。
- 材料边界/CDT及网格显示三角化只由 `rcmg-mesh` 提供，CAD/拓扑只做适配；普通点集DT/Voronoi的邻近构造归 `rcmg-algo`，不重复Mesh CDT。
- 包围体层次、点邻域、正交范围、空间分割、动态宽相和参数域加速只属于
  `rcmg-spatial`；碰撞、CAD、BIM、物理和编辑器不得复制树结构。
- 离散网格的半边/邻接结构属于 `rcmg-mesh`；精确边界的 DCEL、平面排列和 B-Rep 关联属于 `rcmg-topo`。
  两者的几何表示及身份合同不同，不能因为都使用“半边”一词就合成一种存储，也不能据此允许复制同一通用操作。
  空间索引只能引用稳定 ID，不能成为权威拓扑。
- CSR/CSC/BSR、消元树、重排序和稀疏分解只属于 `rcmg-linalg`；约束模块只负责装配。
- 通用图存储与通用连通性内核归 `rcmg-core`；约束二部投影、DM 分解、DOF 和冲突解释归 `rcmg-constraints`。
  后者复用通用图能力，只增加约束语义。归属规则不证明旧实现已经全部完成归并。
- CAD 特征、B-Rep 文档、装配和制造语义只属于 `rcmg-cad`。
- 地形复用原有分层。参考体与局部框架的几何运算归 Geometry，层次索引和层次选择归 Spatial，三角网之间的同格网挖填积分归 Mesh 的 `measurement`，组合计算在 Algorithm 层。CAD 提供设计几何，BIM 记录工程语义，由消费者分别调用。设备、资源和文件调度属于宿主。`rcmg_geometry::geodesy` 复用双精度 XYZ 和坐标系，`rcmg_spatial::tile_hierarchy` 直接遍历经过验证的替换式包围球树。节点身份依附所在的树。该遍历不创建第二套宽相位后端。
  `select_focused` 默认仅用视锥和不透明内球分配请求优先级。只有完整子树包围球和全部视图都有保证时，宿主可用 `select_visible` 跳过所有视图均不可见且在近场保护距离（m）外的节点。正交或内球中的视点不启用切锥。完整空切面有效，独立碰撞和投影物需求归宿主。
  `select_progressive` 适合固定已绘内容祖先的宿主。每个可见分支只请求首个未就绪内容，无内容的分组可以穿过，独立分支可并发推进。缺失祖先但已有后代可用的消费者仍使用 `select_focused`。

### 按“表示”和“操作”分别分类 / Representations and operations

用户查找能力时要区分存什么、算什么和由谁维护。下表是现行 Owner 的查找方式，不是新增模块、完整 API 清单或能力通过证明；具体接口与限制以[子库说明](docs/modules/README.md)、源码和 Rustdoc 为准。

| 数据表示 / Representation | 典型内容 / Contents | 原 Owner / Existing owner |
| --- | --- | --- |
| 数值与值类型 / Numerical values | 标量区间、向量、矩阵、四元数；张量形状/步长和稀疏矩阵分别保留专用存储 | scalar、core、linalg、tensor；traits 只定义合同，simd 提供执行原语 |
| 几何 / Geometry | 点线面图元、参数曲线/曲面、离散网格 | geometry、curve、surface、mesh |
| 拓扑与身份 / Topology and identity | 环/区域/B-Rep、稳定句柄、图、快照和修订关系 | topo 管边界关联；core 管通用身份/图/版本 |
| 查询加速 / Query acceleration | 包围层次、点邻域、空间分块和动态宽相索引 | spatial；只索引外部对象，不接管作者数据 |
| 求解状态 / Solver state | 分解、残差、迭代、终止、误差/工作预算和约束投影 | linalg、calculus、optim、constraints；stats 管分布与统计采样 |
| 领域与绑定 / Domains and bindings | 碰撞查询；游戏、物理、CAD、AI、机器人、BIM、自动系统；GPU/语言边界 | collision 与各领域 Owner；gpu/ffi 只承担各自集成合同 |

操作另按 **构造/更新、求值/变换、距离/投影/包含/相交、分割/三角化/布尔/偏置、索引查询/遍历、数值求解、模拟/领域协调** 查找。一个操作可以消费多种表示；调用域只投影输入与专有规则，不复制公共算法。`push/pull` 等产品命令也必须沿此依赖关系追到真实公共内核，不能只在 CAD/UI 名下登记就停止审查。

审核每个入口时分别核对：可见 API 与 feature、数据所有权及单位/容差、输入域和退化、结果/错误/预算、独立参考结果、实际消费者、性能规模和分配、Rust/WASM/语言绑定、示例与线上状态。目录中的 `Available` 或实现类型字符串是登记声明，不代替这些验收。没有绑定或示例也不等于原 Rust 算法不存在。

Representations, operations, ownership, bindings and verification are separate axes. A catalog declaration is not a correctness or performance certificate. The existing source registries and example catalog remain authoritative; do not create parallel capability totals.

登记不是宽泛的 crate 标签。`CAPABILITY_BOUNDARIES` 必须分别登记矩阵分解、直接与迭代
线性求解、自动与数值微分、最小二乘、约束优化、网格三角化、B-Rep、CAD 精确建模、
交换、装配和制造等细粒度能力。多个细粒度能力可以属于同一个深模块 owner，但同一能力
绝不能出现第二个 owner。

### 核心结构能力规划矩阵

| 能力族 | 目标结构范围 | 唯一 owner | 规划记录状态 | 典型调用方 |
|---|---|---|---|---|
| 稳定身份 | 代际句柄、稳定键、版本迁移、名称映射 | `rcmg-core` | 部分具备 | 文档引用、持久命名、撤销重做 |
| 包围体层次 | Median/SAH/Spatial-split/LBVH/Wide BVH、BIH、OBB/k-DOP、TLAS/BLAS | `rcmg-spatial` | 部分具备 | 拾取、射线、网格距离、碰撞候选 |
| 度量邻域 | KD/Ball/VP/Cover/GNAT/BK Tree、近似邻域图、可插拔 metric | `rcmg-spatial` | 部分具备 | 吸附、点云、最近特征、配准、形状检索 |
| 正交范围 | R/R+/R*/Hilbert R-Tree、Quad/Oct/Loose-Octree、Range Tree | `rcmg-spatial` | 部分具备 | 工程图、框选、BIM、大场景 |
| 动态宽相 | Dynamic AABB Tree、SAP、Spatial Hash、Uniform/Hierarchical Grid | `rcmg-spatial` | 部分具备 | 拖动、运动装配、物理世界、多尺度对象 |
| 空间分割 | Plane/Solid BSP、cell/portal/PVS、分类树、空间单元邻接 | `rcmg-spatial` | 部分具备 | 布尔候选、剖切、点分类、可见性、分区加载 |
| 点定位 | Interval/Segment Tree、梯形图、Kirkpatrick、slab、层次绕数 | `rcmg-spatial` | 部分具备 | 区域命中、参数域定位、内外分类、扫描线 |
| 参数域加速 | Interval/span、Bezier clipping、NURBS patch hierarchy、双域包围 | `rcmg-spatial` | 部分具备 | 曲线曲面求交、投影、细分、误差界 |
| 空间排序 | Morton/Hilbert/Peano、Linear Octree、LBVH radix build | `rcmg-spatial` | 规划 | GPU 构建、缓存局部性、批处理、磁盘布局 |
| 时空加速 | Swept/Temporal BVH、时间区间树、4D BVH、kinetic certificates | `rcmg-spatial` | 规划 | 连续碰撞、机构扫掠、运动包络、时序事件 |
| 邻近剖分与约束三角化 | Delaunay/Voronoi、中轴、最近特征图；原子 PSLG 的约束三角化另归 Mesh | `rcmg-algo`（邻近构造）、`rcmg-mesh`（三角化） | 族覆盖待补；严格 PSLG 已有公开实现，不能统称尚未实现 | 网格生成、净空、偏置、采样 |
| 网格拓扑 | Half/Winged/Radial-edge、Corner table | `rcmg-mesh` | 部分具备 | 流形/非流形网格、邻接、局部编辑 |
| 实体拓扑 | DCEL、Euler B-Rep、cell complex、拓扑关联图 | `rcmg-topo` | 部分具备 | 区域、孔洞、实体、布尔与修复 |
| 通用图结构 | CSR adjacency、DAG、Union-Find、SCC、动态连通 | `rcmg-core` | 部分具备 | 依赖图、历史图、装配树、任务图 |
| 约束图结构 | 二部图、DM、块图、冲突超图 | `rcmg-constraints` | 部分具备 | DOF、区域求解、冗余、冲突修复 |
| 稀疏数值结构 | COO/CSR/CSC/BSR、消元树、超节点、AMD/ND | `rcmg-linalg` | 部分具备 | 草图、装配、机构、优化 |
| 超大模型层次 | 分页 B-Tree/R-Tree、chunk hierarchy、HLOD DAG、分块索引、预算缓存 | `rcmg-spatial` | 规划 | 超大装配、BIM、按需加载、远程协作 |

本矩阵保留结构族的规划范围，记录中的“规划/部分具备”不能覆盖源码的最新叶级状态，也不是全部后端的验收结果。已有实现须按原目录/API确认，不能因为缺少演示而判为未实现；列入目标也不代表已实现。不要求所有场景使用同一种后端。调用方提交 primitive 类型、数据分布、
查询组合、更新模式、内存预算和质量目标，由策略器选择实现；返回报告必须记录实际后端、
构建策略、维护动作和降级原因。

`rcmg-spatial::SPATIAL_STRUCTURE_CATALOG` 是空间子系统的细粒度算法目录。它覆盖已实现与
规划后端并明确成熟度，不能因为当前适配器只自动选择 BVH、KD-Tree 等少数后端，就把其余
结构遗漏在架构之外；也不能把目录中的 `Planned` 条目当作已完成实现。

源码中的 `architecture::RCMG_STRUCTURE_CATALOG` 是结构族、唯一 owner、权威性、更新模型和
成熟度的单一事实来源。`Authoritative` 结构参与文档事务与版本迁移，`Derived` 结构必须带
source revision 并可重建，`Workspace` 结构不得泄漏为持久 CAD 身份。

## RCMG SDK 与 Xor 宿主边界

RCMG 的定位是可独立使用的数据结构、数学、计算几何、物理仿真、约束求解与建模 SDK。高层的直接建模、参数化特征、装配和工程计算也属于可复用计算能力；不能把它们全部留在编辑器里，使外部用户只能使用向量和基础图元。缺少分类时按表示/操作/领域扩展架构和 Owner 登记。此边界不表示这些能力已经全部正确、完整或具有所有语言绑定。

依赖方向保持：**Xor 编辑器/运行时 → 最小宿主适配 → RCMG 领域 API → 公共算法及数据结构**。RCMG 继续零反向依赖 Xor 的 App、UI、ECS 和资源对象；不把 renderer 或 Three.js 变成计算内核的依赖。

| 现有宿主部分 | 目标职责 | 处理原则 |
| --- | --- | --- |
| `xor-math` | Xor 公共命名和确有必要的数据合同适配 | 类型映射及已有 RCMG 再导出可保留；通用计算、批量查询和有状态索引能力归 RCMG。迁移后只保留有明确价值的薄适配；无必要的纯转发随消费者迁移删除，不长期维持两套计算 API。 |
| `xor-cad` | Xor 的 CAD/XDM 编辑器集成 | 鼠标工具、面板、命令分派、项目服务及宿主事务留在 Xor；几何修改、求解、拓扑更新和可复用特征/装配计算由原 RCMG Owner 提供。按职责拆解混合文件，不整体搬入 SDK。 |
| `xor-culling` / 渲染相关数学 | 引擎可见性调度和设备集成 | 视锥构造/几何判定、通用批量查询归 RCMG；可见集合、引擎对象同步、遮挡查询资源和帧统计由宿主维护。 |
| `xor-physics` | Xor 的 ECS/运行时物理适配 | RCMG `rcmg-physics` 是仿真世界与可复用物理算法的唯一 Owner；Xor 保留 ECS/Actor 同步、产品事件、场景资产及固定步调度。当前生产后端使用 Rapier 0.32；RCMG 必须依照公开合同自行实现替代核心，禁止把 Rapier crate 或其源码搬入 RCMG 冒充内部实现。验收通过后 Xor 改为薄适配；在此之前保留生产路径，不以当前简化球体世界替代。流体、软体、破坏和车辆逐项按通用内核/产品系统分类。 |

## 物理仿真领域的 Owner 边界

- `rcmg-physics`（当前机器登记 `PhysicsDomain`）拥有可独立消费的物理世界、步进与集成层；刚体、关节、流体/软体和载具等公共仿真算法在此按能力分类。Rapier、Jolt、PhysX 只作为算法与架构参考，RCMG 内部维护原创实现，不通过 feature 引入为仿真运行依赖。
- `rcmg-collision` 拥有通用碰撞、距离与接触算法；`rcmg-spatial` 拥有空间候选索引。`rcmg-physics` 装配这些 Owner，不复制其中算法。
- **物理算法实现准入：先补齐 RCMG 规范数据合同。** 除已落地的刚体/基础形状合同，还须定义世界步进配置、稳定 Collider 身份与多形状/局部位姿、过滤/材质、查询请求与命中、持久接触/冲量、关节输入/状态，以及步进暂存、取消和发布边界；每个字段注明单位、合法域、所有权、预算和版本。Rapier 查询结构只用于核对语义，不能直接变成 RCMG API。合同与 Xor 消费者映射经审查后，才开始广相、窄相、求解器和世界替换。
- Xor 的 `xor-physics` 不整体迁入 RCMG，也不再拥有第二套通用物理引擎。它只保留 ECS/Actor 生命周期、Xor 组件与稳定 ID 的映射、固定步调度、事件总线和游戏/编辑器集成；其中已有数值与仿真核逐项迁入 `rcmg-physics` 或相应原 Owner。
- 当前 `rcmg-physics::PhysicsWorld` 是球体近似及简化地面模型，不能作生产通用碰撞后端；已落地的规范输入仍是第一片，不能称为完整物理数据模型。Xor 实际依赖 Rapier 0.32；完成上述合同后再在 RCMG 内部实现并验证替代内核，最后让 `xor-physics` 适配并移除 Rapier 运行依赖。未完成原生/WASM、行为合同和性能验收前保留现有生产后端，不把一个未验收的 crate 重导出包装成完整能力。

### 高层计算 API 必须能独立运行

- 几何/拓扑原语仍由 geometry、curve、surface、mesh、topo 负责，求解由 linalg/calculus/optim/constraints 负责；CAD 领域组合由 `rcmg-cad::api` 提供。不能把所有新能力塞进 core 或一个总 algorithms 文件。
- 独立调用应接收原有数学类型、借用几何、稳定引用和必要的建模上下文，返回几何结果、诊断以及身份演化/变更信息。文档级模型和特征关系可以由 RCMG 的建模领域维护；不接管宿主项目、窗口、选择状态和保存流程，不增加第二个权威几何副本。
- 一次建模计算可包含公共内核调用和领域规则，但不能要求先创建 Xor 窗口或加载完整引擎。宿主把同一结果接回原作者事务、撤销重做和渲染更新；绑定/CLI/MCP 同样调用原实现。
- `push/pull`、草图偏置、参数化重建和装配求解分别按实际合同审查。原生可调用、WASM 编译、JS/Python 可调用、交互示例和性能通过分别记录；接口名称不证明全部场景支持。
- 通用能力按原 Owner 单一实现，语义不同的精确 B-Rep、网格操作与近似方法保留不同合同。迁移核对精度/单位、退化/未知、预算/取消、稳定 ID、版本失效、借用/分配及真实消费者，不用同名包装掩盖成本。

完整 SDK 通过特性选择语言接口。0.3 候选的约束能力限于[有向弧与平面草图接口](docs/WEB_AND_RUST_USAGE.md)。新增 Owner 必须同步审查依赖方向、可选特性、独立打包和真实语言消费者。现有许可不扩展到其它算法或领域库。

### 对外按能力和工作流展示

源码归属、SDK 入口、用户问题导航和示例状态分别承担原职责。模块数量不作为能力强弱指标；每个能力条目链接原类型/API、适用域/限制、平台/feature、示例及数值/性能证据。约束、直接/参数化建模、装配应有明确入口，数据结构与它支持的操作也要可分别查找。

当前入口继续使用 `core`、`numerics`、`geometry`、`algorithmic`、`domain`、`platform`；27 个子库依旧各有唯一 Owner，不为展示另建一套实现。示例只登记原 `docs/examples/catalog.json`，一个案例可关联多个问题，但去重计数；不能把同模块的无关示例标成某个具体能力已展示。

示例需能复现输入、原核输出和调用代码，并明确误差/终止及测量范围。建模示例展示修改前后、拓扑/稳定身份变化；约束展示目标、DOF/残差和失败诊断；装配展示配合与运动结果。Three.js 可作为暂时显示后端，Rust/WASM 保持计算 Owner。尚无对应示例的能力继续明确列缺口。

本边界参考 2026-12-03 查阅的 [OCCT 8.0.2 模块概述](https://occt3d.com/dev/doc/overview/html/index.html)对 Foundation、Modeling Data、Modeling Algorithms 的划分，以及 [CGAL 6.2.1 概述](https://doc.cgal.org/latest/Manual/index.html)对几何内核、数据结构与算法的区分。采用适合现有 Rust Owner 的组织原则，不把参考产品的能力等同于 RCMG 已完成能力。

## 公共入口

应用代码优先通过根 crate 的稳定门面访问：

- `rcmg::core`
- `rcmg::numerics`
- `rcmg::geometry`
- `rcmg::algorithmic`
- `rcmg::domain`
- `rcmg::platform`

根 crate 只装配和导出，不实现算法。`prelude` 只放高频稳定类型，不做全量 glob 聚合。

## 新能力准入流程

1. 先判断能力是数学、几何、算法还是领域语义。
2. 在 `architecture::CRATE_BOUNDARIES` 中确认唯一 owner；没有 owner 时先扩展架构登记。
3. 通用算法进入 owner crate，领域 crate 仅实现输入输出适配和领域诊断。
4. 从根门面的规范路径导出，不在多个门面重复导出同一能力。
5. 新增内部依赖必须通过架构边界测试。

## 求解器边界

```text
领域问题描述
    -> 约束或残差模型
    -> 统一求解策略
    -> 数值线性化与线性系统
    -> 稠密或稀疏计算内核
```

领域层只声明问题特征、精度目标和终止预算，不复制 Newton、Gauss-Newton、LM、Dog-Leg、
QR、SVD 或有限差分。统一报告必须给出实际策略、终止原因、残差、秩、条件诊断和退化信息。

## 明确禁止

- 禁止在 CAD、物理、机器人模块中各自实现 LU、QR、牛顿法、Dog-Leg、三角化或认证谓词。
- 禁止为了规避依赖边界复制结构体和算法。
- 禁止领域 crate 之间直接调用具体实现；共享能力必须下沉到 Algorithm 或更低层。
- 禁止根 `lib.rs`、聚合 `mod.rs` 承载业务算法。
- 禁止只有类型重导出而没有唯一实现归属的“表面统一”。

## 门禁

从独立 RCMG 仓库根执行（下列是检查命令，不是本页声明已通过）：

```sh
cargo test --no-default-features --test architecture_boundaries
cargo run --manifest-path scripts/check_deps/Cargo.toml --target-dir target
```

在 Xor 根执行时，前者增加 `--manifest-path rcmg/Cargo.toml`，后者路径增加 `rcmg/`；复用已指定的主线 target，并先遵守 Xor 的构建空间准入。

门禁直接读取 `rcmg::architecture`，不得维护第二份层级或 owner 表。

## 基础结构与算法能力体系

### 治理目标

BVH、KD-Tree 只是空间查询后端中的两个成员，不能代表 RCMG 的基础结构能力。
RCMG 以“能力端口、策略描述、可替换后端、单一实现所有权”组织基础设施，禁止业务模块直接绑定具体结构，也禁止同一算法因 CAD、碰撞、机器人等不同场景被复制实现。

每个结构后端必须登记以下元数据：

- 稳定标识、所属域、所有权 crate、成熟度：Implemented、Partial、Planned、Experimental。
- 支持维度、标量类型、静态或动态、精确或近似、CPU 或 GPU、内存或外存。
- 建树、增量插入、删除、重构、refit、查询的复杂度和内存模型。
- 支持的能力端口、并发语义、确定性、序列化和持久化能力。
- 适用场景、禁用场景、退化条件、质量指标和基准数据集。

结构名称不是公共契约。调用方只能依赖能力端口，由 profile 和 selector 根据工作负载选择后端。

### 能力域与唯一所有权

| 能力域 | 主要结构族 | 唯一实现所有权 | 典型使用方 |
|---|---|---|---|
| 空间包围与层次 | AABB/OBB/k-DOP、静态 BVH、动态 BVH、SAH BVH、LBVH/HLBVH、Wide BVH、Quantized BVH、TLAS/BLAS | rcmg-spatial | CAD 选择、碰撞、光线查询、机器人环境 |
| 点与近邻索引 | KD-Tree、Balanced Box-Decomposition Tree、Ball Tree、Metric Tree、VP-Tree、Cover Tree、K-Means Tree、HNSW/近似近邻适配器 | rcmg-spatial | 点云、捕捉、配准、特征检索 |
| 区域与地理索引 | R-Tree、R*-Tree、R+-Tree、Hilbert R-Tree、Quadtree、Octree、Loose Tree、BSP | rcmg-spatial | 视口区域、二维布置、三维分区、BIM |
| 栅格与哈希 | Uniform Grid、Hashed Grid、Hierarchical Grid、Multilevel Grid、Sparse Voxel Octree、Voxel DAG、SDF/TSDF Block Index | rcmg-spatial | 动态宽相、体素、距离场、流体和粒子 |
| 区间与扫描 | Sweep-and-Prune、Interval Tree、Segment Tree、Range Tree、Fenwick Range Adapter、Event Queue | rcmg-spatial | 轴向宽相、参数区间、时间窗口、轮廓扫描 |
| 点定位与剖分 | Delaunay/Voronoi 邻接、Trapezoidal Map、Planar Subdivision Index、Arrangement Point Location | rcmg-spatial 管查询，rcmg-topo 管排列，rcmg-algo 管邻近构造；三角化归 rcmg-mesh | 草图区域、平面布尔、网格定位 |
| 参数域索引 | 曲线弧长表、NURBS Knot Span Index、曲面 UV Patch Tree、Trim Loop Index、参数域 BVH | rcmg-curve、rcmg-surface，索引后端来自 rcmg-spatial | 投影、求交、拾取、细分 |
| 拓扑关联 | Half-Edge、DCEL、Winged-Edge、Radial-Edge、Cell-Tuple、Generalized Map、Incidence Graph、B-Rep Adjacency | rcmg-topo | B-Rep、非流形、欧拉操作、区域识别 |
| 网格关联 | Vertex-Face/Edge-Face Adjacency、Corner Table、CSR Mesh Graph、Boundary Loop Table、Subdivision Stencil | rcmg-mesh | 修复、重拓扑、细分、有限元前处理 |
| 图与连通性 | CSR/CSC Graph、DAG、Union-Find、Dynamic Connectivity、SCC/Block-Cut Tree、Dependency Graph | rcmg-core（`GenericGraphStructures`） | 特征历史、装配图、拓扑岛、任务依赖 |
| 数值稀疏结构 | COO、CSR、CSC、BSR、Skyline、Profile Matrix、Symmetric Packed、Elimination Tree、Schur/KKT Block Layout | rcmg-linalg | 约束、优化、有限元、装配求解 |
| 约束结构 | Constraint Graph、Variable-Constraint Bipartite Graph、Jacobian Sparsity Pattern、Cluster/Decomposition Graph | rcmg-constraints | 2D/3D 几何约束、机构与装配 |
| 时间与运动 | Temporal BVH、Kinetic Tree、Trajectory Index、Time Interval Index、Event Calendar | rcmg-spatial 与 rcmg-physics 分层协作 | CCD、机构仿真、轨迹规划 |
| 外存与持久化 | B-Tree/B+Tree、LSM Adapter、Morton/Hilbert Page Index、Chunk Tree、Memory-Mapped Page Table | rcmg-core 提供存储端口，各域提供编码 | 超大装配、点云、BIM、流式加载 |
| 缓存与版本 | Generational Arena、Slot Map、Stable Handle Table、Versioned Snapshot、Copy-on-Write DAG | rcmg-core | 拓扑命名、撤销重做、并行重建 |

### 统一能力端口

以下为接口隔离的设计示意，不是可直接复制导入的现有 Rust API 清单。实际 trait、泛型参数及能力状态以原 Owner 导出为准。公共 API 应按查询语义拆分，禁止形成一个包含所有方法的巨型 SpatialIndex：

~~~rust
pub trait BoundsQuery<D> {
    type ItemId;
    fn query_bounds(&self, bounds: &D, out: &mut Vec<Self::ItemId>);
}

pub trait NearestQuery<P> {
    type ItemId;
    type Distance;
    fn nearest(&self, point: P, max_distance: Self::Distance) -> Option<Self::ItemId>;
}

pub trait RayQuery<R, H> {
    fn ray_cast(&self, ray: R, hits: &mut Vec<H>);
}

pub trait PairBroadPhase {
    type ItemId;
    fn overlapping_pairs(&self, out: &mut Vec<(Self::ItemId, Self::ItemId)>);
}

pub trait DynamicIndex<I> {
    type ItemId;
    fn insert(&mut self, item: I) -> Self::ItemId;
    fn update(&mut self, id: Self::ItemId, item: I);
    fn remove(&mut self, id: Self::ItemId) -> bool;
}

pub trait TopologyIncidence<E> {
    type AdjacentIter<'a>: Iterator<Item = E>
    where
        Self: 'a;
    fn adjacent(&self, entity: E) -> Self::AdjacentIter<'_>;
}

pub trait SparseLinearOperator<S> {
    fn rows(&self) -> usize;
    fn cols(&self) -> usize;
    fn apply(&self, x: &[S], y: &mut [S]);
}
~~~

端口必须满足接口隔离。一个后端可以实现多个端口，一个调用方只持有所需端口。跨 crate 复用通过 trait、descriptor 和 adapter 完成，不通过复制源码或反向依赖完成。

### 后端选择维度

selector 至少使用以下输入，而不是只根据数据量在 BVH 和 KD-Tree 之间二选一：

| 维度 | 关键取值 |
|---|---|
| 查询类型 | 范围、射线、最近邻、k 近邻、相交对、点定位、区间 stabbing、拓扑邻接 |
| 数据性质 | 点、线段、曲线、曲面 patch、三角形、实体包围盒、体素、轨迹 |
| 更新模式 | 完全静态、批量重建、refit、频繁移动、频繁增删、版本化快照 |
| 分布 | 均匀、聚簇、长薄、强重叠、低维流形、高维特征 |
| 结果要求 | 全量、首个、最近、排序、稳定顺序、近似容差 |
| 执行设备 | 标量 CPU、SIMD CPU、多线程、GPU、外存 |
| 质量目标 | 查询延迟、构建时间、更新成本、内存、确定性、精度 |
| 生命周期 | 单次临时、帧级缓存、文档级缓存、持久化资产 |

同一场景允许组合结构。例如 CAD 视口可使用对象级动态 BVH、B-Rep 面级静态 SAH BVH、曲线参数域区间树和屏幕空间哈希；大型装配可使用 TLAS/BLAS；约束求解可同时使用二部约束图、Jacobian 稀疏模式和块 Schur 结构。这不是重复实现，而是多个正交能力的组合。

### 场景 profile

以下是工作负载分类与目标要求，不代表每个同名 Rust 类型、自动选择策略或后端组合已经实现/实测。

- CadInteractiveProfile：稳定拾取顺序、像素容差映射、增量 refit、对象/子实体两级索引、拓扑稳定句柄。
- CadRebuildProfile：批量构建、确定性排序、精确包围盒、曲面参数域索引、可复现结果。
- CollisionDynamicProfile：动态 AABB Tree 或 SAP，优先更新成本和相交对吞吐。
- RayTracingProfile：SAH/LBVH、Wide BVH、TLAS/BLAS，允许 GPU 专用布局。
- PointCloudProfile：KD/Ball/Cover/HNSW 与 Morton 分块，按维度和精确度选择。
- RobotPlanningProfile：静态环境 BVH、动态障碍时间索引、配置空间近邻结构。
- LargeAssemblyProfile：外存分块、层级包围、按需加载、版本化索引。

profile 只声明工作负载和质量目标；selector 返回后端计划；factory 构造实例；telemetry 记录实际退化情况。业务模块不得自行编写基于数据量硬编码具体结构的分支。

### 复用与依赖规则

1. 一个算法只有一个所有权 crate。领域 crate 只能提供输入适配器和 profile。
2. rcmg-spatial 不依赖 CAD、碰撞、机器人或游戏；这些模块反向依赖空间能力端口。
3. rcmg-topo 管理关联语义，空间定位仍委托 rcmg-spatial，二者不得互相包含实现。
4. rcmg-linalg 管理稀疏存储和算子；rcmg-constraints 管理变量、约束、分解策略和求解流程。
5. GPU、SIMD、并行、外存是同一能力的后端，不得形成另一套公共语义。
6. descriptor、catalog、selector、factory、benchmark 使用同一稳定 ID，禁止字符串散落在业务代码。
7. 所有退化必须显式：不支持、近似、回退和重建都进入诊断，不得静默换算法。
8. 任何新结构先登记能力和所有权，再实现后端；没有 profile 使用证据的结构不进入默认装配。

### 实施门槛与顺序

- P0：完成跨域 catalog schema、稳定 ID、成熟度、能力端口和所有权检查。
- P1：补齐 CAD/碰撞必需后端：动态 BVH、SAH BVH、KD-Tree、R*-Tree、Loose Octree、Hashed Grid、SAP、Interval Tree、参数域索引。
- P2：补齐拓扑、约束和数值结构：DCEL/Radial-Edge、稳定 B-Rep 关联、动态连通、Jacobian 稀疏模式、块 CSR/Schur/KKT。
- P3：补齐大规模与异构后端：TLAS/BLAS、LBVH/Wide BVH、GPU adapter、外存 Morton/Hilbert 分块、Temporal BVH、近似近邻。
- P4：建立基准矩阵和自动 selector 校准；没有基准证据的策略不得标记为默认。

“已纳入架构”不代表“已完成实现”。文档、机器 catalog、公开端口、后端实现、基准、调用方集成六项全部完成后，能力才能标记为 Implemented。

### 结构组合而非单树选型

专业几何内核不存在一个可以替代全部结构的“总索引”。一次 CAD 操作通常同时依赖多种正交结构：对象级 TLAS/BLAS 或动态 BVH 管候选范围，曲线参数区间和 UV patch tree 管局部参数域，DCEL/B-Rep 关联管权威拓扑，约束二部图与 DM 分解管求解区域，CSR/BSR 与消元树管数值系统，revision DAG 与稳定句柄管增量失效和持久引用。

统一 selector 应返回组合计划，而不只是单个后端名称；当前公共计划类型为 `StructureSelectionPlan`。计划由多个带角色的后端组成，并记录：

- 权威结构、派生索引和临时 workspace 的所有权与 revision 关系。
- 每个查询阶段的候选生成、精确过滤、稳定排序和退化回退。
- 构建、refit、增量插删、重建、分页和缓存淘汰策略。
- CPU、SIMD、GPU、并行和外存后端之间的数据布局转换边界。
- 近似结果的误差界、认证结果的证明来源，以及所有静默降级的禁止条件。

叶级目录按唯一 owner 接入 `rcmg-scalar`、`rcmg-core`、`rcmg-linalg`、`rcmg-geometry`、`rcmg-spatial`、`rcmg-topo`、`rcmg-mesh`、`rcmg-algo`、`rcmg-constraints` 与 `rcmg-cad`。`rcmg-curve` 和 `rcmg-surface` 拥有曲线曲面语义数据，但参数索引后端唯一归属 `rcmg-spatial`，不得复制第二套目录或索引实现。所有根结构族都必须具备真实叶目录、交付状态和工作负载证据。

根目录与叶目录采用双向完整性门禁：叶后端必须引用存在且 owner 一致的根结构族；反向地，每个已经登记叶目录路径的根结构族也必须至少存在一个已实现、实验或明确规划的叶后端。空目录和“目录非空但遗漏某个根族”都会失败，禁止用其他相近结构代替缺失登记。
