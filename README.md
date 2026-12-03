# RCMG — Rust Core Math & Geometry

RCMG 是以 Rust 实现的**数据结构与数学、几何算法库**。向量、矩阵、图、空间索引、曲线、曲面、网格和拓扑各有明确归属；计算内核由所属子库维护，Rust 应用与语言绑定共用实现。根 `rcmg` 负责能力装配，编辑器、渲染帧和应用资源生命周期由宿主负责。

[模块分类](docs/modules/README.md) · [示例与验证目录](docs/examples/catalog.json) · [Rust / Web 接入边界](docs/WEB_AND_RUST_USAGE.md) · [贡献指南](docs/CONTRIBUTING.md)

当前为 **0.1 开发阶段**。源码和 GitHub Pages 已公开，crates.io 与 npm 注册包仍在准备。模块存在、目标编译、示例运行和数值合同验收是不同状态；每项示例的入口、覆盖范围、待验项及证据统一查阅 `docs/examples/catalog.json`。本页不维护完成百分比或逐轮测试计数。

## 能力分类

| 按问题选择 | 数据结构与算法范围 | 根包 feature |
| --- | --- | --- |
| 基础数据与数值合同 | 向量、矩阵、四元数、集合与图关系；标量、容差、区间及公共 trait | `core` |
| 数值计算 | 线性代数、微积分、统计、张量和优化求解 | `math` |
| 几何表示与操作 | 几何图元、参数曲线/曲面、网格、拓扑及相应计算 | `geometry` |
| 查询与通用几何算法 | 空间索引、求交、布尔、碰撞和约束 | `algorithm` |
| 领域计算 | CAD、游戏、物理、BIM、机器人、AI 和自主系统的算法适配 | `cad`、`domain-game`、`physics` 等 |
| 平台与语言接入 | SIMD、可选 GPU 后端、C/Python/JavaScript 绑定 | `platform-simd`、`platform-gpu`、`platform-ffi` |

[27 个子 crate 的逐项索引](docs/modules/README.md)同时提供源码与设计入口。分类用于检索；可用输入域、精度、预算和后端支持以具体公开接口及示例验证记录为准。设计文档中的目标不等于已经实现。

根包默认开启 `full`。按需接入建议使用 `default-features = false`，也可直接依赖所需子 crate。`math` 包含 `core`，`geometry` 包含 `math`，`algorithm` 包含 `geometry`；这些是组合 feature，不是互相独立的包。

## Rust 接入

需要 **Rust 1.94 或以上**。将 RCMG 与应用放在相邻目录时：

```toml
[dependencies]
rcmg = { path = "../rcmg", default-features = false, features = ["algorithm"] }
```

以下调用原公共接口，求两条平行线段的最近点和平方距离区间。示例坐标与长度容差使用同一单位；库不猜测米或毫米。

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
    let distance = pair.minimum_squared_distance;
    assert!(distance.lower() <= 4.0 && distance.upper() >= 4.0);
    Ok(())
}
```

[独立 Rust 消费者](examples/oss-rcmg-rust/README.md)还调用带孔平面三角化，并用面积、绕序和原顶点索引核对结果。以下命令从**独立 RCMG 仓库根**执行：

```powershell
cargo run --manifest-path examples/oss-rcmg-rust/Cargo.toml
cargo test --manifest-path examples/oss-rcmg-rust/Cargo.toml
cargo check --no-default-features --features algorithm --lib
```

在 Xor 开发树中，库位于 `rcmg/`，示例消费者位于 Xor 根的 `examples/`；根库命令需加 `--manifest-path rcmg/Cargo.toml`。[目标 Git 仓库](https://github.com/yszhao91/rcmg)完成发布与独立消费验证后，再以已核验的完整 `rev` 接入并保存应用自己的 `Cargo.lock`；导出来源见发行物的 `SOURCES.json` 和 `EXPORT.md`。

## WASM 与可操作示例

Rust 应用编译到 WASM 时继续使用原 Rust API；JavaScript 只调用显式绑定的接口。两者的覆盖范围分开记录，不能从 Rust 编译成功推断全部 API 已可由浏览器调用。

[Web 实验室](examples/oss-rcmg-web/README.md)的基础示例如下；后续新增示例先登记到[统一目录](docs/examples/catalog.json)，完成实际运行与数值核对后再更新状态。

| 示例与 JS 入口 | 可操作内容 | 结果核对 |
| --- | --- | --- |
| 线段最近点 `segmentClosestPair` | 四个 XYZ 端点、四类容差；平行、相交、异面、点退化预设 | 最近参数、坐标与平方距离区间 |
| 带孔三角化 `triangulatePolygon` | 环 JSON、长度容差、工作预算；凸、凹、单孔、多孔预设 | 原顶点索引、三角网格、材料域与孔 |
| 齐次变换 `transformPoints4` | 列主序矩阵与 XYZW 批量输入 | 原始齐次输出；不隐式作透视除法 |
| 三次曲线 `sampleBezier3` | 四个 XYZ 控制点、参数与采样预算 | 原 NURBS 内核求值和曲线端点 |
| 空间索引 `queryBvh` | AABB 集合、查询盒与遍历预算 | 原 BVH 节点、命中身份与预算消耗 |
| 多项式 `isolatePolynomialRoots`、`samplePolynomial` | 系数、有限区间、容差及深度 | 根区间、残差、终止状态和原内核曲线采样 |

从独立仓库根生成真实 WASM 包并启动本地页面：

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.118 --locked
cargo build -p rcmg-ffi --features javascript --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/debug/rcmg_ffi.wasm --target web --out-dir examples/oss-rcmg-web/pkg
node examples/oss-rcmg-web/serve.mjs
```

