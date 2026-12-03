# RCMG 原生与 Web 示例 / Native and Web showcase

这是 RCMG 的独立示例消费者：Rust CLI 与浏览器 WASM 调用相同的示例函数，计算复用原所属库。
它不维护算法副本，也不替代正式 `rcmg-ffi` 或 `@xort/rcmg` 的公共绑定合同。

An independent example consumer. Native Rust and WebAssembly share the same case functions and call the original RCMG owners. Three.js only displays the returned coordinates and meshes. This demo ABI is separate from the production FFI/npm API.

## 查找案例 / Find a case

全部入口、预设、来源和六阶段验收统一维护在 [catalog.json](../../docs/examples/catalog.json)，网页实验室读取同一份数据。
按问题浏览数值计算、几何查询、布尔、曲面、网格、求解、物理和领域适配；能力表还显示没有交互示例的注册能力。
一个示例只证明所列合同，不代表同类全部算法或整个库已经达到生产标准。

The [single catalog](../../docs/examples/catalog.json) owns case metadata, presets and verification status. The web explorer displays the same catalog, original Rust code, runnable JavaScript/TypeScript and explicit missing examples. Registration and representative demos are not full implementation coverage.

## 随机调试参数 / Random debug inputs

每个交互案例提供“随机参数”和“按种子生成”。随机的是当前算法有效输入域内的数值、维度或形状参数，不只是切换固定预设；仍可编辑完整 JSON。
相同案例、种子和输入生成器版本可复现参数；生成器使用平台 WebCrypto 展开种子，不提供生产随机数 API，也不修改算法结果。完整输入和原生命令可复制，用于复现失败。

Every interactive case supports fresh random inputs and explicit seed replay. The generator varies valid parameters rather than selecting a fixed preset. Replay uses the same case, seed and generator version; exact JSON and the native command remain copyable. Platform WebCrypto expands the debug seed, with no new production RNG API. Bounded samples are not exhaustive fuzzing or proof of numerical completeness.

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
- 三维布尔案例验证闭合三角网格立方体的集合运算，不宣称任意精确曲面布尔；CAD 挤出不代表完整 XDM 交互，BIM 工程量不代表完整 IFC 几何。
- 页面单次耗时包含宿主开销，不是生产性能认证。原生独立 oracle、跨平台结果、网页交互和线上部署分别验收。

Input is bounded to 64KiB plus per-case budgets. Returned diagnostics and termination states remain explicit. Native numerical tests, native/WASM comparison, browser interaction and public deployment are separate verification stages. Timings on the page are not benchmarks; no claim of comprehensive algorithm coverage is made.
