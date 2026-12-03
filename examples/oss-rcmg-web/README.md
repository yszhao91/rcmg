# RCMG JavaScript / WebAssembly 示例

本示例通过 `rcmg-ffi/javascript` 调用真实 Rust 算法，包含几何实验室、四组数据与算法实验、示例目录。它不依赖 Xor App、npm 或 WebGPU；Canvas 2D 只展示原算法返回的数据。

[main.mjs](main.mjs)负责模块加载和绘图，[contract.mjs](contract.mjs)由浏览器与 Node 共用，核对平方距离区间包含 4、8 个三角形、材料面积 12、孔不填面、边界点来源，以及四类预期拒绝。

[labs.html](labs.html)提供矩阵、曲线、BVH 和多项式实验；[catalog.html](catalog.html)读取唯一 `docs/examples/catalog.json`，分别呈现源码、编译、运行、交互与线上验证状态。页面可访问不代表所有模块已完成，也不代替真实浏览器验收。

## 构建和本地运行

需要 Rust 1.94+、Node.js、`wasm32-unknown-unknown` 和匹配 lock 的 wasm-bindgen CLI。本候选使用 0.2.118。

以下从**独立 RCMG 仓库根**执行：

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.118 --locked
cargo build -p rcmg-ffi --features javascript --target wasm32-unknown-unknown
wasm-bindgen target/wasm32-unknown-unknown/debug/rcmg_ffi.wasm --target web --out-dir examples/oss-rcmg-web/pkg
node examples/oss-rcmg-web/serve.mjs
```

从 **Xor 根**执行时，将 Cargo 命令改为 `cargo build --manifest-path rcmg/Cargo.toml -p rcmg-ffi --features javascript --target wasm32-unknown-unknown`，启动命令改为 `node examples/oss-rcmg-web/serve.mjs --layout xor`；WASM 输入路径必须对应实际 target。Xor 内先通过原构建空间准入并使用统一 target，保持 `CARGO_INCREMENTAL=0`。

服务默认使用独立导出布局并核对 `SOURCES.json`；源码布局须显式指定。它只公开示例目录和一个经过布局校验的目录 JSON，不开放上级目录或私有资源。自行复制单页不满足独立导出合同。

浏览器打开服务打印的 localhost 地址。不要用 `file://`。页面先运行原基线合同：平方距离区间包含 4、8 个三角形与面积 12，中央孔为空。交互预设有自己的结果，不能将基线数值当作所有输入的预期值。失败显示原错误，不把旧画面当成新输入成功。

## 实际交互覆盖

| 页面 | 预设与独立预期 | 可编辑输入与显示 |
| --- | --- | --- |
| 线段最近点 | 平行 d²=4、相交 d²=0、异面 d²=4、点退化 d²=4 | 四个 XYZ 端点和四类容差；最近参数、两点坐标、距离区间与固定斜投影视图 |
| 多边形三角化 | 凸：面积 24 / 2 三角；凹：18 / 4；单孔：32 / 8；双孔：50 / 14 | 环 JSON、容差、工作预算；材料域/孔、原顶点标号和三角索引 |
| 矩阵与点变换 | 平移、旋转；原 Mat4 × XYZW | 列主序矩阵、点/方向、预算；原输入与返回坐标，不自动透视除法 |
| 三次曲线 | 平面拱形、空间曲线；原 NurbsCurve 求值 | 四个 XYZ 控制点、样本数、预算；控制多边形与实际采样点 |
| BVH 区域查询 | 局部查询、无命中 | 包围盒、查询盒、节点/候选预算；原对象索引、树节点和命中 |
| 多项式实根 | 三个互异根、重复根 | 升幂系数、区间、容差、深度和样本预算；原核根区间/残差/重数/终止状态及采样曲线 |

点击运行才调用同一 Rust/WASM 内核，页面展示实际 JS 调用。斜投影中线条重叠不代表三维相交。输入适配不修补拓扑、不改变坐标；最终数值与几何资格由原算法判断。

同步演示的 JSON 最多 65,536 字符、总计 256 顶点；每环至少三个有限数值 XY，JSON 字符串数值不接受。距离容差须正有限，工作预算须为 0–1,000,000 的整数；0 用于观察真实预算拒绝，再增大预算重试。线段四类容差非负，进一步资格由 Rust 核检查。这些页面限制不等于完整 Rust API 的统一上限。

四组新实验同样限制输入 JSON 为 65,536 字符，曲线/多项式图示采样为 2–2,048 个点。BVH 使用原 f32 数据合同，仅接受可精确往返且处于安全范围内的坐标；不能以 f64 参数表象掩盖窄化。根隔离报告深度耗尽，不把它算成收敛。数值输入与返回布局以独立仓库的 `crates/rcmg-ffi/src/javascript.rs` 和各所属叶为准；Xor 源树加 `rcmg/` 前缀。

## 可复制 JS 调用

放在经 HTTP 提供的 ES Module 中，生成的 `pkg` 与该文件相邻：

