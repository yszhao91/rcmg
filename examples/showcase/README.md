# RCMG 原生与 Web 示例 / Native and Web showcase

切分与截取各有独立页面：`curve-split`返回两段，`curve-trim`只保留一个区间。
两者共用原生f32/f64 Curve编辑，提供Bezier、非单位NURBS域、闭合圆、大坐标小特征四个入口。
拖动原生域内位置、换曲线族/权重或重放种子；灰为原曲线，蓝/橙是原库结果。
切分的显示间距只改变绘图，原世界m坐标保留。采样误差是实测，不能充当连续误差证书。

*Split and trim have separate pages and four focused scenarios each. Parameters,
curve family and seeded inputs remain editable. Both invoke the same native/WASM
Curve owner. Display separation never changes the author coordinates.*

这是 RCMG 的独立示例消费者：Rust CLI 与浏览器 WASM 调用相同的示例函数，计算复用原所属库。
它不维护算法副本，也不替代正式 `rcmg-ffi` 或 `@xort/rcmg` 的公共绑定合同。

An independent example consumer. Native Rust and WebAssembly share the same case functions and call the original RCMG owners. Three.js only displays the returned coordinates and meshes. This demo ABI is separate from the production FFI/npm API.

## 查找案例 / Find a case

全部入口、预设、来源和六阶段验收统一维护在 [catalog.json](../../docs/examples/catalog.json)，网页实验室读取同一份数据。
按问题浏览数值计算、几何查询、布尔、曲面、网格、求解、物理和领域适配；能力表还显示没有交互示例的注册能力。
一个示例只证明所列合同，不代表同类全部算法或整个库已经达到生产标准。

### 复杂布尔 / Complex Boolean

