# RCMG — Rust Common Math & Geometry

**中文** · [English](README.en.md)

RCMG 是 Rust 数学、计算几何与可复用领域算法内核库：从向量、矩阵和空间索引，到曲线、曲面、网格、拓扑、物理仿真和领域计算。各类能力按分类归属唯一子库，Rust 调用与语言绑定共用内核。

*Rust data structures, mathematics and computational geometry, with native/WASM targets and explicit JavaScript bindings.*

[在线文档与实验](https://yszhao91.github.io/rcmg/) · [Rust API](https://yszhao91.github.io/rcmg/api/rcmg/index.html) · [模块目录](docs/modules/README.md) · [示例与验收目录](docs/examples/README.md) · [GitHub](https://github.com/yszhao91/rcmg)

**算法架构准入：先按 RCMG 分类确定层级、唯一 Owner、公共合同和领域适配，再新增、迁移或补齐实现。** Xor 与其他消费者不得另建通用算法实现；分类不合适时，先审查并修订 RCMG 架构。见[模块化与能力所有权规范](ARCHITECTURE.md#目标)。

当前为 **0.1 开发阶段**。源码、GitHub Pages 与 npm WASM 预览版已公开；Rust crates.io 包仍在发布准备。Rust 可通过 Git 或本地路径接入。现有模块不等于全部算法、平台与生产负载已经验收。

## 按问题找能力

| 想解决的问题 | 数据结构与算法 | 所属 crate | 示例 |
| --- | --- | --- | --- |
| 表示、变换和组织数据 | 向量、矩阵、四元数、图、并查集、代际句柄与版本关系 | `core`、`traits` | [齐次变换](https://yszhao91.github.io/rcmg/labs.html#transform) |
| 计算距离、投影和相交 | 图元、checked 最近点/距离区间、认证方向谓词；数值域拒绝显式返回 | [`geometry`](crates/rcmg-geometry/src/lib.rs) | [线段最近点](https://yszhao91.github.io/rcmg/labs.html#segments) |
| 处理平面区域和网格 | 带孔三角化、严格原子 PSLG、来源/材料域，带预算 Loop/Catmull–Clark 细分及属性传递 | [`mesh`](crates/rcmg-mesh/src/lib.rs) | [带孔三角化](https://yszhao91.github.io/rcmg/labs.html#polygons) |
| 表示和求值曲线、曲面 | Bézier/B 样条/NURBS、解析二阶曲面 jet、法向与主曲率；保原生参数域 | [`curve`](crates/rcmg-curve/src/lib.rs)、[`surface`](crates/rcmg-surface/src/lib.rs) | [三次曲线](https://yszhao91.github.io/rcmg/labs.html#bezier) |
| 修改几何与维护拓扑 | B-Rep 边/面/壳、参数边界、布尔与拓扑验证 | `topo`、`algo` | [三维布尔](https://yszhao91.github.io/rcmg/labs.html#showcase-solid-boolean)；任意曲面和完整拓扑流程仍需各自验收 |
| 加速空间查询和碰撞 | BVH、KD/Octree、射线/盒候选、预算遍历、碰撞与接触；候选不冒充精确命中 | [`spatial`](crates/rcmg-spatial/src/lib.rs)、`collision` | [BVH](https://yszhao91.github.io/rcmg/labs.html#bvh)、[碰撞](examples/collision_detection.rs) |
| 求解数值与约束问题 | 向外舍入区间、展开式判号/求根，checked SVD/特征分解与收敛诊断，积分、统计、张量和约束 | `scalar`、`linalg`、`calculus`、`stats`、`tensor`、`optim`、`constraints` | [求根](https://yszhao91.github.io/rcmg/labs.html#roots)、[线性代数](examples/math_advanced.rs) |
| 组合领域计算 | CAD 特征/交换、刚体、机器人、BIM、游戏与自主系统适配 | `cad`、`physics`、`robot`、`bim`、`game`、`ai`、`autonomous` | [CAD](examples/cad_features.rs)、[刚体](examples/physics_simple.rs)、[机器人](examples/robot_ik.rs) |
| 接入平台和其他语言 | SIMD 与标量回退、GPU 接口、C/Python/JavaScript 绑定 | `simd`、`gpu`、`ffi` | [接入合同](docs/WEB_AND_RUST_USAGE.md) |

短名均带 `rcmg-` 前缀。[27 个子 crate 的完整目录](docs/modules/README.md)提供源码和设计入口；设计目标不作为完成证明。根 `rcmg` 只装配能力，不承载第二套算法。

可直接复用的公开入口包括 `Interval64`、`Expansion64`、`SVD3::decompose_checked`、`triangulate_planar_constraints_with_work`、`subdivide_catmull_clark_with_attributes`、`BVH::traverse_ray` 和 `evaluate_nurbs_surface_jet`。这些已有 Rust 实现；未提供 JS/Web 示例不等于未实现。严格 PSLG 要求输入已经分割为不相交原子约束，并保留来源及材料域；不是自动修复任意交叉线网。认证数值也有明确指数域、输出范围或预算门禁。

**明确边界：** `rcmg-algo::offset_curve` 当前是沿常量法向平移点列，不是处理连接、端帽、自交和拓扑的通用轮廓 offset/stroke。`rcmg-gpu` 包含占位后端，不能视为已验 GPU 加速。一般曲面求交、布尔/偏置的完备性和规模性能须按具体接口与输入域检查；领域库也不是完整 CAD、BIM 或游戏产品。

## Rust：安装与第一个查询

需要 **Rust 1.94+**。使用已公开的 Git 源：

```toml
[dependencies]
rcmg = { git = "https://github.com/yszhao91/rcmg", default-features = false, features = ["algorithm"] }
```

本地相邻仓库可改为 `path = "../rcmg"`。应用应提交自己的 `Cargo.lock`；发布时可将 Git 依赖固定到自己验收过的完整 `rev`。这里不提供尚未发布的 crates.io 版本安装命令。

与 `xor-render` / `xor-ui` 组合使用时，所有 `rcmg-*` 必须采用上游已验收的同一完整 Git `rev`，否则 Cargo 会生成身份不同的公共类型。文档更新提交不代表运行依赖已经升级；以这些库的实际依赖声明为准。

根包默认 `full`。按需启用时，`math` 包含 `core`，`geometry` 包含 `math`，`algorithm` 包含 `geometry`；领域和平台 feature 见 [Cargo.toml](Cargo.toml)。也可直接依赖需要的子 crate。

复数数据使用 `numerics::scalar::Complex<T>`，不需要FFT后端。可选 `fft` feature开启 `numerics::calculus::fourier` 的f32/f64变换计划，并包含`math`；它不由默认`full`隐式启用。变换方向、长度/scratch元素预算和不归一化约定见[Calculus合同](crates/rcmg-calculus/README.md)。

下面求两条平行线段的最近点与平方距离区间：

```rust
use rcmg::{
    core::XYZ,
    geometry::primitives::segment_pair::closest_segment_pair_checked,
    numerics::scalar::Tolerance,
};

fn main() -> Result<(), String> {
    let tolerance = Tolerance::new(1e-6, 1e-12, 1e-8, 1e-10)
        .map_err(|error| format!("{error:?}"))?;
    let pair = closest_segment_pair_checked(
        XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 2.0, 0.0), XYZ::new(1.0, 2.0, 0.0), tolerance,
    ).map_err(|error| error.to_string())?;
    let squared = pair.minimum_squared_distance;
    assert!(squared.lower() <= 4.0 && squared.upper() >= 4.0);
    Ok(())
}
```

坐标与绝对长度容差使用同一单位；平方距离为该单位的平方。库不猜测米或毫米。角度容差用弧度，相对及参数容差无量纲。

[独立 Rust 消费者](examples/oss-rcmg-rust/README.md)还演示带孔三角化，核对面积、绕向和原顶点索引。从**独立 RCMG 仓库根**执行：

```sh
cargo run --manifest-path examples/oss-rcmg-rust/Cargo.toml
cargo test --manifest-path examples/oss-rcmg-rust/Cargo.toml
cargo check --no-default-features --features algorithm --lib
```

在 Xor 源树中，库位于 `rcmg/`，消费者位于 Xor 根的 `examples/`；根库命令增加 `--manifest-path rcmg/Cargo.toml`。

## WASM 与 JavaScript / TypeScript

| 调用面 | 当前范围 | 不应推导出的结论 |
| --- | --- | --- |
| 原生 Rust | 按 crate/feature 调用公开结构和算法 | 所有输入域、平台、性能都已认证 |
| Rust → WASM | 原 Rust API；已检查的 `geometry`、`algorithm`、`cad` 组合见目录证据 | 全部 `full` 功能都能在浏览器运行 |
| JavaScript / TypeScript | `rcmg-ffi` 的 **7 个显式数组 API**，带生成的类型声明 | 27 个 Rust 子库的全部类型已导出到 JS |
| Web 实验室 | **115 个交互案例**：6 个正式 FFI 案例与 109 个独立示例消费者案例 | 所有算法、Rust 类型已绑定或可视化 |

| JS API | 输入和输出要点 | 在线示例 |
| --- | --- | --- |
| `segmentClosestPair` | 四个 XYZ 端点、四类容差 → 最近参数/点、平方距离上下界 | [线段](https://yszhao91.github.io/rcmg/labs.html#segments) |
| `triangulatePolygon` | 平铺 XY、累计环末索引、容差、预算 → 原顶点三角索引 | [多边形](https://yszhao91.github.io/rcmg/labs.html#polygons) |
| `transformPoints4` | 列主序 4×4、平铺 XYZW → 齐次结果，不自动除以 w | [变换](https://yszhao91.github.io/rcmg/labs.html#transform) |
| `sampleBezier3` | 四个 XYZ 控制点、[0,1] 参数 → 原 f64 NURBS 内核的三次曲线样本 | [曲线](https://yszhao91.github.io/rcmg/labs.html#bezier) |
| `queryBvh` | 可精确往返 f32 的包围盒、查询盒和预算 → 原树节点与输入 ID | [BVH](https://yszhao91.github.io/rcmg/labs.html#bvh) |
| `isolatePolynomialRoots` | 升幂系数、闭区间、三类容差、深度 → 根区间/残差/终止状态 | [求根](https://yszhao91.github.io/rcmg/labs.html#roots) |
| `samplePolynomial` | 升幂系数、参数和预算 → 多项式样本 | [函数曲线](https://yszhao91.github.io/rcmg/labs.html#roots) |

从独立仓库根构建本地 Web 包：

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.118 --locked
cargo build -p rcmg-ffi --features javascript --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/debug/rcmg_ffi.wasm --target web --out-dir examples/oss-rcmg-web/pkg
node examples/oss-rcmg-web/serve.mjs
```

`wasm-bindgen` CLI 须匹配锁定版本；自定义 target 时调整产物路径。Xor 根启动服务增加 `--layout xor`。使用 HTTP 地址，不使用 `file://`。完整步骤见 [Web 示例说明](examples/oss-rcmg-web/README.md)。

页面模块或 TypeScript 工程可调用生成包：

```ts
import init, { triangulatePolygon } from "./pkg/rcmg_ffi.js";
await init();

const indices: Uint32Array = triangulatePolygon(
  new Float64Array([0,0, 4,0, 4,4, 0,4, 1,1, 1,3, 3,3, 3,1]),
  new Uint32Array([4, 8]), 1e-9, 100000,
);
console.log(indices.length / 3); // 8 个三角形；材料面积 16 - 4 = 12
```

npm 预览版 [`@xort/rcmg@0.1.0-preview.1`](https://www.npmjs.com/package/@xort/rcmg) 已发布，使用 `npm install @xort/rcmg@next` 安装；浏览器从 `@xort/rcmg/web` 导入并 `await init()`，Node 从 `@xort/rcmg` 导入、同步初始化，不调用 Web 的 `init`。发布包已做打包、Node、TypeScript 和 HTTP 消费验证；来源与构建身份见包内 `PROVENANCE.json`。七接口示例及数组布局随包 README 和 `.d.ts` 提供。

数组跨 WASM 边界存在复制。预算表示算法工作项，不是毫秒或完整内存上限；大计算由宿主放入 Worker。非法输入显式抛错，求根深度耗尽不代表收敛。原生文件、线程、Python 和 GPU 能力不因 WASM 编译成功自动获得浏览器支持。

## 示例覆盖与待补范围

先看[完整示例目录](https://yszhao91.github.io/rcmg/examples.html)，按能力分类进入实验室；阅读路线见[文档导航](https://yszhao91.github.io/rcmg/start.html)。验证记录单列，避免把入门、算法解释和历史验收混在一起。

[统一目录](docs/examples/catalog.json)是状态唯一来源：当前记录 **140 个入口**，包括 12 个 Cargo 示例（6 个领域示例、6 个测量程序）、1 个独立 Rust 消费者和 127 个 Web 案例。目录分别记录源码、编译、运行、交互与线上状态，不把测试数量当示例数量。

| 范围 | 已有证据 / 仍需补齐 |
| --- | --- |
| 正式 FFI 的六类 Web 实验 | 线段、多边形、变换、曲线、BVH、求根；沿正式七接口绑定，输入和构建身份见目录 |
| 新增独立消费者案例 | 线性求解、积分、统计、张量、优化、LCP、SAT、三维布尔、噪声、最短路、细分、NURBS 曲面、SIMD、点云法线、机器人、物理、PID、CAD 挤出和 BIM 工程量，以及并查集/回滚、依赖图、代际句柄、时间段树、动态连通、稀疏存储与区间算术；[源码与接入](examples/showcase/README.md) |
| 独立 Rust 消费者 | 原生调用和 WASM 目标检查；不替代所有模块的消费测试 |
| 六个领域 Rust 示例 | 目标编译已检查；尚未全部运行、改造成 Web 交互 |
| 六个测量程序 | 源码入口已登记，编译/执行状态分别见目录，不能以微基准证明生产性能 |
| 无直接示例的模块 | `gpu`、`traits`；`topo` 已有材料域布尔/偏移及原内边界归属案例，仍不代表全部拓扑流程。已有实现和缺少示例分别评价 |

[实验室](https://yszhao91.github.io/rcmg/labs.html)默认展示完整矩形约束；全部入口按10类能力目录查找。预览、可复制JS/TS及原Rust源码分标签查看。桌面参数在右，窄屏参数在前；数字/滑块、枚举及点/矩阵结构直接更新原WASM结果，显示输入和指标的前后变化。同一案例调参保持视角和标尺，使用“适配画面”重新取景。预设、种子、JSON及诊断分层保留。新增案例使用独立消费者的 `runExample`，不冒充 npm 包已经增加这些 API。可展开全库能力表，查看原Rust登记的73类所有权及示例缺口；注册不等于实现完成，一个例子也不代表同类全部算法已覆盖。

127 个 Web 案例只是代表用法，**全部算法和结构的示例仍未完成**。实验室还提供具体结构后端及编译器公开类型/函数的检索，显示原状态、实现类型、相关用法与缺口。公开路径含别名、错误及辅助类型，不能算成算法数量。每例支持随机参数、种子重放和完整 JSON 编辑；重复同一案例、种子及生成器版本可以复现调试输入。

优先补充现有公开数据结构和算法的真实可视化消费者，再扩大绑定。恒定直边二维材料偏移/描边已有专门案例；变宽/曲面/三维偏置、倒角、复杂曲面求交、布尔拓扑完备性、GPU 后端与大规模性能仍需各自验收，不能由一个成功案例推断全面完成。

几何重点示例包括当前50种约束变体、8个组合约束系统、6个逐步建模/场景作用域案例，以及5组精确实体布尔。可按尺寸、点线关系、圆弧、参数曲线、组合系统及建模/布尔主题筛选，查看同一范围内的前后步骤。范围、原接口和限制见[示例说明](examples/showcase/README.md#几何重点案例--geometry-workflows)；实际WASM交互与Pages部署是否通过，仍逐项以原目录为准。

## 文档、贡献与许可

- [模块目录](docs/modules/README.md)：按问题找所属数据结构、算法和源码。
- [API 速查](docs/RCMG-API-REFERENCE.md)与 [Rustdoc](https://yszhao91.github.io/rcmg/api/rcmg/index.html)：常用调用和精确公开签名。
- [接入说明](docs/WEB_AND_RUST_USAGE.md)：Rust/WASM/语言绑定的平台合同。
- [贡献指南](docs/CONTRIBUTING.md)与[当前架构](ARCHITECTURE.md)与[源码能力登记](src/architecture.rs)：唯一内核、数值合同、预算、独立参考结果和验收要求。
- [文档导航](docs/README.md)：当前资料和历史设计的边界。中英文 README 覆盖相同范围；共享 API 与实验页不表示全站已经翻译。

独立仓库通过 `.github/workflows/pages.yml` 构建/部署 Pages，PR 只构建。正文来自原 Markdown，状态来自统一目录；网站构建要求真实 WASM、Rustdoc 和许可附件。独立仓库先生成上面的真实 WASM 包，再执行：

```sh
cargo doc --no-deps -p rcmg
python scripts/build_site.py --output _site
npm ci --prefix docs
npm --prefix docs run docs:build -- --assets-root _site --ffi-root examples/oss-rcmg-web/pkg --showcase-root examples/showcase/pkg
node docs/node_modules/vitepress/bin/vitepress.js preview docs
```

资源组装脚本不运行 Cargo；`_site` 须尚不存在，缺少真实 WASM/API/许可即失败。仓库 Pages 来源设置为 GitHub Actions。

代码采用 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE)。第三方源码、vendor 和数值资料保留原声明；发行物的 `SOURCES.json`、许可附件和包的来源记录可供核对。仓库许可不授予外部私有项目资源的使用权。
