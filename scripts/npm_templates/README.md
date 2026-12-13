# @PACKAGE@ — Rust Common Math & Geometry

[中文](#中文) · [English](#english) · [源码 / Source](https://github.com/yszhao91/rcmg) · [在线实验 / Live labs](https://yszhao91.github.io/rcmg/labs.html)

## 中文

RCMG 的 Rust / WebAssembly 数学与几何绑定，供 Node.js、浏览器和 TypeScript 调用。**当前包含 @API_SCOPE_CN@，不是完整 RCMG JavaScript API**。27 个 Rust 子库的公开数据结构不会自动成为 JS 导出。算法仍由原 Rust 内核实现；本包不依赖 Xor App，没有 npm 运行时依赖，链接的 Rust 依赖许可仍需保留。

### 安装与调用方式

本版本的安装命令为 `npm install @PACKAGE@@@VERSION@`；发布前可用 `npm install ./实际包文件.tgz` 验证同一制品。是否已上传及可用标签以 npm 注册站为准，`PROVENANCE.json` 提供对应源码、编译和许可材料的身份。

Node 的根入口和 `/node` 同步初始化；ESM 重导出同一 CommonJS 实例，不调用浏览器的 `init`：

```js
import { samplePolynomial } from '@PACKAGE@';
// CommonJS: const { samplePolynomial } = require('@PACKAGE@');
console.log(samplePolynomial(new Float64Array([1, 2]), new Float64Array([3]), 32));
// Float64Array [7]
```

浏览器使用 `@PACKAGE@/web`，先 `await init()`。TypeScript 使用 `NodeNext` 或 `Bundler` 解析包的条件类型，无需第三方 `@types`。下面[七接口示例](#seven-api-examples)共用同一初始化。

浏览器默认读取模块相邻的 `rcmg_ffi_bg.wasm`。打包器应保留该资源，或显式调用 `await init({ module_or_path: wasmUrlOrBytes })`。裸浏览器需 import map 或实际部署后的 `/web/rcmg_ffi.js` URL，不能把裸包名当 URL；通过 HTTP(S) 服务，WASM 类型为 `application/wasm`，不支持 `file://`。根条件入口在 Node 选 Node，非 Node 工具选 Web；显式 `/web` 能更清楚表达异步初始化合同。


浏览器 + TypeScript（Vite 项目，包含 `vite/client` 类型）的完整初始化示例：

```ts
import init, { samplePolynomial } from '@PACKAGE@/web';
import wasmUrl from '@PACKAGE@/web/rcmg_ffi_bg.wasm?url';

async function main() {
  await init({ module_or_path: wasmUrl });
  const values: Float64Array = samplePolynomial(
    new Float64Array([1, 2]), new Float64Array([3]), 32,
  );
  console.log(values[0]); // 7
}
void main();
```

`?url` 负责把真实 WASM 文件交给打包器部署；`.d.ts` 随包提供，不需要 `@types/rcmg`。Rust/Cargo 的安装、feature 和完整调用示例见[库 README](https://github.com/yszhao91/rcmg#rust-快速接入)，npm 包不是 Rust Cargo 包。

### 能力与限制

| API | 数据结构与计算 | 适用边界 |
| --- | --- | --- |
| `segmentClosestPair` | 两线段四个 XYZ、四类容差 → 最近点与平方距离区间 | 容差顺序：绝对长度、相对、弧度、无量纲参数 |
| `triangulatePolygon` | 平铺 XY、累计环末索引 → 原顶点三角索引 | 外环在先、孔随后；长度容差和工作预算 |
| `transformPoints4` | 列主序 16 值矩阵 × 平铺 XYZW | 不自动除以 w，最多 65536 个向量 |
| `sampleBezier3` | 四个 XYZ 控制点、[0,1] 参数 → 三次曲线样本 | 原 f64 NURBS 求值，最多 65536 点 |
| `queryBvh` | AABB 和查询盒 → 原节点、命中 ID 与遍历统计 | 原 f32 BVH；坐标须精确往返 f32，绝对值 ≤ f32::MAX/4，最多 4096 盒 |
| `isolatePolynomialRoots` | 升幂系数、闭区间与容差 → 根区间、残差、终止状态 | 最多八次、深度 1..128；深度耗尽不代表收敛，重数为估计 |
| `samplePolynomial` | 升幂系数与参数 → 函数值 | 最多八次、65536 点；有限输入产生非有限结果仍拒绝 |

所有绑定同步计算，非法输入或预算拒绝会抛错，不转换为空结果。数组跨 WASM 有复制；`maxWork` 是高层工作项，不是毫秒、指令数或完整内存上限。BVH 构建是有输入上限的同步步骤，查询预算不限制构建；求根另有展开式容量及 2000000 分量操作上限。宿主应将大任务放入 Worker，本包不暗中创建线程。

输入坐标与长度容差使用同一单位，平方距离用单位²。完整数组布局见[返回布局](#result-layouts)和随包 `.d.ts`，当前版本的函数/类/枚举清单见 `API_SURFACE.json`。未列入显式出站面的曲面、三维CAD操作、领域与GPU功能不能据此视为JS已支持。

## English

RCMG provides Rust/WebAssembly mathematics and geometry bindings for Node.js, browsers and TypeScript. **The current surface contains @API_SCOPE_EN@, not a complete RCMG JavaScript API.** Public data structures in the 27 Rust crates are not automatically exported to JS. Algorithms use their original Rust kernels. This package does not depend on the Xor App and has no npm runtime dependencies; linked Rust dependency licenses still apply.

### Installation and entry points

Install this version with `npm install @PACKAGE@@@VERSION@`, or validate the same artifact before publication with `npm install ./actual-package-file.tgz`. Availability and tags come from the npm registry. `PROVENANCE.json` identifies the corresponding source, build and license materials.

The Node root and `/node` entries initialize synchronously. ESM re-exports the same CommonJS instance; do not call the browser's `init`:

```js
import { samplePolynomial } from '@PACKAGE@';
// CommonJS: const { samplePolynomial } = require('@PACKAGE@');
console.log(samplePolynomial(new Float64Array([1, 2]), new Float64Array([3]), 32));
// Float64Array [7]
```

Browsers use `@PACKAGE@/web` and must `await init()`. TypeScript should use `NodeNext` or `Bundler` package resolution; no external `@types` package is needed. The [seven API examples](#seven-api-examples) below share one initialization.

Web initialization loads the adjacent `rcmg_ffi_bg.wasm` by default. Bundlers must preserve that asset, or pass `await init({ module_or_path: wasmUrlOrBytes })`. A bare browser needs an import map or the deployed `/web/rcmg_ffi.js` URL; a bare package specifier is not a URL. Serve over HTTP(S), with `application/wasm`; loading via `file://` is unsupported. Root conditional exports select Node in Node and Web elsewhere. Explicit `/web` makes the async initialization contract clear.


Complete browser + TypeScript initialization for a Vite project with `vite/client` types:

```ts
import init, { samplePolynomial } from '@PACKAGE@/web';
import wasmUrl from '@PACKAGE@/web/rcmg_ffi_bg.wasm?url';

async function main() {
  await init({ module_or_path: wasmUrl });
  const values: Float64Array = samplePolynomial(
    new Float64Array([1, 2]), new Float64Array([3]), 32,
  );
  console.log(values[0]); // 7
}
void main();
```

`?url` makes the bundler deploy the actual WASM asset. Types are bundled; no `@types/rcmg` is required. For Rust/Cargo installation, features and a complete call example, see the [library README](https://github.com/yszhao91/rcmg/blob/HEAD/README.en.md#rust-quick-start). The npm package is not a Rust Cargo package.

### Capabilities and limits

| API | Data structures and computation | Supported bounds |
| --- | --- | --- |
| `segmentClosestPair` | Four XYZ endpoints and four tolerances → closest points and squared-distance interval | Tolerances: absolute length, relative, radians, dimensionless parameter |
| `triangulatePolygon` | Flat XY and cumulative ring ends → triangles of original vertex indices | Outer ring first, then holes; length tolerance and work budget |
| `transformPoints4` | Column-major 16-value matrix × flat XYZW | No automatic division by w; at most 65536 vectors |
| `sampleBezier3` | Four XYZ control points and [0,1] parameters → cubic samples | Original f64 NURBS evaluation; at most 65536 points |
| `queryBvh` | AABBs and query box → original nodes, hit IDs and traversal statistics | Original f32 BVH; exact f32 round-trip required, absolute coordinates ≤ f32::MAX/4, at most 4096 boxes |
| `isolatePolynomialRoots` | Ascending coefficients, closed interval and tolerances → root intervals, residuals, termination | Degree ≤ 8, depth 1..128; depth exhaustion is not convergence; multiplicity is an estimate |
| `samplePolynomial` | Ascending coefficients and parameters → values | Degree ≤ 8, at most 65536 points; nonfinite results are rejected even for finite input |

Bindings compute synchronously. Invalid inputs and budget failures throw rather than become empty results. WASM boundaries copy arrays. `maxWork` counts high-level work, not milliseconds, instructions or total memory. BVH construction is an input-bounded synchronous step; query budgets do not bound construction. Root isolation also has expansion-capacity and 2000000 component-operation limits. Use a host-managed Worker for large jobs; the package creates no hidden threads.

Coordinates and length tolerances share one unit; squared distance uses unit². See [result layouts](#result-layouts), the included `.d.ts` and `API_SURFACE.json` for this version's explicit surface. Unlisted surfaces, 3D CAD operations, domains and GPU functionality are not thereby available to JS.

@RELEASE2_GUIDE@

## Seven API examples

以下为可直接接入的 TypeScript 浏览器调用。Examples below use the browser entry and actual Rust/WASM kernels. For Node, import the same named functions from `@PACKAGE@` and omit `init`.

```ts
import init, {
  segmentClosestPair, triangulatePolygon, transformPoints4, sampleBezier3,
  queryBvh, isolatePolynomialRoots, samplePolynomial,
} from '@PACKAGE@/web';
await init();

// 1. 平行线段 / Parallel segments: squared distance encloses 4.
const pair = segmentClosestPair(
  new Float64Array([0,0,0, 1,0,0, 0,2,0, 1,2,0]),
  new Float64Array([1e-6, 1e-12, 1e-8, 1e-10]),
);
console.log(pair[8] <= 4 && pair[9] >= 4); // true

// 2. 单孔方形 / Square with a hole: 8 triangles, material area 12.
const triangles = triangulatePolygon(
  new Float64Array([0,0, 4,0, 4,4, 0,4, 1,1, 1,3, 3,3, 3,1]),
  new Uint32Array([4, 8]), 1e-9, 100000,
);
console.log(triangles.length / 3); // 8

// 3. 列主序平移 / Column-major translation, preserving homogeneous w.
const transformed = transformPoints4(
  new Float64Array([1,0,0,0, 0,1,0,0, 0,0,1,0, 2,1,0,1]),
  new Float64Array([0,0,0,1]), 64,
);
console.log(Array.from(transformed)); // [2, 1, 0, 1]

// 4. 三次曲线 / Cubic curve; middle sample is [2, 3, 1.5].
const curve = sampleBezier3(
  new Float64Array([0,0,0, 0,4,2, 4,4,2, 4,0,0]),
  new Float64Array([0, 0.5, 1]), 100,
);
console.log(Array.from(curve.slice(3, 6))); // [2, 3, 1.5]

// 5. BVH 原身份 / BVH returns original input IDs.
const bvh = queryBvh(
  new Float64Array([0,0,0, 1,1,1, 3,3,3, 4,4,4]),
  new Float64Array([0.25,0.25,0.25, 0.75,0.75,0.75]), 64, 64,
);
console.log(Array.from(bvh.slice(4 + 9 * bvh[0]))); // [0]

// 6. x²−1：两个根 / Two roots, -1 and +1.
const roots = isolatePolynomialRoots(
  new Float64Array([-1, 0, 1]), new Float64Array([-2, 2]),
  new Float64Array([1e-7, 1e-9, 1e-12]), 64,
);
console.log(roots[0], roots[1]); // 0 (converged), 2 distinct roots

// 7. 1+2x 在 x=3 / Evaluate 1+2x at x=3.
const values = samplePolynomial(new Float64Array([1, 2]), new Float64Array([3]), 32);
console.log(values[0]); // 7
```

## Result layouts

| 返回 / Result | 布局 / Layout |
| --- | --- |
| Segment | `[t1,t2,p1x,p1y,p1z,p2x,p2y,p2z,d2Lower,d2Upper,coordinateError]` |
| Polygon | 每三项为原输入顶点索引 / triples of original input vertex indices |
| Transform / Bézier / polynomial | 平铺 XYZW / flat XYZW; 平铺 XYZ / flat XYZ; 每参数一个值 / one value per parameter |
| BVH | Header `[nodeCount,hitCount,visitedNodes,candidates]`; each node `[minX,minY,minZ,maxX,maxY,maxZ,left,right,id]`; then hit IDs. 内节点 / internal `id=-1`; leaf `left=right=-1`. |
| Roots | Header `[termination,distinctRoots,subdivisions,intervalCount]`; each interval `[lower,upper,estimate,residual,multiplicity]`. `termination=0`: converged; `1`: depth limit. 容差 / tolerances `[parameter,residual,multiplicityDiagnostic]`. |

## 来源、许可与贡献 / Provenance, licensing and contribution

代码采用 MIT 或 Apache-2.0，包内保留对应原文及 `licenses/` 链接依赖附件。详见 `PROVENANCE.json`；根许可不能替代第三方许可。缺失精度/预算/退化输入合同或示例，可向[原仓库](https://github.com/yszhao91/rcmg)提交 issue；通用算法应修在原 Rust Owner，而非在 JS 再实现一套。

Code is MIT OR Apache-2.0, with the license texts and linked dependency notices in `licenses/`. See `PROVENANCE.json`; the root license does not replace third-party terms. Report missing accuracy/budget/degeneracy contracts or examples in the [source repository](https://github.com/yszhao91/rcmg). Fix shared algorithms in their Rust owner rather than duplicating them in JS.

官方合同 / Official references: [Node conditional exports](https://nodejs.org/api/packages.html#conditional-exports), [wasm-bindgen deployment targets](https://wasm-bindgen.github.io/wasm-bindgen/reference/deployment.html), [TypeScript package exports](https://www.typescriptlang.org/docs/handbook/modules/reference.html#packagejson-exports).
