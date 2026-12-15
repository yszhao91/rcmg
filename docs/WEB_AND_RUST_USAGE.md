# RCMG 独立 Rust / Web 使用边界

本页说明接入合同与复验方法；示例入口、完成度、待验项和实际运行证据统一维护在[示例目录](examples/catalog.json)，不从本页的命令推断已通过。


## 大模型调用与 MCP 回归

在 RCMG 源码根构建一次 `cargo build --manifest-path examples/showcase/Cargo.toml --bin rcmg-showcase-cli`。将构建所得可执行文件的绝对路径作为 MCP 客户端的 `command`，参数为 `["mcp"]`。默认独立构建的路径位于 `examples/showcase/target/debug`。如果定义了 `CARGO_TARGET_DIR`，使用该目录下的 `debug`。协议使用 [MCP 2025-06-18 stdio](https://modelcontextprotocol.io/specification/2025-06-18/basic/transports) 与 [tools](https://modelcontextprotocol.io/specification/2025-06-18/server/tools)。每行一条 JSON-RPC，先 initialize 和 notifications/initialized，再 tools/list 与 tools/call。工具只读，每次重新计算，不接受文件路径或脚本。

| 工具 | 参数样例 | 如何使用返回值 |
| --- | --- | --- |
| `rcmg_search` | `{"query":"三心拱"}` | 用 id 定位案例。空关键词列出所有原生案例，每页 12 条，按 next_offset 继续 |
| `rcmg_run` | `{"id":"civil-railway","parameters":{"height_m":7,"transition_m":3.1,"pile_stub_m":2.8}}` | 读两向半径、垫石外角边距、桩位和每个闭壳的体积 |
| `rcmg_describe` | `{"id":"civil-portal"}` | 读取单位、预设、可选字段范围和 Rust 来源 |
| `rcmg_run` | `{"id":"civil-portal","parameters":{"portal_type":"oblique","shoulder_ratio":0.48,"cut_slope":0.62}}` | 用 input 重放，读 summary.compound、parts 和 volume_m3 |
| `rcmg_constraint_help` | `{}` | 查询 57 种原生约束的字段，取 example 直接传给求解工具 |
| `rcmg_solve` | 使用下方任意组合输入 | 检查 converged、remaining_dof、redundant_equations 和 residual，按零起索引读取 entities |

```json
{
  "entities": [
    {"Point":{"x":4,"y":0,"z":0}},
    {"Point":{"x":-4,"y":0,"z":0}},
    {"Point":{"x":0,"y":-2,"z":0}}
  ],
  "fixed":[0,1],
  "constraints":[
    {"LockCoordinate":{"entity":2,"axis":"X","value":0}},
    {"LockCoordinate":{"entity":2,"axis":"Z","value":0}},
    {"ArcSagittaPoints":{"center":2,"start":0,"end":1,"sagitta_m":2,"branch":"Minor","plane_normal":{"x":0,"y":0,"z":1}}}
  ]
}
```

本例的弦长为 8 m，圆心纵坐标应为 −3 m。关系引用按实体数组从零编号。坐标、距离、半径用 m，角度用 rad，参数按原生域。自定义求解限 128 个实体、384 个标量、256 条约束，单曲线最多 128 个控制点，B 样条次数不超过 32。工具参数错误返回 isError，未收敛候选只用于诊断。传输限 128 KiB 一行，示例输入限 64 KiB，摘要限 256 KiB。需要显示网格时将返回的 id 和 input 传给原生 CLI。

[铁路圆端形实体墩](./examples/showcase-civil-railway.html) 可以用 `rcmg_search` 查询“铁路”，以 `rcmg_describe` 获取 `civil-railway` 的输入域和三个预设。`rcmg_run` 支持仅覆盖部分字段。墩身下部横宽和纵厚分别为 `body_width_m`、`body_depth_m`，`transition_m` 是内凹过渡的垂直高度，`pad_spacing_m` 量两块垫石中心的横向距离，`pile_stub_m` 是单根桩的展示长度，均以 m 计。垫石外角与圆端帽缘之间的平面最短距离为 `pad_edge_clearance_m`，单位 m。`geometry.tangent_joins` 统计实体模式默认隐藏的相切分界线。原始路径保留，页面可打开“显示相切分界线”查看。用返回的 `input` 补入 `"family":"railway"` 即可反序列化为 Rust 的 `CivilDesign`。

每个新增或修改的功能同时补齐 MCP 的发现、字段、合法域、单位、调用、诊断与重放测试。新增原生示例按目录自动进入工具，新增约束随原枚举生成字段表。独立 CI 执行 `cargo test --manifest-path examples/showcase/Cargo.toml --test mcp --test civil`，用真实进程逐预设验证搜索、描述和调用。未登记成原生示例的 Rust API、仅 Web 的入口和宿主写操作不计入此覆盖。

## 0.4.0 的有向弧和约束草图

`ConstraintSketch.addWeightParameter(value, minimum, maximum, fixed)` 新建正的无量纲标量。用 `curveWeight(curve, index, parameter)` 绑定有理二次曲线的中间权重（索引 1）或 NURBS 极点权重（索引从零起）。固定标量可驱动权重，释放标量可通过曲线上点反求。每个可动极点只占一个额外标量。用 `curveWeightValue(curve, index)` 读取结果。

`normalAxis(entity, axis)` 将圆或圆弧的单位法向绑定到有向线段，修改位置与半径仍需各自约束。每个可动法向占三个额外标量。用 `curveNormal(entity)` 取回 xyz。`curveDirection(curve, parameter, axis, alignment)` 使原生参数处的切向与线段方向对齐，支持 `same`、`opposite` 和 `any`。两种轴都使用 `addLine` 创建的起点到终点，长度以 m 计，方向无量纲。

`ConstraintSketch.equalAnglePoints(ids, branchA, branchB, normal)` 使用六个点下标，每组三个依次为起点、顶点和终点。两组分支分别选 `cw`、`ccw`、`minor` 或 `reflex`。坐标以 m 计，法向无量纲。射线长度必须大于 1e-8 m。

`ConstraintSketch.curveLengthRelation(a,b,ratio,offset_m)` 使用两个参数曲线下标，设定 A 的长度等于 B 的长度乘正比例再加差值（m）。比例 1 且差值 0 表示等长。直段使用 `addCurveLine`，有向圆弧使用 `addCircularArc`。MCP 中对应 `EqualAnglePoints` 与 `CurveLengthRelation`。

`projectCircularArc`、`splitCircularArc` 和 `trimCircularArc` 读取 Float64Array 的 12 项。依次为圆心、起点、终点（m）、法向（无量纲）的 XYZ。方向由 clockwise 指定，原生参数为 [0,1]。投影结果依次为 t、XYZ、距离 m、位置码（0 起点、1 终点、2 内点、3 等距双端、4 圆轴）。裁剪保留两参数间的原方向，分割输出两个 12 项弧，方向沿用输入。非法弧或参数抛出异常。

`intersectCircularArcLine` 为 Float32Array 的 XY 投影入口。第二条线由两端 XY 定义，域码 0 线段、1 射线、2 无限线。结果首项为未解决区间数，其后每个交点给出弧参数、线参数、XY、横截 0 或切向 1 或重合 2。只要存在未解决区间，空候选就不能证明无交。

```js
import { ConstraintSketch } from '@xort/rcmg/node'
const s = new ConstraintSketch()
try {
  const a = s.addPoint(-1, 0, true)
  const b = s.addPoint(1, 0, true)
  const center = s.addPoint(0, 0, false)
  s.arcRadii(center, a, b)
  const height = s.arcSagitta(center, a, b, true, 0.5)
  const first = s.solve()
  try { if (!first.converged) throw Error('initial solve') } finally { first.free() }
  const report = s.editLengths(Uint32Array.of(height), Float32Array.of(1.25))
  try { console.log(report.converged, report.remainingDof, s.pointsM()) } finally { report.free() }
} finally { s.free() }
```

草图求解采用 f32，长度 m，角度 rad，比例无量纲。每图最多 128 点、256 个实体、768 个原生标量和 512 条约束（含非固定点的平面锁）。建立等半径关系后再添加弧尺寸。弦长使用 distance。lineCircleTangent 和 circleTangent 为支撑线与支撑圆关系。fork 独立保存当前分支，返回值也由调用方释放。完整求解失败不改点，编辑失败整批回滚。diagnostics 每行给出全局约束索引、区域、方程数及残差，pointRegions 返回实体与区域索引对。局部报告只覆盖受影响区域。TypedArray 均为副本。

完整接口由版本化的 `wasm-api.json` 和随包声明核对。用本地生成的 tgz 执行 `npm install --offline ./xort-rcmg-0.3.0-rc.1.tgz`。Node 使用上面的同步入口，浏览器和模块 Worker 分别初始化 `@xort/rcmg/web` 后再调用。

### Release 4 开发分支的曲线配对

以下扩展使用 0.4.0 绑定。合并发行的 [R3 与 R4 内容](releases/0.4.0.md)包含迁移说明。

```js
import { ConstraintSketch } from '@xort/rcmg/node'
const s = new ConstraintSketch()
const v = (...xyz) => Float32Array.of(...xyz)
try {
  const arc = s.addCircularArc(v(0,1,0), v(-1,1,0), v(0,0,0), v(0,0,1), false, true)
  const spline = s.addBSpline(2, v(0,0,0, 1,0,0, 1,.5,0), v(2,2,2,5,5,5), v(1,.5,1), false, true)
  const a = s.addParameter(arc, 1, true)
  const b = s.addParameter(spline, 2.15, false)
  s.curveContinuity(arc, a, spline, b, 'G2', 'same')
  const result = s.solve()
  try {
    if (!result.converged) throw new Error(String(result.diagnostics()))
    const u = s.parameterValue(b)
    console.log(u, s.curveFrame(spline, u))
  } finally { result.free() }
} finally { s.free() }
```

- 上例 B 样条原生域是 [2,5]，求解后接点参数为 2。返回的三个 XYZ 分别表示位置 m、单位切向和曲率向量 1/m。法向和权重无量纲。奇点没有唯一的常规切向，查询会拒绝。
- `addPoint` 保持原平面策略，`addPoint3` 接受空间坐标。`pointsM()` 仅返回各点的 XY，与 `pointIds()` 一一对应。混合图只能用方法返回的全局索引引用实体，查询原参数使用 `entityState(id)`。所有索引必须是当前图返回的非负整数。
- 直接尺寸实体使用 `addLine/addCircle/addArc`。有限参数求值和连续性使用 `addCurveLine/addCurveCircle/addCircularArc/addEllipse/addEllipticArc/addParabola/addHyperbola/addRationalQuadratic/addBezier/addBSpline`。控制点按 XYZ 交错，每条样条最多 128 个。向量都用 Float32Array，平行距与两点对夹角的四个端点按 a0、a1、b0、b1 放在 Uint32Array。
- `curveContinuity` 支持 G0、G1、G2，切向可选 same、opposite、any。G0 只约束位置。G2 对比曲率向量，反向不翻转曲率。两条固定曲线即使可以相切也可能无法达到 G2。检查收敛状态后再提交。
- `curveControlPoint` 的选择器支持 start、end、center、rim、major、minor 和 control。仅 control 接受零以外的索引。结点向量保持固定。未显式绑定的权重及法向保留作者值。

## 架构与能力选择

27 个子 crate 仍共享原算法 Owner，不为 Web 复制数学或几何实现。根 `rcmg` 只提供分层 facade；根默认 `full` 保持不变，外部消费者应显式关闭默认并选择所需功能。

| 入口 | 责任与当前边界 |
| --- | --- |
| `core` | 基础类型、标量、接口；包含 x86 SIMD 的标量回退，不要求浏览器提供 x86 指令 |
| `math` | 数值、线性代数、微积分、统计、张量、优化 |
| `geometry` | 原数学依赖、几何图元、曲线、曲面、网格与拓扑 |
| `algorithm` | 原几何依赖、通用算法、空间查询、碰撞和约束；独立 Rust 示例选择此项 |
| `cad` / 其他领域 | 领域适配层仍公开；Rust WASM 编译与每项 API 的浏览器可运行性分别检查 |
| `platform-*` | GPU、SIMD、外部语言扩展，按 feature 选入；不由 Web 示例自动启用 |
| `rcmg-ffi/javascript` | 0.2.0已发行，保留原7函数，另含正式区域布尔/偏移/笔划、点集及同源对偶图。完整出站面归FFI的`wasm-api.json`，不是全库自动绑定 |

原数学公开类型、边界检查、来源身份、数值错误、取消与预算合同不因平台变化而放宽。宿主负责把业务单位统一后传入，算法和 JS 桥不偷偷把米、厘米互换。

## 独立 Rust 消费者

正式注册站依赖：

```toml
[dependencies]
rcmg = { version = "=0.4.0", default-features = false, features = ["algorithm"] }
```

0.4.0 包含 28 个 RCMG 自身包，复用已发布且源码未变的`rcmg-dxf@0.1.0`。上一版渠道与实际安装状态见[0.2.0 台账](releases/0.2.0.md)。独立注册消费者不含path、git或patch；下文path示例仅用于源码仓库开发。

Xor 源码树中的 `examples/oss-rcmg-rust` 是独立 workspace，不继承 Xor 的依赖。它通过根 facade 调用原 checked 线段最近点和带孔三角化，核对真实平方距离 4、8 个三角形、材料面积 12。

源码树使用本地依赖：

```toml
rcmg = { path = "../../rcmg", default-features = false, features = ["algorithm"] }
```

独立源码仓库为 [yszhao91/rcmg](https://github.com/yszhao91/rcmg)。使用 Git 依赖时，将 `path` 替换为该仓库的 `git` 地址，并固定经过验收的 `rev`；具体提交和发布状态由发布记录维护。若示例导出到独立 RCMG 仓库 `examples/oss-rcmg-rust`，本地路径改为 `../..`。Git 可使用 workspace path 依赖；crates.io 发布仍需逐依赖发布、校验许可与版本，不由 repository 元数据自动完成。

## JavaScript 入口

### 0.2正式绑定合同与0.1的区别

0.2.0包含10函数、11个拥有型结果/选项/图类和5枚举；这些是出站符号分类，不是26种算法。
唯一清单为[FFI出站合同](../crates/rcmg-ffi/wasm-api.json)。npm装配器同时检查Web/Node生成声明，
拒绝遗漏类、枚举或暗增未审核导出。ESM/CJS转发同一Node实例；Web仍须异步初始化。
候选真实tgz已离线安装，Node三入口、严格ES2022 TypeScript及编译后运行、Vite根/子路径与
390px浏览器主线程/独立Worker通过。拥有型对象用`free`释放，`take*`只转移一次，getter复制。
生成声明原字节保留；包类型入口引入标准Disposable库，实测TypeScript5.9.3，不自造类声明。
0.2.0已通过真实注册安装、宿主CLI/MCP/历史验收及性能测量；P95/P99额外成本未全部达到25%目标，具体分布见性能报告。渠道记录以[版本台账](releases/0.2.0.md)为准。

### 保留的七个基础函数

0.4.0 注册后使用 `npm install @xort/rcmg@0.4.0`。上版 0.2.0 注册站制品的159文件与上传原件一致，独立安装、Node ESM/CJS、严格TypeScript及运行、Vite根/子路径/390px和独立Worker通过。浏览器初始化见[中英文README](../README.md#npm)；下列是保留的七个基础函数，新增材料域与对偶接口见后文，不把演示ABI当通用SDK。

`rcmg-ffi` 使用可选 `wasm-bindgen = 0.2.118`，由 `javascript` feature 选入；具体计算依赖以该 crate 的 manifest 为准，Python 与 NumPy feature 不被连带启用。绑定只把数组变成原公共类型，调用原内核，再把结果或错误交回 JavaScript。已发行0.1的7个命名导出如下；当前源码新增合同另见上节，参数顺序、输出布局和异常准入的权威入口是 [javascript.rs](../crates/rcmg-ffi/src/javascript.rs)。

- `segmentClosestPair`：12 个 f64 端点分量和 4 个容差分量，返回两个参数、两个原坐标最近点、真实平方距离保守区间及坐标误差界。数值域/精度拒绝会抛异常，不能按未相交处理。
- `triangulatePolygon`：平铺 f64 XY、累计环末索引、长度容差和工作预算。外环在先，后续为孔；返回原点索引三元组。原内核的错误和停止继续传出，不返回空网格伪装成功。
- `transformPoints4`：列主序 4×4 矩阵与平铺 XYZW，返回同布局；不自动执行透视除法。
- `sampleBezier3`：四个 XYZ 控制点和 [0,1] 参数，复用原 f64 NURBS 求值并输出平铺 XYZ；不是通用 NURBS 作者或编辑接口。
- `queryBvh`：平铺包围盒及查询盒，输出原树节点、命中原输入 id 和查询统计。原 BVH 是 f32；f64 传输坐标须精确往返 f32 且绝对值不超过 f32::MAX/4，最多 4096 盒，不能宣传为 f64 BVH。
- `isolatePolynomialRoots`：升幂系数、闭区间、容差和深度，返回原实根隔离报告；深度限制不能当成已收敛，受限区间仍可能含多个根。
- `samplePolynomial`：复用原多项式求值；与根隔离共同限制为最多八次。采样和矩阵/Bezier 批次最多 65536 点，工作预算仍必须满足。

`examples/oss-rcmg-web` 是可不依赖 npm 运行的消费者，提供浏览器模块加载、6 类可视化实验和 Node WASM 验收。基础页覆盖真实距离/带孔三角化，labs 覆盖矩阵、Bezier、BVH 和多项式；根隔离与多项式采样共用一个实验，不能把 7 API 和 6 实验混作同一覆盖分母。生成的 `pkg` 与 `pkg-node` 不作为源码提交。npm 包与静态 Pages 的验收/发布状态分别维护，不能从本页命令推断已经上线。

数组传输会复制到 WASM，结果也会跨边界复制；不宣称零拷贝。算法同步执行，预算是高层工作项，不是毫秒、机器指令或完整内存上限；三角化后端一次插点/约束操作和 BVH 构造不可细粒度中断。大任务由宿主放入 Web Worker，并管理任务与资源寿命。Python 的 NumPy/PyTorch 路径也不能称端到端零拷贝：当前 PyTensor 转换使用 from_slice/to_vec。

## 平台边界与待验项

| 能力 | 边界 |
| --- | --- |
| Rust `wasm32-unknown-unknown` | 编译可链接不表示所有 std API 可运行；浏览器执行须独立记录 |
| BIM 文件读写 | `ifc_io` 的 `std::fs` 路径入口不能直接访问浏览器文件；宿主需提供数据后使用内存接口，不宣称本轮已补齐所有内存 IO |
| CAD 序列化/网格路径读取 | 路径 IO 属宿主；参数计算、内存格式与路径 API 分开验收 |
| CAD DXF | Xor 中依赖 `vendor/cadcraft-dxf`；独立导出必须带原许可闭包并调整该唯一依赖路径，不能缺库发布 |
| Python/NumPy/C ABI | 与 JavaScript 为不同调用面；Python 依赖宿主 Python，不是浏览器能力 |
| Python 张量与NumPy适配 | 已修复为原非泛型f32 Tensor及PyO3/numpy 0.29 API；独立wheel安装、非连续/Fortran布局逻辑复制及所有权合同通过，Linux/Windows/macOS实际加载验收。不是零拷贝或全库Python绑定；PyTorch三项仍未实测，未发布PyPI包 |
| `rcmg-gpu` | `wgpu_impl::WgpuDevice` 是真实可选 wgpu 0.19 入口；未实现CUDA/CANN后端的构造和操作明确拒绝，已删除重复占位WgpuBackend。同步构造/阻塞读回未形成已验浏览器入口，不签GPU加速性能，详见[GPU 说明](../crates/rcmg-gpu/README.md) |
| `rcmg-simd` | x86/x86_64 使用原 SSE 路径；其它目标含 WASM 是标量回退，不宣称 NEON 或 wasm simd128 指令加速 |
| 全库 JS API | 不自动绑定；按 `rcmg-ffi` 实际导出与示例目录检查每项覆盖。新增桥接仍调用原 Owner，未验接口不计入已可运行示例 |
| `no_std` | 某些子库支持不等于根 facade 全功能支持；本轮目标是 Rust native 与 Rust/WASM，不替代 no_std 专项 |

## 如何判断能力是否已经存在

| 维度 | 可用依据 | 不能据此推导 |
| --- | --- | --- |
| 源码/API | 模块真实公共导出、类型和实现正文 | 类型名或占位成功返回不证明算法有效 |
| Rust Native | 对应输入、数值 oracle 与原始运行结果 | 本地测试通过不等于 Web 已运行 |
| FFI | 明确导出的 C/Python/JS 接口及数据布局 | Rust 方法不会自动全部暴露给 JS |
| Web | 真实 WASM 加载、调用、浏览器交互与失败恢复 | 可编译、Node 通过或借用 JS 算法不替代浏览器证据 |
| 现有证据 | [示例目录](examples/catalog.json)的每项检查和日志 | 无演示不等于 Rust 未实现；目录不是全算法符号清单 |

## 验证矩阵

由主线统一 target 和 Cargo，Xor 内必须先执行原构建空间准入，显式 `CARGO_INCREMENTAL=0`。以下命令从 Xor 根运行；独立 RCMG 导出中把 `rcmg/Cargo.toml` 改为 `Cargo.toml`。

```powershell
cargo check --manifest-path rcmg/Cargo.toml -p rcmg --no-default-features --features geometry --lib
cargo check --manifest-path rcmg/Cargo.toml -p rcmg --no-default-features --features algorithm --lib
cargo check --manifest-path rcmg/Cargo.toml -p rcmg --no-default-features --features geometry --lib --target wasm32-unknown-unknown
cargo check --manifest-path rcmg/Cargo.toml -p rcmg --no-default-features --features algorithm --lib --target wasm32-unknown-unknown
cargo check --manifest-path rcmg/Cargo.toml -p rcmg --no-default-features --features cad --lib --target wasm32-unknown-unknown
cargo test --manifest-path rcmg/Cargo.toml -p rcmg-ffi --features javascript --lib
cargo test --manifest-path examples/oss-rcmg-rust/Cargo.toml
cargo check --manifest-path examples/oss-rcmg-rust/Cargo.toml --lib --target wasm32-unknown-unknown
cargo build --manifest-path rcmg/Cargo.toml -p rcmg-ffi --features javascript --target wasm32-unknown-unknown
```

再以匹配依赖的 `wasm-bindgen 0.2.118` 生成 `--target web` 与 `--target nodejs` 包，执行 Web 示例 README 的 Node/浏览器核对。Native 单测、WASM 编译、Node 执行、浏览器执行、导出仓库 Git 消费必须分项记录。上述是验证命令，不是已通过的声明。

参考：Rust 官方 [wasm32-unknown-unknown 平台说明](https://doc.rust-lang.org/rustc/platform-support/wasm32-unknown-unknown.html) 明确 std 文件/线程限制；wasm-bindgen 官方 [无打包器的 Web 模块加载](https://wasm-bindgen.github.io/wasm-bindgen/examples/without-a-bundler.html) 定义 `--target web` 的异步初始化方式。本轮依赖版本以锁定的 0.2.118 为准。


## 0.2平面材料布尔 / Formal material API

**Rust与npm均已交付0.2.0。** 正式接口`polygonBoolean`，
使用与本次源码匹配的生成包；不能给已安装的npm0.1.0直接调用。Rust使用原Topo规范类型/API，
此绑定只转换数据，不增加另一套布尔核。演示在分类侧栏的“平面区域与网格生成”中，四操作各有独立页。

```ts
import init, * as rcmg from './pkg/rcmg_ffi.js';
await init();
const options = new rcmg.PlanarBooleanOptions(1e-9); // m
options.operation = rcmg.PlanarBooleanOperation.Difference; // A−B
try {
  const result = rcmg.polygonBoolean(
    new Float64Array([0,0, 2,0, 2,2, 0,2]), new Uint32Array([4]),
    new Float64Array([1,1, 3,1, 3,3, 1,3]), new Uint32Array([4]), options);
  try {
    const xy = result.coordinates; // getter copies; remains valid after result.free()
    console.log(xy, result.regionEnds, result.ringEnds, result.sourceEdges);
  } finally { result.free(); }
} finally { options.free(); }
```

输入为原生f64米制平铺XY，每环用累计顶点数分界，不重复首点；空输入合法，非空环至少三点。
`subject_fill/clip_fill`使用`PlanarFillRule`四种规则；不会自动翻转或重写作者输入。
计数选项要求`0..=u32::MAX`有限整数，负数、小数、非有限和超界直接拒绝，不经u32 ABI回绕。
`max_work`是Topo工作项，`max_intermediate_records`是每中间表记录上限；它们不是毫秒或内存上界。
`max_output_bytes`单独约束六个输出TypedArray总字节，不包括输入传输、内核暂存及getter副本。

| 结果 | 布局与单位 |
|---|---|
| `coordinates` / `ringEnds` | f64 XY(m)；每环累计顶点数 |
| `regionEnds` | 每区域累计环数；外环CCW，随后孔环CW |
| `edgeSourceEnds` | 每条输出有向边的累计来源数；边顺序与平铺顶点一致 |
| `sourceEdges` | 每来源`[operand0=A/1=B, contour, edge]`；保留共边全部来源，不只取首项 |
| `sourceParameters` | 每来源`[start,end]`原边参数；反向来源可递减 |
| `estimatedAreaM2` / `workUnits` / `outputBytes` | 原核面积估计m²、布尔工作项、输出数组字节；显示三角化另计 |

这些序号只属于本次输入快照，不是跨编辑永久ID。getter均返回独立副本；结果对象释放后副本有效，
对象自身再访问会拒绝。布局/选项/预算/数值失败抛出异常，不返回半份或空成功；合法空结果仍正常返回。
同步调用适合有界输入；大计算放Worker。此节点不宣称已具备正式异步/可取消Worker接口。

**English.** The source-only0.2 development binding calls the existing Topo owner. Published npm0.1.0
still has seven functions. Use matching generated JS/WASM/types. Coordinates are f64 metres;
rings and regions use cumulative ends. Every directed output edge preserves all operand/contour/edge
sources and native parameters. TypedArray getters copy: snapshots survive `free()`, the freed object
does not. Counts must be finite unsigned32-bit integers; invalid counts never wrap/truncate.
Kernel work, intermediate records and packed output bytes are separate budgets, not realtime or
whole-process memory guarantees. Empty material is a valid success; rejected inputs throw.


## 普通二维Delaunay对象 / Formal Delaunay objects

此处使用本次源码生成的JS/WASM/d.ts，不是npm0.1.0新增了接口。Rust语义与数值域统一见[Algo规范说明](../crates/rcmg-algo/README.md)，不在绑定层另起一套算法。

```ts
import init, * as rcmg from './pkg/rcmg_ffi.js';
await init();
const options = new rcmg.DelaunayOptions();
const graph = new rcmg.DelaunayGraph(
  new Float64Array([0,0, 2,0, 0,2]), new BigUint64Array([10n,20n,30n]), options);
options.free();
try {
  const update = graph.insert(18446744073709551615n, 0.5, 0.5);
  console.log(update.mode, update.before, update.after); // BigInt revisions
  update.free();
  console.log(graph.nearestSources(0.5, 0.5, 16)); // output ID count budget
  const snapshot = graph.snapshot(1024 * 1024); // packed array bytes only
  try { console.log(snapshot.coordinates, snapshot.sourceIds, snapshot.oppositeHalfedges); }
  finally { snapshot.free(); }
} finally { graph.free(); }
```

| 合同 | 行为 |
|---|---|
| 身份输入 | 构建用`BigUint64Array`；编辑用`bigint`，原值须`0..=2^64-1`。负数/溢出BigInt、Number/字符串拒绝，不能ABI截低64位 |
| 计数选项 | `max_sources/max_sites/max_work/max_local_star_degree`有限u32整数原样校验；策略`Incremental/AxisSorted/Bulk` |
| 构建/编辑 | `new DelaunayGraph/insert/movePoint/remove`直接调用Algo；编辑回执mode为0无变化/1来源/2局部/3重建，before/after是BigInt |
| 最近邻 | `nearestSources(x_m,y_m,max_source_ids)`先检查返回来源数量再复制；空图返回空数组，非法输入/容量不足抛异常 |
| `coordinates` | Float64Array平铺XY(m)，每站点两值；派生几何±0规范化，作者原值仍归Rust Owner |
| `sourceEnds/sourceIds` | Uint32Array累计来源数；BigUint64Array组内原身份递增，不能塞入JS Number |
| `edges/triangles` | Uint32Array平铺点号，每边2值、每个CCW三角3值 |
| `oppositeHalfedges` | 每三角侧`3*face+side`的相反侧号，边界`4294967295`，不是点号 |
| `hull/dimension` | 平面CCW点号；线维仅两端点、单点仅一点；维数0空/1点/2线/3面 |
| 输出容量 | `snapshot(max_output_bytes)`限制一份完整返回数组字节，不含Owner/中间索引/重复getter副本；`outputBytes`给实际值 |
| 生命周期 | 所有快照getter返回独立副本。编辑/释放图或结果对象不改写既有TypedArray；free后对象本身不可再访问。没有可跨图/跨修订编辑的关系索引 |

独立点集编辑演示在Worker持有正式`DelaunayGraph`。主线程只映射显示坐标/10 CSS像素命中检查，最近站点查询仍走Owner；加点/移动/删除不是JS三角化。取消终止该Worker，保持最后接纳的作者/操作与图；下一操作在新epoch重放后继续，旧请求不能覆盖新结果。页面预设生成最多512点，演示限制不等于库容量或大场景性能证明。图的原生同步调用内部不能被Worker消息中断。

**English.** The generated TypeScript surface uses `Float64Array`, `BigUint64Array`, `bigint` and owning WASM classes. Invalid IDs never wrap. Snapshot getters copy, and copies outlive `free()`. Array indices and revision numbers are not cross-graph editing handles. Packed output bytes, returned source counts and kernel work are separate budgets. The focused Worker demo replays accepted author operations after cancellation under a new epoch; stale replies are rejected. Its512-point UI cap is not a general library limit. Source-only0.2 development APIs remain separate from published0.1.0 registry packages.

## 同源Voronoi与有限域 / Voronoi dual and clipped domains

以下为0.2正式接口，使用`@xort/rcmg@0.2.0`；0.1.0不含这些入口。
Rust直接使用`Delaunay2::voronoi()`借用同一Owner；`cell(id)`复用原来源与邻域。
`snapshot(max_records)`返回唯一primal和对应外心/对偶/单元关联；不能把临时索号当跨修订ID。
`cell.clip_to_domain(&domain, PolygonOptions, control)`支持凹域、孔和多片，
其中domain沿`subject_fill`，内部凸裁剪环固定NonZero。域外站点仍参与最近区域竞争。
Geometry只负责原支持约束、精确判侧及带区间的舍入构造，Topo独占凸裁剪及材料布尔。

```ts
import init, * as rcmg from './pkg/rcmg_ffi.js';
await init();
const graphOptions = new rcmg.DelaunayOptions();
const graph = new rcmg.DelaunayGraph(new Float64Array([0,0, 2,0, 0,2]),
  new BigUint64Array([10n,20n,30n]), graphOptions);
graphOptions.free();
const dual = graph.voronoi(4 * 1024 * 1024);
const primal = dual.takePrimal(); // 仅转移一次
console.log(primal.coordinates, dual.vertices, dual.edgeKinds, dual.zeroLengths);
primal.free(); dual.free();

const clipOptions = new rcmg.VoronoiClipOptions();
clipOptions.tolerance_m = 1e-9;
const cell = graph.clipVoronoiCell(10n,
  new Float64Array([-5,-5, 5,-5, 5,5, -5,5, -1,-1, 1,-1, 1,1, -1,1]),
  new Uint32Array([4,8]), clipOptions); // 奇偶规则：第二环为孔
const material = cell.takeMaterial(); // 同一PlanarRegionResult，不再造材料域格式
console.log(material.coordinates, material.ringEnds, material.regionEnds,
  cell.constructionError, cell.neighborSources);
material.free(); cell.free(); clipOptions.free(); graph.free();
```

| 合同 | 行为 |
|---|---|
| 对偶几何 | `edgeKinds`为0有限段、1射线、2整线；顺序一一对应primal.edges。有限段端点在`edgeVertices`，射线只用首索号，整线两索号为u32::MAX |
| 无界/退化 | 射线用外心与`edgeDirections`、t≥0；整线用`lineOrigins/edgeDirections`、t为实数。共圆真实零长边显式标记，不用jitter或舍入外心是否相等猜测 |
| 顶点精度 | `vertices`是f64估计，`vertexBounds`每点xmin/xmax/ymin/ymax包围，`exactPaths`只说明是否精化；精确判号不等于精确代数坐标 |
| 单元关联 | `cellEnds`分段索引`incidences`，每项两个u32为边号/反向标记；`cellKinds`0全平面、1无界、2有限。空图、单点和共线集合不伪造闭环 |
| 裁剪精度 | `constructionError`为凸构造最大坐标包围半径，超过显式`tolerance_m`拒绝；它不是最终布尔总误差证书。Topo仍保原材料容差合同 |
| 裁剪来源 | 材料边来源operand0指domain，operand1指`enclosureCoordinates`。`incomingConstraints`把每凸入边映回框边或`neighborSources`原身份；附`enclosureBounds` |
| 预算 | `VoronoiClipOptions`分别限制域输入、邻域/中间表、累计工作和全部返回数组字节；各种JS数量先验证原Number再转u32。原图/构造/最终域不各自重置同一工作预算 |
| 所有权 | `takePrimal/takeMaterial`各只转移一次，重复调用拒绝。其它数组getter为副本，free/编辑后副本有效；原图没有对偶的第二份作者 |

八个独立页面分别展示对偶、共圆、共线、框域、孔域、断开片、域外站点和大平移。
主线程只绘图和映射鼠标；正式计算在同一Worker图。裁剪演示限制128站点、总计200万高层工作与4MiB返回数组，
每区域显示三角化另调用原Mesh，另计其预算；这些是演示限制，不是库的全域规模证明。
彩色区是实得材料，灰框是显示窗口，无界方向绘制长度不充当真实有限端点。

**English.** The Voronoi view borrows the same Delaunay owner, identities and revision. Bounded segments,
outward rays, infinite lines and exact cocircular zero-length dual edges remain distinct. Coordinate
estimates carry outward interval bounds; certified signs are not exact coordinate constructions.
Finite concave/holed domains reuse the Topo material kernel and may yield disconnected pieces.
Source provenance and cumulative work survive the convex/material stages. `takePrimal()` and
`takeMaterial()` transfer ownership once, while getters copy. The eight focused Worker demos expose
editable points, seeds, domain sizes and tolerances; they do not certify every input or hardware.

## 正式闭材料偏移和线笔划 / Material offset and polyline stroke

以下为0.2正式接口；0.1.0不含这些入口。Rust继续直接使用
`rcmg_topo::polygon::offset_polygons/stroke_polylines`和原`StrokeOptions/PolygonOptions`，
不另建内核。正偏移外扩材料/缩小孔，负偏移内缩材料/扩大孔，零偏移只正规化；
开放/闭线笔划按正半宽生成带，闭线为环带，重叠/自交区域合并而非重复算面积。

```ts
import init, * as rcmg from './pkg/rcmg_ffi.js';
await init();
const options = new rcmg.PlanarOffsetOptions(1e-9);
options.join = rcmg.PlanarJoin.Miter;
options.miter_limit = 2; // 无量纲尖长/半宽比；超限沿原Owner用Square截角
options.arc_tolerance_m = 0.001; // 圆连接/端帽的最大弦高，m
const packed = rcmg.polygonOffset(
  new Float64Array([0,0, 10,0, 10,6, 0,6]), new Uint32Array([4]), -1, options);
const material = packed.takeMaterial();
const normalized = packed.takeNormalizedInput();
console.log(material.estimatedAreaM2, packed.generatedPaths, packed.generatedSourceKinds);
// 开放笔划另用polylineStroke(xy,pathEnds,false,half_width_m,options)
material.free(); normalized.free(); packed.free(); options.free();
```

| 合同 | 行为 |
|---|---|
| 输入 | f64平铺XY m与累计环/路径结束索号。闭材料每非空环至少3点；笔划保原Owner空/单点/连续重复点中性语义，路径结束可相等但不可倒退 |
| 材料/生成片 | `takeMaterial/takeNormalizedInput`各转移一次原`PlanarRegionResult`，不造第二区域格式。最终材料与有向生成轮廓分开，生成轮廓可能自交/含负补片 |
| 来源链 | 非零偏移/笔划材料operand1指生成片，operand0指规范材料；零偏移直接指原输入。规范材料保原作者边来源。`generatedPaths`映回规范输入边界（offset）或原路径（stroke） |
| 逐生成边 | `generatedEnds/generatedCoordinates`给各生成环，`generatedSourceKinds`0原边/1拐角/2端帽；对应`generatedSourceIndices`是原非零边起点、拐点或首末有效端点索号，保原重复点索引 |
| 连接/端帽 | Miter/Bevel/Square/Round与Butt/Square/Round分别配置；闭线/闭材料不使用开放端帽。圆弧按显式弦高离散，不是解析曲线等距证明 |
| 预算 | `max_input_vertices/max_generated_vertices/max_intermediate_records/max_work/max_output_bytes`分别计作者、生成、工作表、全阶段累计工作及所有材料/来源数组字节；JS计数拒绝负数/小数/越域回绕 |
| 失败/释放 | 不返回半份成功；getter复制，副本在free后有效。`take*`重复调用明确拒绝；编辑/错误不修改调用方输入 |

五个偏移页与四个笔划页分别展示孔消失、窄颈分裂、岛合并、内缩消失、连接、端帽、
交叉带及闭线环带。灰线保原作者，绿色为真实材料；参数/种子/原始回执和复制代码均可重放。
计算在正式FFI Worker；实际停止终止线程，再算可恢复。显示三角化仍调用原Mesh，单独计其预算。
正式 npm 包的新增函数/类/枚举转发及离线安装消费者仍须验收，不能把生成绑定存在当成注册包已交付。

**English.** Closed material offsets and open/closed polyline strokes call the existing Topo/Curve
owners. The result transfers final and normalized material once through the same region class,
and preserves generated contours plus path/edge/join/cap provenance. Signed offsets, disappearing
holes, split necks, merged islands and empty erosions are real material results. Counts, complete
array bytes, chord tolerance and welding tolerance remain distinct. Nine focused editable Worker
pages execute copied JS/TS and support cancellation/recovery. Published0.1.0 does not contain this
development API; forwarding the expanded surface through an installable npm artifact remains a
separate acceptance step.
