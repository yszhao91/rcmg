# @PACKAGE@

RCMG 的有限 Rust / WebAssembly 绑定候选。**当前为 7 个 API，不是完整 RCMG JavaScript API**。算法仍来自原 Rust 库；包不依赖 Xor App，也没有 npm 运行时依赖。

| API | 数据与范围 |
| --- | --- |
| `segmentClosestPair` | 两段的四个 XYZ、四类容差；最近点和距离证书 |
| `triangulatePolygon` | 平铺 XY、环末索引、容差及工作预算；原点三角索引 |
| `transformPoints4` | 列主序 16 值矩阵、平铺 XYZW；不自动除 w |
| `sampleBezier3` | 四个 XYZ 控制点、[0,1] 参数；f64 三次 Bezier 样本 |
| `queryBvh` | f64 传输的盒数据，必须精确往返原 f32；原树 bounds/子索引/源 ID 与命中 |
| `isolatePolynomialRoots` | 最多八次升幂系数；原根区间、残差与终止状态，深度限制不等于收敛 |
| `samplePolynomial` | 同一多项式的 f64 离散样本 |

完整数组布局及有限/预算要求保留在生成的 TypeScript 声明中。非法输入抛错，不转换为空结果。同步重任务宜由宿主在 Web Worker 运行；本包不暗中创建工作线程。

## Node.js：CommonJS 或 ESM

```js
// CommonJS：const { samplePolynomial } = require('@PACKAGE@');
import { samplePolynomial } from '@PACKAGE@';
console.log(samplePolynomial(new Float64Array([1, 2]), new Float64Array([3]), 32));
// Float64Array [7]
```

Node 入口使用 wasm-bindgen 的原同步 CommonJS 初始化。ESM 只重导出同一实例，`/node` 是相同入口。不要在 Node 入口调用浏览器的 `init`。

## 浏览器与 TypeScript

```ts
import init, { sampleBezier3 } from '@PACKAGE@/web';
await init();
const points: Float64Array = sampleBezier3(
  new Float64Array([0,0,0, 0,4,2, 4,4,2, 4,0,0]),
  new Float64Array([0, 0.5, 1]), 100,
);
```

浏览器使用原异步 `init`，默认从模块相邻位置读取 `rcmg_ffi_bg.wasm`。打包器必须保留该相邻资源，或显式传入 `await init({module_or_path: wasmUrlOrBytes})`。裸浏览器需要 import map 或使用部署后的 `/web/rcmg_ffi.js` URL；不能把裸包名直接当 URL。服务器应返回 `application/wasm`，不支持直接通过 `file://` 载入。

根条件入口在 Node 选择 Node，在浏览器/非 Node 工具选择 Web。显式 `/web` 最便于声明初始化合同。TypeScript 使用 `NodeNext` 或 `Bundler` 解析包的条件类型，不需要第三方 `@types`。

## 候选与发布边界

此包默认 `private: true`，可 `npm pack` 与离线安装，生成工具不会发布。scope 权限、版本占用、第三方链接许可闭包和最终源码/制品一致性必须在发布前核验；当前状态见 `PROVENANCE.json`。这里的仓库许可证不替代各链接依赖的许可证。

打包依据：[Node 条件导出](https://nodejs.org/api/packages.html#conditional-exports)、[wasm-bindgen 部署目标](https://wasm-bindgen.github.io/wasm-bindgen/reference/deployment.html)、[TypeScript 包导出解析](https://www.typescriptlang.org/docs/handbook/modules/reference.html#packagejson-exports)。工具读取日期：2026-12-03。
