# RCMG 独立 Rust / Web 使用边界

本页说明接入合同与复验方法；示例入口、完成度、待验项和实际运行证据统一维护在[示例目录](examples/catalog.json)，不从本页的命令推断已通过。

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
| `rcmg-ffi/javascript` | 显式 JavaScript 接口；基础用例包括线段最近点证书和多孔平面三角化，不是全库自动绑定 |

原数学公开类型、边界检查、来源身份、数值错误、取消与预算合同不因平台变化而放宽。宿主负责把业务单位统一后传入，算法和 JS 桥不偷偷把米、厘米互换。

## 独立 Rust 消费者

Xor 源码树中的 `examples/oss-rcmg-rust` 是独立 workspace，不继承 Xor 的依赖。它通过根 facade 调用原 checked 线段最近点和带孔三角化，核对真实平方距离 4、8 个三角形、材料面积 12。

源码树使用本地依赖：

```toml
rcmg = { path = "../../rcmg", default-features = false, features = ["algorithm"] }
```

目标远端为 `https://github.com/yszhao91/rcmg`；远端创建并完成验证后可把 `path` 替换为 `git` 和固定 `rev`。若示例导出到独立 RCMG 仓库 `examples/oss-rcmg-rust`，本地路径改为 `../..`。Git 可使用 workspace path 依赖；crates.io 发布仍需逐依赖发布、校验许可与版本，不由 repository 元数据自动完成。

## JavaScript 入口

`rcmg-ffi` 使用可选 `wasm-bindgen = 0.2.118`，由 `javascript` feature 选入；具体计算依赖以该 crate 的 manifest 为准，Python 与 NumPy feature 不被连带启用。绑定只把数组变成原公共类型，调用原内核，再把结果或错误交回 JavaScript。下列是基础接入用例，新增接口的实际覆盖与验收仍查统一目录。

- `segmentClosestPair`：12 个 f64 端点分量和 4 个容差分量，返回两个参数、两个原坐标最近点、真实平方距离保守区间及坐标误差界。数值域/精度拒绝会抛异常，不能按未相交处理。
- `triangulatePolygon`：平铺 f64 XY、累计环末索引、长度容差和工作预算。外环在先，后续为孔；返回原点索引三元组。原内核的错误和停止继续传出，不返回空网格伪装成功。

`examples/oss-rcmg-web` 是不依赖 npm 的消费者，分别提供浏览器模块加载、可视化结果和 Node WASM 验收。页面执行真实距离/带孔三角化，核对面积、孔空域、所有边界点身份和预期拒绝。生成的 `pkg` 与 `pkg-node` 不作为源码提交。

数组传输会复制到 WASM，结果也会跨边界复制；不宣称零拷贝。三角化同步执行，预算是高层工作项，不是毫秒、机器指令或完整内存上限；后端一次插点/约束操作不可细粒度中断。大任务由宿主放入 Web Worker，并管理任务与资源寿命。

## 平台边界与待验项

| 能力 | 边界 |
| --- | --- |
| Rust `wasm32-unknown-unknown` | 编译可链接不表示所有 std API 可运行；浏览器执行须独立记录 |
| BIM 文件读写 | `ifc_io` 的 `std::fs` 路径入口不能直接访问浏览器文件；宿主需提供数据后使用内存接口，不宣称本轮已补齐所有内存 IO |
| CAD 序列化/网格路径读取 | 路径 IO 属宿主；参数计算、内存格式与路径 API 分开验收 |
| CAD DXF | Xor 中依赖 `vendor/cadcraft-dxf`；独立导出必须带原许可闭包并调整该唯一依赖路径，不能缺库发布 |
| Python/NumPy/C ABI | 与 JavaScript 为不同调用面；Python 依赖宿主 Python，不是浏览器能力 |
| `rcmg-gpu` | 可选旧 wgpu 0.19 后端及其他后端声明；本轮不升级/认证 GPU，名称不证明实际 GPU 功能完整 |
| 全库 JS API | 不自动绑定；按 `rcmg-ffi` 实际导出与示例目录检查每项覆盖。新增桥接仍调用原 Owner，未验接口不计入已可运行示例 |
| `no_std` | 某些子库支持不等于根 facade 全功能支持；本轮目标是 Rust native 与 Rust/WASM，不替代 no_std 专项 |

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