```javascript
import init, { segmentClosestPair, triangulatePolygon } from "./pkg/rcmg_ffi.js";
await init();

const pair = segmentClosestPair(
  new Float64Array([0, 0, 0, 1, 0, 0, 0, 2, 0, 1, 2, 0]),
  new Float64Array([1e-6, 1e-12, 1e-8, 1e-10]),
);
console.log("平方距离区间", pair[8], pair[9]);

const triangles = triangulatePolygon(
  new Float64Array([0, 0, 4, 0, 4, 4, 0, 4, 1, 1, 1, 3, 3, 3, 3, 1]),
  new Uint32Array([4, 8]),
  1e-9,
  100000,
);
console.log("原顶点三角索引", triangles);
```

### 数组合同

| 接口 | 输入 | 输出 |
| --- | --- | --- |
| `segmentClosestPair` | 12 个 f64，依次两条线段的起终点 XYZ；4 个容差为绝对长度、相对、弧度、无量纲参数 | 11 个 f64：`[t1,t2,p1x,p1y,p1z,p2x,p2y,p2z,d2Lower,d2Upper,coordinateError]` |
| `triangulatePolygon` | 平铺 f64 XY；累计环末索引，外环在先、后续为孔；长度容差与工作预算 | 原输入顶点索引，每三项一个三角形 |
| `transformPoints4` | 16 个列主序 f64、平铺 XYZW、工作预算 | 同长度 XYZW，不除以 w |
| `sampleBezier3` | 四个 XYZ 控制点、[0,1] 内参数、工作预算 | 每个参数对应的 XYZ |
| `queryBvh` | 每盒 `[minXYZ,maxXYZ]`、查询盒、节点/候选预算 | 头部 `[节点数,命中数,访问数,候选数]`，每节点 9 项，最后为原对象命中索引 |
| `isolatePolynomialRoots` | 升幂系数、闭区间、三容差、最大深度 | 头部 `[终止状态,互异根数,细分数,区间数]`，每区间 `[下界,上界,估计,残差,重数]`；状态 0 收敛、1 深度耗尽 |
| `samplePolynomial` | 升幂系数、采样参数、工作预算 | 原多项式求值；图形不在 JS 再实现求值 |

单环不重复首点。长度、几何、数值范围和预算错误抛异常，不转换为未相交或空网格。绑定以 f64 数组传输；`queryBvh` 的唯一内核仍使用 f32，只接受能精确往返且满足安全范围的坐标，其余接口以各自原核合同为准。宿主统一单位，距离平方和面积对应平方单位。

这些绑定只覆盖全库的一小部分；完整 Rust API 仍可由 Rust/WASM 应用直接调用。实际调用代码由各实验面板按当前输入显示。跨 JS/WASM 的数组有复制，大任务应在宿主 Web Worker 中调用同一模块。工作预算是原算法检查点计数，不是机器指令、毫秒或完整内存预算。

## Node 验收

在相同构建结果上生成 Node 包并执行：

```powershell
wasm-bindgen target/wasm32-unknown-unknown/debug/rcmg_ffi.wasm --target nodejs --out-dir examples/oss-rcmg-web/pkg-node
node examples/oss-rcmg-web/check-node.mjs
node examples/oss-rcmg-web/check-demo.mjs
node examples/oss-rcmg-web/check-labs.mjs
python tools/examples_catalog.py check --layout standalone
```

`check-node.mjs` 保留原基线；`check-demo.mjs` 覆盖几何预设、输入拒绝与重试；`check-labs.mjs` 核对新增导出、解析结果、数据归属、非法输入及预算耗尽后恢复。目录工具检查来源、Cargo 示例和单一状态表，不执行算法。Xor 源树使用 `python rcmg/tools/examples_catalog.py check --layout xor`。

实际结果与原始证据路径统一登记在 `docs/examples/catalog.json`；不在 README 复制逐轮通过数或将旧构建结果套用到新代码。

Node 验证数值与异常；浏览器另验证模块加载、页面绘图和 Web ABI，二者不互相替代。所有 `pkg*` 为可重建制品，不作为手工维护的源码。

## GitHub Pages

文档站已公开于 [yszhao91.github.io/rcmg/](https://yszhao91.github.io/rcmg/)，交互入口为 `/rcmg/labs.html`。`demos/` 中的 WASM 是文档组件所用的资源路径，原 HTML 留作独立原始宿主测试。独立仓库先生成上述真实 `pkg`，执行 `cargo doc --no-deps -p rcmg`，再运行 `python scripts/build_site.py --output _site`、`npm ci --prefix docs` 与 `npm --prefix docs run docs:build -- --assets-root _site`。最终站点为 `docs/.vitepress/dist/`，`_site` 是资源阶段。脚本不构建 WASM/API；需要真实 `target/doc/rcmg/index.html`，输出目录必须尚不存在。

默认分支的 `.github/workflows/pages.yml` 先检查独立目录再构建和部署，PR 只构建；Settings → Pages → Source 须选择 GitHub Actions。配置存在或上传制品不证明实际部署/执行；上线后仍需打开页面核对几何、四组数据实验、非法输入后恢复及目录筛选。线上状态只依据统一目录中的真实证据。