在 Xor 开发树从仓库根启动时，使用 `node examples/oss-rcmg-web/serve.mjs --layout xor`；服务只额外挂载这一份示例目录 JSON，不开放父目录。

页面模块可直接调用原绑定；下面使用单孔方形，材料面积应为 `16 - 4 = 12`：

```javascript
import init, { segmentClosestPair, triangulatePolygon } from "./pkg/rcmg_ffi.js";
await init();
const pair = segmentClosestPair(
  new Float64Array([0, 0, 0, 1, 0, 0, 0, 2, 0, 1, 2, 0]),
  new Float64Array([1e-6, 1e-12, 1e-8, 1e-10]),
);
const triangles = triangulatePolygon(
  new Float64Array([0, 0, 4, 0, 4, 4, 0, 4, 1, 1, 1, 3, 3, 3, 3, 1]),
  new Uint32Array([4, 8]), 1e-9, 100000,
);
if (!(pair[8] <= 4 && pair[9] >= 4) || triangles.length !== 24)
  throw new Error("结果不符合示例预期");
```

数组跨 WASM 边界有复制；预算是算法工作项，不能当作毫秒或完整内存上限。大计算由宿主安排 Web Worker。文件访问、原生线程、Python 扩展及可选 GPU 后端的边界见[接入说明](docs/WEB_AND_RUST_USAGE.md)。`wasm-bindgen` CLI 须匹配锁定版本；设置自定义 target 时同步调整产物路径，打开服务打印的地址而非 `file://`。

## GitHub Pages

目标网址为 [yszhao91.github.io/rcmg/](https://yszhao91.github.io/rcmg/)。网站应按统一目录呈现分类、源码、可操作输入、实际输出与验证边界；可视化消费 Rust/WASM 结果，不能在 JavaScript 重写算法或以静态图冒充运行。尚无可运行示例的能力须明确显示待补或待验。

文档站使用固定版本的 VitePress，正文与状态读取原 Markdown 和统一目录。独立导出仓库提供 `site.json`、资源组装脚本和 Pages 工作流。生成前述 `pkg` 后：

```powershell
cargo doc --no-deps -p rcmg
python scripts/build_site.py --output _site
npm ci --prefix docs
npm --prefix docs run docs:build -- --assets-root _site
node docs/node_modules/vitepress/bin/vitepress.js preview docs
```

组装脚本不运行 Cargo；要求已有真实 WASM、API 文档和完整许可附件，缺件即失败。输出目录须尚不存在。仓库管理员需将 Pages 来源设为 GitHub Actions；默认分支部署与 PR 仅构建分开。源码、构建产物和本地预览均不证明公网已上线，实际部署结果仍由统一目录的证据记录。

## 开发与许可

新增能力先确定数据合同、唯一算法归属、单位、容差、预算和错误语义，再补解析或独立参考结果及真实消费者。未收敛、预算耗尽与不支持不能伪装成“无交”或成功。详见[架构规范](RCMG_PROFESSIONAL_MATH_ARCHITECTURE.md)、[贡献指南](docs/CONTRIBUTING.md)与[文档导航](docs/README.md)。

在 Xor 开发树遵守原构建空间准入，保持 `CARGO_INCREMENTAL=0` 并复用主线 target。独立发行物与主工作区分别验收。

许可为 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE)；第三方源码、数值表及 vendor 保留原声明。这些许可不授予外部私有项目资源的使用权。