| 独立演示 / Focused demo | 直接观察 / What to inspect |
|---|---|
| [2D多孔板](https://yszhao91.github.io/rcmg/examples/showcase-polygon-material/perforated-difference.html) | 24孔与交错刀具的并/交/差/XOR；孔转开口、区域分裂、独立面积。 / Perforated material, fragmentation and area. |
| [3D连续加工壳体](https://yszhao91.github.io/rcmg/examples/showcase-boolean-housing/none.html) | 内腔、底孔与贯穿两侧壁；每一步消费上一份真实BRep。 / Cavity, floor holes and cross-wall ports on the previous result. |
| [复合壳体再切除](https://yszhao91.github.io/rcmg/examples/showcase-boolean-housing/difference.html) | 已有孔被剖切打开；相邻独立页分别做求交、合并、薄壁九孔和厚壁单孔。 / Further cuts, intersections, unions and wall variants. |

修改行列、壁厚、孔径、尺度及高级绝对容差，切换操作步骤；灰色是材料、蓝色是原生边、橙色是刀具。
界面比较解析体积与边界积分，原始诊断保留请求容差、顶点f32间距和每步来源。参数缝保留在拓扑中，仅默认隐藏显示。
这些是0.2开发中的main示例与修复，不能视为已经加入0.1.0注册包；以[版本队列](../../docs/releases/0.2.0.md)为准。

*Edit real dimensions, hole counts and absolute tolerance, then inspect each machining step.
The native BRep remains f32; f64 boundary integration does not turn it into exact arithmetic.
These main-branch examples are part of the unreleased 0.2 work, not new APIs in the 0.1.0 npm/crates packages.*

The [single catalog](../../docs/examples/catalog.json) owns case metadata, presets and verification status. The web explorer displays the same catalog, original Rust code, runnable JavaScript/TypeScript and explicit missing examples. Registration and representative demos are not full implementation coverage.

## 空间折线解析扫掠 / Spatial B-Rep sweep

[双孔管廊转角对照 / Interactive example](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep.html) · [全屏运行 / Full screen](https://yszhao91.github.io/rcmg/demos/sweep-comparison/)

[![双孔管廊转角对照 / Twin duct corner comparison](../../docs/gallery/sweep.png)](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep.html)

[Round Join](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/round.html) · [Fillet Sweep](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/fillet.html) · [逐点混合](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/mixed.html) · [Square](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/square.html) · [Bevel](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/bevel.html) · [Miter](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/miter.html)

默认双孔截面为 6 × 3 m，壁厚和腹板宽均为 0.5 m，净材料面积 9 m²。四个路径点形成两处 90° 转角，第二处转弯平面随末段抬升变化。改变中心线半径，观察哪些接头会移动。显示三角形只用于预览和近似量测。原生接口返回一个有首尾端面、通孔和逐面参数线的精确实体。

| 接法 | 旋转轴与截面 | 首弯实测判据 |
|---|---|---|
| Round Join | 转轴经过原折点，凸侧以各自偏距转动，凹侧相交，过轴处拆边 | 最外侧轨道半径 3 m，内侧有交线 |
| Fillet Sweep | 两直段各裁去 R tan(θ/2)，绕新圆心转动整个截面 | R = 5 m 时两侧裁去 5 m，内外轨半径 2 m 和 8 m |
| Mixed | 首弯 Round，第二弯 Fillet | 只改变第二弯的中心线半径 |

接头旋转参考 [OCCT PipeShell 的转角约定](https://occt3d.com/dev/doc/refman/html/class_b_rep_offset_a_p_i___make_pipe_shell.html)。偏移端点与限长规则沿用 RCMG Curve 的 [JoinType 语义](https://angusj.com/clipper2/Docs/Units/Clipper/Types/JoinType.htm)。中心线弯道使用 Curve 相切圆弧。外圆角和弯道的边均为解析圆弧，与显示器的弦高设置无关。

从 RCMG 根执行原生示例或打包可切换平面和空间的离线页。

```sh
cargo run --locked --manifest-path examples/showcase/Cargo.toml --bin rcmg-showcase-cli -- cad-space-sweep '{"mode":"mixed","rise_m":6,"wall_m":0.5,"radius_m":5,"miter_limit":2}'
node examples/showcase/sweep-comparison/bundle.mjs examples/showcase/pkg space.html --space
```

通过 MCP 的 `rcmg_describe` 查看 `cad-space-sweep`。将下列对象交给 `rcmg_run` 可复现半径 12 m 的整段四分之一弯道，切点恰好在两端。检查 `summary.revolved_faces` 为 12，`faces` 为 14，体积应接近 54π m³。

```json
{"id":"cad-space-sweep","preset":"fillet","parameters":{"path_m":[[0,0,12],[0,0,0],[-12,0,0]],"profile_x":[-1,0,0],"corners":[{"fillet":{"radius_m":12}}]}}
```

`path_m` 覆盖演示路线，`profile_m` 覆盖默认双孔截面，`corners` 覆盖模式和演示半径，可传一项或按内点顺序逐项指定。例如 `[{"join":"round"},{"fillet":{"radius_m":5}}]`。横轴投影至起点法平面，纵轴取切向叉乘横轴，后续沿各折角做最小旋转。

Rust 入口为 `rcmg_cad::api::modeling::generated::sweep_exact_polyline`。使用 m 制局部坐标和 f64 构造，在现有 f32 B-Rep 上按容差检查。限开放折线、单一连通的等截面直边多边形及贯通孔。最多 2048 个路线点、10 万个截面顶点与路径段组合、400 万次包络投影。折返、内轨退行、弯道半径不够、非邻接段无法证明分离或精度不足时返回错误。另见 `rcmg-cad/tests/space_sweep.rs`。

## 双孔管廊转角对照 / Twin duct sweep

[Round](https://yszhao91.github.io/rcmg/examples/showcase-cad-sweep/round.html) · [Square](https://yszhao91.github.io/rcmg/examples/showcase-cad-sweep/square.html) · [Bevel](https://yszhao91.github.io/rcmg/examples/showcase-cad-sweep/bevel.html) · [Miter](https://yszhao91.github.io/rcmg/examples/showcase-cad-sweep/miter.html) · [尖角超限](https://yszhao91.github.io/rcmg/examples/showcase-cad-sweep/miter-limit.html)

两直段各 8 m，截面 6 × 3 m，默认壁厚及腹板宽 0.5 m。两个净孔各 2.25 × 2 m。调整转向角时可穿过 0° 从右转换到左转。转向角为 0° 时网格体积应为 144 m³。几何、量测和特征线都来自 Rust。离线页将同一 WASM 回执同步展示在四个视口中。

从 RCMG 根运行单例，或用已经生成的 showcase Web 绑定和 docs 的 npm 依赖打包本地离线对照页。

```sh
cargo run --locked --manifest-path examples/showcase/Cargo.toml --bin rcmg-showcase-cli -- cad-sweep '{"join":"round","wall_m":0.5,"turn_deg":90,"arc_tolerance_m":0.002,"miter_limit":2}'
node examples/showcase/sweep-comparison/bundle.mjs examples/showcase/pkg sweep.html
```

MCP 用 `rcmg_search` 搜索“双孔管廊”，用 `rcmg_describe` 查询 `cad-sweep` 的合法域。以下是 `rcmg_run` 的参数。响应中的 `summary.applied_join` 给出实际接法。把上限改为 1.2 可观察直角的 Miter 转 Square。

```json
{"id":"cad-sweep","preset":"miter","parameters":{"turn_deg":90,"miter_limit":2}}
```

Rust 入口为 `rcmg_cad::api::modeling::generated::sweep_polyline_region`。借用截面环、开放的 XZ 路径点、全程一种或逐拐点指定的 `OffsetJoin` 及最大外弧弦高（m），返回封口网格。截面坐标为向右的横距和向上的高度（m）。最大 10 万个路径点、10 万个原环顶点、100 万站点与截面点组合。原截面自交、倒退轨道、包络自交和超预算均拒绝。

外侧复用 [Clipper2 JoinType](https://angusj.com/clipper2/Docs/Units/Clipper/Types/JoinType.htm) 对应的 Curve 偏移核。内侧延伸相交，端面平封，贯通孔单独成壁。距轴 3 m 的外轨在 90° 处，Round 半径与 Square 切边中点距均为 3 m，Bevel 中点距约 2.121 m，Miter 尖点距约 4.243 m。要控制中心线弯曲半径，需显式构造相切圆弧路径。这里的 Round 保持原折点。空间曲线精确扫掠另见 `rcmg-cad/tests/section_sweep.rs`。

## 几何重点案例 / Geometry workflows

| 主题 / Topic | 原接口与实际展示 / Owner and visible result |
| --- | --- |
| 几何约束 / Geometric constraints | `rcmg-cad::constraints::ConstraintSolver`：当前 `Constraint` 的全部50种变体分别有真实求解输入，包括有向角、带侧距离、内外相切、圆弧和参数曲线。 / Every current enum variant has a real solving case, not just residual evaluation. |
| 组合约束 / Composite systems | 矩形完全约束、三维三边定位、局部区域重算、保持硬约束的拖动、一致冗余、冲突及预算耗尽/恢复。 / Fully constrained rectangle, trilateration, isolated recomputation, guided dragging, redundancy, conflict and budget recovery. |
| 真实曲线微分 / Curve AD | 独立页面展示同一Curve的参数Jacobian/Hessian、解析Jet及差异，能改曲线族/参数/尺度/权重，原生参数域不静默归一化。 / Edit the family, native parameter, size and weights; inspect actual AD against the analytic Jet. |
| 曲线长度求解 / Curve length solve | 目标、初值和固定状态可编辑；结果独立读取最终作者端点距离，固定不匹配明确不收敛。 / Editable target/initial lengths and fixed status; verify real endpoint distance rather than only the convergence flag. |
| 逐笔建模 / Stroke modeling | 原 `DirectBodySource`：开放线、闭环、自交、嵌套、跨多个面并延伸到面外；显示每步实际边、面、面积、稳定ID和演化。 / Native author snapshots show real edges, faces, areas, IDs and evolution. |
| 实体与场景 / Solid and scene | 实体面上逐笔闭环，再推拉原实体局部面；独立对象示例保持邻近定义不变。 / Draw and pull a patch in the same solid; separate scene definitions remain unchanged. |
| 精确布尔 / Exact Boolean | 原 `execute_brep_boolean`：分离、相交、包含、重合、相切，旋转不等尺寸盒，连续多刀切削、封闭内腔及解析圆柱开孔。 / Disjoint, overlap, containment, equality, contact, rotated unequal boxes, sequential cutters, enclosed cavities and analytic cylinder operations. |

网页“重点示例”按上述主题筛选。“操作步骤”只切换同一份原生回执中的快照；所有步骤共用显示范围，完整JSON保留原参数和结果。线框来自拓扑边，显示三角不被当成作者边。空布尔结果合法。冲突和预算负控保持“未满足”，不会伪装成求解成功。

Focus filters and the operation-step picker display native receipts at one consistent extent. Wireframes use topology edges, not render-triangle edges. Empty Boolean results and unresolved constraint diagnostics remain explicit. Each case exposes editable JSON, seeded random inputs, copyable JS/TS and original Rust source.

50是当前约束枚举变体数，不是全部约束理论或装配能力的完成证明。参数自由度取自原求解器；局部求解的秩只覆盖本次区域，未求解区域的参数不能据此解释为整个模型欠约束。`Fixed`锁住当前参数，不向任意目标坐标移动。曲线采用原参数表示，单预设收敛不证明所有曲线和初值都能收敛。场景例是库级明确作用域调用，不替代App鼠标、选择、历史或完整装配工作流验收。

The 50 variants are a source-enum inventory, not a claim to cover all constraint theory, surface constraints or assembly mates. Parameter DOF follows the original solver; partial-region rank does not certify the whole model. `Fixed` preserves current parameters. Library snapshots do not certify App input, selection, history or complete assembly workflows.

画线案例支持 `strokes_m: [[[x0,y0],[x1,y1]], ...]`（1–32笔，XY工作面，坐标m）；提供时替换整份默认笔序。闭环、相交和分割仍由原内核判断，重复覆盖按原NoOp回执展示。推拉案例可改 `patch_fraction: [x0,y0,x1,y1]`（面内0–1比例）、`distance`（相对 `scale` 的长度倍数），场景例可改 `neighbor_offset_m`（m）。随机生成实际改变轮廓长宽、凹角、嵌套区域、推拉区域和邻近位置，而非只做均匀缩放。

`strokes_m` replaces the default stroke sequence on the XY work plane. Native kernels determine intersections, loops, faces and no-ops. `patch_fraction` edits the interior rectangle, `distance * scale` is the pull distance in meters, and `neighbor_offset_m` positions the independent definition. Seeded inputs vary shape proportions and actual modeling outcomes.

`distance`为正时拉出，为负时压入，`-1`的贯穿预设会切除整个厚度内的局部材料，仍使用同一实体来源。 / Positive distance pulls outward; negative distance pushes inward. The `-1` preset cuts through the original thickness while retaining the same solid identity.

## 随机调试参数 / Random debug inputs

每个交互案例提供“随机参数”和“按种子生成”。随机的是当前算法有效输入域内的数值、维度或形状参数，不只是切换固定预设；仍可编辑完整 JSON。
相同案例、种子和输入生成器版本可复现参数；生成器使用平台 WebCrypto 展开种子，不提供生产随机数 API，也不修改算法结果。完整输入和原生命令可复制，用于复现失败。

Every interactive case supports fresh random inputs and explicit seed replay. The generator varies valid parameters rather than selecting a fixed preset. Replay uses the same case, seed and generator version; exact JSON and the native command remain copyable. Platform WebCrypto expands the debug seed, with no new production RNG API. Bounded samples are not exhaustive fuzzing or proof of numerical completeness.

## 可编辑曲线偏移 / Editable curve offsets

`cubic-offset-fit` 独立展示输出 Bezier 段，区别于只输出采样点的偏移示例。可改曲线族、形状、距离、容差与显示控制多边形；高级项含原生参数、大坐标和累计预算。失败状态保留 Owner 错误，调整预算后可恢复。

This focused example returns real cubic Bezier control points and native parameter intervals. The blue sampled reference is a display comparison, not an independent correctness oracle. Sampled fitting error does not certify every point between samples.

## Rust

从独立 RCMG 仓库根执行 / Run from the standalone RCMG repository root:

```powershell
cargo run --manifest-path examples/showcase/Cargo.toml --bin rcmg-showcase-cli -- integration '{"a":0,"b":1,"intervals":16}'
cargo test --manifest-path examples/showcase/Cargo.toml --tests
cargo run --manifest-path examples/showcase/Cargo.toml --bin rcmg-showcase-cli -- structures
```

网页按当前输入生成完整 CLI 命令。修改可复制的 JSON 预设，而不是另造一套演示输入。
`list` 输出原 SDK 的能力归属登记；它不是可运行 case id 列表，case id 见目录中的 `runtime.case_id`。

The page generates a native command for the current input. `list` returns the original SDK capability ownership registry; runnable case IDs are in `runtime.case_id` in the catalog.

## WASM / JavaScript / TypeScript

```powershell
rustup target add wasm32-unknown-unknown
cargo rustc --manifest-path examples/showcase/Cargo.toml --lib --release --target wasm32-unknown-unknown --target-dir target --crate-type cdylib
wasm-bindgen target/wasm32-unknown-unknown/release/rcmg_showcase.wasm --target web --out-dir examples/showcase/pkg --out-name rcmg_showcase
```

使用与锁文件匹配的 `wasm-bindgen-cli 0.2.118`。构建产生 JS、WASM 与 `.d.ts`，TS 可以直接使用类型绑定；同目录资源通过 HTTP 提供。
Keep the generated JS, WASM and declaration files together and serve them over HTTP. TypeScript imports the generated typed binding directly.

```typescript
import init, { runExample } from './pkg/rcmg_showcase.js';
await init();
const result = JSON.parse(runExample('integration', JSON.stringify({ a: 0, b: 1, intervals: 16 })));
console.log(result.summary);
```

网页构建须同时提供正式 FFI 资源与此消费者的包。其依赖许可证由现有发布工具基于实际 Cargo metadata 收集到 `pkg/licenses`，不能用 SPDX 名称代替原许可正文。详细步骤由正式 Pages 工作流执行。

The Pages workflow builds both the production FFI bundle and this example bundle, collecting the latter's actual dependency notices from Cargo metadata. The VitePress builder validates both bundles and copies their hashes into the site manifest.

## 输入、结果与限制 / Contracts and limits

- JSON 输入上限 64KiB；每个案例还限制维度、采样数或迭代预算。非法输入会返回错误，可修改重试。
- `summary` 是实际计算摘要；`scene` 是从真实结果整理的坐标和网格。显示坐标归一化不改原结果。
- 物理、机器人、建筑的长度用 m、时间用 s、角度用 rad；纯数值/几何案例使用输入的一致单位。
- 优化器、LCP 等保留原停止条件和诊断；预算耗尽不冒充收敛。SIMD 在 WASM 上使用原库标量后端，不宣称硬件向量加速。
- `solid-boolean`是闭合三角网格集合运算；`boolean-exact-*`调用精确B-Rep内核并报告实际策略、审计和来源。两者不互相冒充，也不证明任意曲面组合完备。CAD建模步骤不代表完整XDM交互，BIM工程量不代表完整IFC几何。
- 页面单次耗时包含宿主开销，不是生产性能认证。原生独立 oracle、跨平台结果、网页交互和线上部署分别验收。

Input is bounded to 64KiB plus per-case budgets. Returned diagnostics and termination states remain explicit. Native numerical tests, native/WASM comparison, browser interaction and public deployment are separate verification stages. Timings on the page are not benchmarks; no claim of comprehensive algorithm coverage is made.

## 综合工作流 / Integrated workflows

工作台按任务分类直接列出全部入口，默认先展示可修改尺寸的矩形约束。综合工作流与单项算法共享目录，不再切换另一套目录；6项精选不是全库完整性或产品成熟度声明。原catalog继续管理全部条目与状态，完整输入、随机/种子重放、步骤、代码和诊断保持可用。

The browser lists all entries by task and starts with an editable dimensioned rectangle. Integrated workflows and individual algorithms share one directory. The six workflow selections do not certify completeness or production readiness; full input, randomization and replay, steps, code and diagnostics remain available.

- [安装底板](https://yszhao91.github.io/rcmg/labs.html#showcase-project-parametric-plate)：原约束解驱动毛坯，再逐次精确加工通槽；核对边框、壳体与体积。长度m、体积m³，比例无量纲。/ Native constrained dimensions feed the blank, sequential exact slot cuts and mass properties.
- [四连杆](https://yszhao91.github.io/rcmg/labs.html#showcase-constraint-system-four-bar)：两个固定铰点、三条硬杆长和两个平面锁；临时驱动目标由原求解器求出闭环构型。角度rad，基准长度m。/ Two ground anchors and hard link lengths are preserved while a transient goal drives a joint.

机构显示视域按catalog中的基准坐标与scale长度字段组合，不改变求解值；驱动时保留相机平移和缩放，避免自动取景让固定杆看似伸缩。步骤切换同样保留视角。/ The configured display frame preserves scale and the user camera during driven motion; it does not change computational results.

这些案例调用原计算Owner，不是Xor App作者事务、撤销历史、加工认证或全部装配约束的验收。详细原始回执、完整JSON与代码在工作台中按需打开。

原生消费者合同：`cargo test --locked --manifest-path examples/showcase/Cargo.toml --tests`。目录预设与WASM对比不能替代原裸输入/失败合同。
