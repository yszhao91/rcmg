# RCMG — Rust Common Math & Geometry

**中文** · [English](README.en.md)

RCMG 用 Rust 提供数学、几何和空间计算。可以在浏览器里调整桥墩截面、求解圆弧约束、切出齿形法兰，再打开示例源码查看原生与 WASM 共用的算法。

[在线文档](https://yszhao91.github.io/rcmg/) · [分类示例](https://yszhao91.github.io/rcmg/examples.html) · [Rust API](https://yszhao91.github.io/rcmg/api/rcmg/index.html) · [模块目录](docs/modules/README.md) · [能力与缺口](docs/architecture/mainstream-audit.md) · [安全报告](https://github.com/yszhao91/rcmg/security/policy)

**快速接入**　 [Rust / Cargo](#rust-快速接入) · [npm / Node / 浏览器 TypeScript](#npm)

## 先看效果

### [双孔管廊 · 四视图联动对照](https://yszhao91.github.io/rcmg/demos/sweep-comparison/)

[![双孔管廊 · 四视图联动对照](docs/gallery/sweep.png)](https://yszhao91.github.io/rcmg/demos/sweep-comparison/)

拖动模型同步旋转，打开「透视孔道」检查两条内壁。将弯道半径从 5 m 调到 4 m，观察 Fillet 和 Mixed 的切点如何移动。Round 保留原折点，外侧半径由截面偏距决定。

### 工程与建模 · 点图运行

| [齿形法兰布尔](https://yszhao91.github.io/rcmg/examples/showcase-boolean-flange/difference.html) | [铁路圆端实体墩](https://yszhao91.github.io/rcmg/examples/showcase-civil-railway/streamlined.html) | [斜切式隧道洞门](https://yszhao91.github.io/rcmg/examples/showcase-civil-portal.html) |
| :---: | :---: | :---: |
| [![齿形法兰布尔](docs/gallery/flange.png)](https://yszhao91.github.io/rcmg/examples/showcase-boolean-flange/difference.html) | [![铁路圆端实体墩](docs/gallery/railway.png)](https://yszhao91.github.io/rcmg/examples/showcase-civil-railway/streamlined.html) | [![斜切式隧道洞门](docs/gallery/portal.png)](https://yszhao91.github.io/rcmg/examples/showcase-civil-portal.html) |

| 场景 | 直接运行 |
| --- | --- |
| 空间转角 | [外圆角](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/round.html) · [相切弯道](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/fillet.html) · [逐点混合](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/mixed.html) · [方切](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/square.html) · [直切](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/bevel.html) · [尖角](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep/miter.html) |
| 参数化建模 | [群桩基础](https://yszhao91.github.io/rcmg/examples/showcase-civil-railway/pile-group.html) · [多跨桥梁](https://yszhao91.github.io/rcmg/examples/showcase-civil-viaduct.html) · [九孔阵列](https://yszhao91.github.io/rcmg/examples/showcase-boolean-copy-array/nine.html) · [BIM 工程量](https://yszhao91.github.io/rcmg/examples/showcase-bim-quantities/wall.html) |
| 圆弧与机构约束 | [优弧弓高](https://yszhao91.github.io/rcmg/examples/showcase-constraint-arc-sagitta-points/reflex.html) · [弦长与弓高联立](https://yszhao91.github.io/rcmg/examples/showcase-constraint-system-chord-sagitta.html) · [四杆机构](https://yszhao91.github.io/rcmg/examples/showcase-constraint-system-four-bar/raised.html) · [机械臂逆解](https://yszhao91.github.io/rcmg/examples/showcase-robot-position-ik/reach-diagonal.html) |
| 地形与路线 | [台阶边坡填挖](https://yszhao91.github.io/rcmg/examples/showcase-terrain-earthwork/benched-hillside.html) · [变断面路基](https://yszhao91.github.io/rcmg/examples/showcase-terrain-earthwork/variable-formation.html) · [弯道跨瓦片裁剪](https://yszhao91.github.io/rcmg/examples/showcase-terrain-vector-clip/mountain-bend.html) |
| 星球调度 | [月面下降选层](https://yszhao91.github.io/rcmg/examples/showcase-planet-tiles/lunar-descent.html) · [缺块父级回退](https://yszhao91.github.io/rcmg/examples/showcase-planet-tiles/parent-fallback.html) · [极区覆盖](https://yszhao91.github.io/rcmg/examples/showcase-planet-tiles/polar-cap.html) |

网页示例随 main 更新。使用注册包时请核对[版本说明](docs/releases/0.4.0.md)中的 API 范围。

<details>
<summary>更多布尔、偏移、曲线和精度示例</summary>

| 想观察什么 | 独立演示 | 可以改变什么 |
| --- | --- | --- |
| 并、交、差、XOR，孔洞与自交 | [二维材料域布尔](https://yszhao91.github.io/rcmg/examples/showcase-polygon-material.html) | 输入轮廓、集合操作、填充规则与种子 |
| 外扩、内缩、区域分裂和端帽 | [轮廓偏移与笔划](https://yszhao91.github.io/rcmg/examples/showcase-polygon-offset.html) | 距离、连接/端帽、轮廓与预算 |
| 切分与区间截取 | [精确切分](https://yszhao91.github.io/rcmg/examples/showcase-curve-split.html) · [区间截取](https://yszhao91.github.io/rcmg/examples/showcase-curve-trim.html) | 原生参数、曲线族、有理权重与大坐标小特征 |
| 输出可编辑的 Bezier 偏移段 | [三次偏移拟合](https://yszhao91.github.io/rcmg/examples/showcase-cubic-offset-fit.html) | 原生参数、拟合容差、控制多边形与累计预算 |
| 曲线偏移和采样误差 | [平面](https://yszhao91.github.io/rcmg/examples/showcase-curve-offset-planar.html) · [空间](https://yszhao91.github.io/rcmg/examples/showcase-curve-offset-spatial.html) · [变距](https://yszhao91.github.io/rcmg/examples/showcase-curve-offset-variable.html) | 控制点、距离、采样策略、容差和预算 |
| 二维求交、误差与覆盖 | [线段](https://yszhao91.github.io/rcmg/examples/showcase-planar-line-query.html) · [Bezier](https://yszhao91.github.io/rcmg/examples/showcase-planar-bezier-query.html) | 尺度、浅角、重叠、多个交点与未认证域；原生f32的XY查询 |
| 一条曲线的自交 | [原参数与覆盖](https://yszhao91.github.io/rcmg/examples/showcase-planar-self-query.html) | 回折、单调证明、XY投影与首尾闭合；有界公开验收，未认证区域明确保留 |
| 保留原Line／Circle／Arc的解析偏移 | [直线](https://yszhao91.github.io/rcmg/examples/showcase-analytic-line-offset.html) · [圆与圆弧](https://yszhao91.github.io/rcmg/examples/showcase-analytic-circular-offset.html) | 左侧方向、精度、尺度、支持线/圆拾取和半径消失 |
| 大跨度原生参数与周期终点 | [原生参数保真](https://yszhao91.github.io/rcmg/examples/showcase-native-domain-mapping.html) | f32/f64、参数、控制点与周期回绕 |
| 曲线穿越、相切与搜索是否完成 | [曲线—平面求交](https://yszhao91.github.io/rcmg/examples/showcase-curve-plane-search.html) | 平面高度、曲线族、容差与区域预算 |
| 区间同一性与完整 XY 退化 | [重合证明](https://yszhao91.github.io/rcmg/examples/showcase-curve-coincidence-proof.html) · [XY 退化](https://yszhao91.github.io/rcmg/examples/showcase-curve-planar-degeneracy.html) | 双方参数范围、尺度、容差与舍入别名反例 |
| 极端尺度下方向角的真实导数 | [方向角自动微分](https://yszhao91.github.io/rcmg/examples/showcase-atan2-differentiation.html) | 方向、十进制尺度、求导变量和阶数 |
| 几何约束如何共同作用 | [矩形约束系统](https://yszhao91.github.io/rcmg/examples/showcase-constraint-system-rectangle.html) | 目标尺寸与初始几何；更多约束见侧栏 |
| 复杂 3D 布尔 | [齿形法兰与复合刀具](https://yszhao91.github.io/rcmg/examples/showcase-boolean-flange.html) | 调整外齿、孔数、孔径和厚度，切换差集通孔、交集芯料与并集凸台 |
| 复制后逐孔布尔与周期曲面 | [三维复制阵列](https://yszhao91.github.io/rcmg/examples/showcase-boolean-copy-array.html) | 数量、间距、尺寸和操作步骤 |
| 微小交体与数值表示的限制 | [三维布尔精度](https://yszhao91.github.io/rcmg/examples/showcase-boolean-precision.html) | 模型尺度、薄交体与存储精度情形 |

演示直接调用原生 Rust/WASM 内核，Three.js 只负责显示。参数编辑、预设、生成输入与种子重放用于测试不同情形；可查看原始回执、Rust 源码，复制并执行 JS/TS。预算拒绝、空结果与有效结果分别显示。完整覆盖和逐项验收见[示例目录](docs/examples/README.md)，一个成功案例不代表整个算法族已达标。

</details>

<details>
<summary>发行记录与安装渠道</summary>

> **[0.4.0 · Release 3 + 4](docs/releases/0.4.0.md)** 提供有限弧与草图编辑、实体面追踪、57 种几何关系、桥梁和洞门三维演示、原生 MCP。下方安装命令适用于 0.4.0 完成注册后。

> **历史版本 0.2.0。** 提供正式f64材料布尔、偏移/笔划、普通二维Delaunay及同源Voronoi凹/孔域裁剪。Rust与npm/TypeScript调用同一Owner，保原u64身份、重复点来源、邻接和原子编辑。npm公开10函数、11类、5枚举，不是26种算法。
> 源码/CI/Pages、注册安装与GitHub Release分别验收；当前渠道和限制见[版本台账](docs/releases/0.2.0.md)；请按台账核对各发行渠道。[接口与接入合同](docs/WEB_AND_RUST_USAGE.md)。

</details>

## 能力分类

下表子库名称统一带 `rcmg-` 前缀。数据类型、公开签名及限制以各子库 README 和 Rustdoc 为准。

| 分类 | 数据结构与代表能力 | 子库 |
| --- | --- | --- |
| 基础数据 | 泛型向量/矩阵/四元数、图、并查集、代际句柄、版本 DAG 与缓存关系 | `core`、`traits` |
| 数值计算 | 向外舍入区间、展开式判号、线性/稀疏代数、积分、自动微分、优化、统计与张量 | `scalar`、`linalg`、`calculus`、`optim`、`stats`、`tensor` |
| 几何与曲线曲面 | 图元、距离/投影/求交、Bézier/B 样条/NURBS、原生参数求值与微分 | `geometry`、`curve`、`surface` |
| 网格与拓扑 | 带孔三角化、受约束三角化、细分/属性传递、简化、B-Rep、材料域布尔与偏移 | `mesh`、`topo`、`algo` |
| 空间与碰撞 | BVH、KD/Octree 等索引、候选查询、碰撞与接触 | `spatial`、`collision` |
| 约束与领域计算 | 约束求解、CAD 特征/交换、刚体、机器人、BIM、游戏及自主系统计算 | `constraints`、`cad`、`physics`、`robot`、`bim`、`game`、`ai`、`autonomous` |
| 平台与交换 | SIMD/标量路径、GPU 接口、DXF 与显式语言绑定 | `simd`、`gpu`、`dxf`、`ffi` |

根 `rcmg` 按 feature 装配上述子库，也可直接依赖某个 Owner。[模块目录](docs/modules/README.md)列出公开入口，[主流能力审计](docs/architecture/mainstream-audit.md)区分已实现、部分、候选和未定位。模块名称、接口登记及测试数量都不是完整性或商业成熟度证明。

## Rust 快速接入

需要 **Rust 1.94+**。以下为0.4.0的crates.io接入方式；渠道状态以版本台账为准。固定源码接入方式另列于下方：

```toml
[dependencies]
rcmg = { version = "=0.4.0", default-features = false, features = ["algorithm"] }
```

也可在自己的 Cargo 项目中直接运行：

```sh
cargo add rcmg@0.4.0 --no-default-features --features algorithm
```

需要固定Git源码时，可将依赖替换为 `rcmg = { git = "https://github.com/yszhao91/rcmg", tag = "v0.4.0", default-features = false, features = ["algorithm"] }`。共享RCMG类型应统一来源/提交；注册包和Git包具有不同类型身份。

将下面完整程序放入 `src/main.rs`，执行 `cargo run`。它计算两条平行线段的最近点与平方距离区间：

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
    println!("squared distance interval = [{}, {}]", squared.lower(), squared.upper());
    Ok(())
}
```

坐标和绝对长度容差须使用同一单位；平方距离使用相应平方单位，角度用弧度。库不猜测米或毫米。泛型接口按原类型使用 `f32`/`f64`；不能据此推断全部 CAD 作者、存储与自动微分链已支持相同精度。

曲线的同一 `ParametricCurve<T>` / `Curve<T>` 支持原生 f32/f64 和前向 AD，含解析 Jet、控制点及返回 `Result` 的固定弧长；共同标量合同由 `rcmg-traits` 管理。CAD 直接投影变量并调用这些 Owner，作者仍为 f32。见[曲线合同与迁移](crates/rcmg-curve/PARAMETRIC_CONTRACT.md)，f64 切分、截取与可编辑偏移沿同一类型实现；偏移的采样误差不是连续区间证书，分支及全尺度精度有明确边界。

提交应用自己的 `Cargo.lock`。与 `xor-render`/`xor-ui` 组合时，所有 `rcmg-*` 使用上游验收过的同一完整 `rev`，避免公共类型身份分裂。根包默认 `full`；按需关系及可选 FFT 见 [Cargo.toml](Cargo.toml)和[接入说明](docs/WEB_AND_RUST_USAGE.md)。

## npm

```sh
npm install @xort/rcmg@0.4.0
```

`0.4.0` 包包含 `.d.ts`、Node 入口和浏览器入口。Node 从 `@xort/rcmg` 导入，自动同步初始化；浏览器从 `@xort/rcmg/web` 导入，先 `await init()`。它们的初始化方式不同。

**Node.js：** 保存为 `demo.mjs`，执行 `node demo.mjs`；根入口不调用 `init()`。

```js
import { triangulatePolygon } from '@xort/rcmg';

const indices = triangulatePolygon(
  new Float64Array([0, 0, 1, 0, 0, 1]),
  new Uint32Array([3]), 1e-9, 100000,
);
console.log(indices.length / 3); // 1
```

**浏览器 + TypeScript（Vite 项目）：** 放入 `src/main.ts`。`?url` 让打包器部署真正的 WASM 文件，避免依赖模块相邻路径猜测。

```ts
import init, { triangulatePolygon } from '@xort/rcmg/web';
import wasmUrl from '@xort/rcmg/web/rcmg_ffi_bg.wasm?url';

async function main() {
  await init({ module_or_path: wasmUrl });
  const indices: Uint32Array = triangulatePolygon(
    new Float64Array([0, 0, 1, 0, 0, 1]),
    new Uint32Array([3]), 1e-9, 100000,
  );
  console.log(indices.length / 3); // 1
}
void main();
```

Vite 的 TS 项目须包含 `vite/client` 类型。包内已有 `.d.ts`，不需要 `@types/rcmg`；TypeScript 使用 `moduleResolution: "Bundler"`，Node TS 项目使用 `"NodeNext"`。裸浏览器不能直接解析 npm 包名，需要 import map/实际模块 URL 和 WASM 文件部署；完整步骤见 [Web 接入](docs/WEB_AND_RUST_USAGE.md)与[包 README](https://www.npmjs.com/package/@xort/rcmg)。

| 使用方式 | 当前合同 |
| --- | --- |
| Rust 原生 | 按 crate/feature 使用结构与算法；平台与输入域逐项验收 |
| Rust 编译到 WASM | 继续使用 Rust API；文件、线程、Python、GPU 等需要宿主适配，不由编译成功自动获得 |
| npm 0.4.0 | 14 个函数及拥有型结果/选项/图类、枚举；保留七个原函数：`segmentClosestPair`、`triangulatePolygon`、`transformPoints4`、`sampleBezier3`、`queryBvh`、`isolatePolynomialRoots`、`samplePolynomial` |
| 网页演示消费者 | 使用同一内核的独立 `runExample` 演示 ABI；不是新增的稳定 npm 通用 API |

跨 WASM 的数组有复制成本；预算通常为工作项/点数，不是毫秒或进程峰值内存。大计算由宿主放入 Worker。正式绑定、演示 ABI、平台编译与实际运行分开记录。

## 使用边界与 Release 状态

- 平面材料布尔、轮廓偏移与采样曲线偏移是不同合同；采样弦差不是任意曲线的连续精度证书。
- 严格 PSLG 输入须预先分割为不交叉原子约束。候选查询不是精确命中；拒绝、未知、未收敛和空结果不能混为成功。
- 旧点列平移接口已退役；材料域偏移、曲线偏移与实体偏移须按各自输入域使用。CUDA/CANN 未实现后端明确拒绝，不返回假成功；GPU 接口存在不代表已验加速。
- 指定原生 f64/Curve/AD 合同已有界验收；BRep 作者仍为 f32，非线性完备证书、一般曲面关系及全部算法的生产规模仍有缺口。八孔与Curve性能只适用于已记录的机器、优化配置和语料，包的实际可用性、消费者运行证据与发行标签分别核对，不能用一个渠道的成功代替另一渠道，详见[审计与实施顺序](docs/architecture/mainstream-audit.md)。

[变更与 API 迁移](docs/CHANGELOG.md)记录当前变更。GitHub 推送、CI、Pages、Cargo 归档验证和注册发布分别验收；`preview` 不是正式 Release，打包成功也不是 crates.io 安装成功。

## 文档与贡献

[阅读路线](docs/START_HERE.md) · [模块目录](docs/modules/README.md) · [API 速查](docs/RCMG-API-REFERENCE.md) · [源码示例](examples/showcase/README.md) · [贡献指南](docs/CONTRIBUTING.md) · [架构与唯一 Owner](ARCHITECTURE.md) · [文档目录](docs/README.md)

改动须保留规范数据、单位、错误/预算合同和唯一算法 Owner，并提供独立参考结果、原生/WASM 验证与可调示例。中英文 README 覆盖相同范围；共享实验页不代表全站均已翻译。

采用 [MIT](LICENSE-MIT) 或 [Apache-2.0](LICENSE-APACHE)。第三方源码和数据保留各自声明；发行物的 `SOURCES.json`、许可附件与包内来源记录用于追溯。
