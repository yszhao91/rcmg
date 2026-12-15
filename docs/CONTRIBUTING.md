# RCMG 贡献指南

本页说明如何提交可复现、可审核的源码和文档变更。能力入口见 [README](../README.md)，唯一归属与当前依赖规则见 [ARCHITECTURE.md](../ARCHITECTURE.md)及[源码登记](../src/architecture.rs)。历史规划或示例存在不代表本次变更已经通过验收。

## 报告问题与讨论方案

在 [GitHub Issues](https://github.com/yszhao91/rcmg/issues) 提供：

- 使用的提交或包版本、Rust 版本、操作系统、目标和 feature。
- 最小可复现输入、单位、坐标/参数范围、容差与预算。
- 预期结果及依据，例如解析结果、独立参考实现或规范；实际输出、原始错误和复现命令。
- 若为性能问题，提供真实负载、构建配置、重复测量和波动，不只提供单次耗时。

新能力先确认数据结构和算法的原 Owner。领域和绑定只提供必要的数据投影与专有规则，不因换一种宿主语言再实现公共算法。讨论关注问题和证据，尊重不同经验；没有承诺固定审查时限或尚未建立的邮件联系渠道。

## 开发环境

从公开独立仓库开始：

```sh
git clone https://github.com/yszhao91/rcmg.git
cd rcmg
rustup toolchain install 1.94.0 --component rustfmt --component clippy
```

最低 Rust 版本由 [workspace.package.rust-version](../Cargo.toml) 声明为 **1.94**，edition 为 **2024**。以下命令从这个独立仓库根执行，不需要再次 `cd rcmg`。

先检查受影响的包和 feature，例如基础类型：

```sh
cargo +1.94.0 check -p rcmg-core
cargo +1.94.0 test -p rcmg-core
cargo +1.94.0 clippy -p rcmg-core --all-targets -- -D warnings
cargo +1.94.0 fmt --all -- --check
```

这是一组可执行的检查命令，不是对当前任意工作树全部通过的保证。根包默认 `full`；仅需要通用算法时可检查 `cargo check --no-default-features --features algorithm --lib`。不要将 `--all-features` 当作每个平台通用的入门命令：GPU、语言扩展和不同宿主需要额外条件及独立验证。

在 Xor 开发树工作时，库位于 `rcmg/`。从 Xor 根运行 RCMG Cargo 命令须指定 `--manifest-path rcmg/Cargo.toml`，并使用主线安排的 target、profile 和 feature。遵守原构建空间准入；保持 `CARGO_INCREMENTAL=0`，不要为小任务建立新 target 或并行争用构建目录。独立库的贡献者同样应复用构建产物，避免无必要的全量重复构建。

### 可选语言和平台

- JavaScript：在 `rcmg-ffi` 启用 `javascript`，目标为 `wasm32-unknown-unknown`；`wasm-bindgen` CLI 须匹配锁定版本。构建与实际 Node/浏览器验收是不同步骤。
- Python：`rcmg-ffi` 的 `python` feature 启用 PyO3 和张量适配，`numpy` 再增加 NumPy 接入。需要与清单中 PyO3 版本兼容的 CPython 开发环境；不承诺任意 Python 版本或所有 Rust API 已有 Python 绑定。
- GPU：未实现的 CUDA/CANN 设备操作明确返回不可用错误，旧无设备/队列的重复 WgpuBackend 已退役；真实可选 WGPU 入口仍须单独验证设备和平台。编译和类型接口存在不能替代实际设备计算验收。
- `no_std`/WASM：逐包和 feature 核对传递依赖，主机 `no_std` 检查不代表全部嵌入式目标通过；Rust → WASM 不等于全部能力已经导出给 JS。

详细边界见 [Rust/Web 接入](WEB_AND_RUST_USAGE.md)和[原 FFI manifest](../crates/rcmg-ffi/Cargo.toml)。

## 实现和文档要求

1. 明确唯一 Owner、真实消费者、输入域、单位、容差、所有权及预算。已有公共数据结构直接复用。
2. 复用原数值、几何、查询或存储内核；修复应保留必要的来源身份和错误语义。
3. 使用 UTF-8；公共接口和复杂逻辑写清中文合同，面向外部的示例可补英文。不要只写“计算某值”而遗漏退化、非有限输入、终止和返回单位。
4. 普通源码控制在 300 行以内，复杂核心超过 500 行应拆分；`lib.rs`/`mod.rs` 以声明、导出和轻量装配为主，超过 150 行检查结构职责。
5. 不引入无依据的泛型包装或第二套算法。架构调整同时核对 [crate 边界](../src/architecture/boundary.rs)、能力 Owner 和实际依赖，不靠文档改名或删测试放行。

命名遵守 Rust 的 snake_case 与所属模块惯例；`norm` 与 `normalize` 可能表达不同数学语义，不能仅因名称短就判错误。文档示例使用实际公开 API，例如以下可放在 `rcmg-core` 的集成测试或 API 示例中：

```rust
use rcmg_core::XYZ;

let v = XYZ::new(3.0_f64, 4.0, 0.0);
assert_eq!(v.length(), 5.0);
assert_eq!(v.dot(v), 25.0);
let unit = v.normalize();
assert!((unit.length() - 1.0).abs() < 1e-12);
```

这只说明非零有限向量的调用，不扩展为所有输入的归一化合同。方法名、参数所有权和返回类型以当前 Rustdoc/源码为准；不要复制带省略正文、未声明 trait 或不存在方法的“完整代码”。

### 错误语义

- `Option` 用于接口明确约定的可选结果；输入非法、数值范围、预算耗尽、取消和不支持等原因需要区分时使用原 typed `Result`。
- 未收敛、未知或数值失败不得伪装为“无交”、空网格或成功；部分结果必须保留其终止状态。
- 不用无单位的固定 epsilon 代替原容差合同，不把不可表示结果截断成合法零。
- 避免在正常可恢复输入上使用 `unwrap`/`expect`；若安全不变量确实需要，说明证明及失败边界。

## 验证范围

测试按变更的真实影响面组织，不通过复制实现公式来证明实现正确：

| 变更 | 必须核对的内容 |
| --- | --- |
| 数值/几何算法 | 解析或独立 oracle、退化/非有限/极端尺度、容差边界、错误和预算；适用时核对旋转/平移/尺度关系 |
| 网格/拓扑 | 材料域、绕向、边界和来源身份、原子失败及调用方使用的稳定 ID |
| 优化 | 同一输入与合同的结果不变、完整阶段成本、工作量/分配和重复实测；不能降低精度或跳过原检查 |
| 公共接口 | 原消费者编译和真实调用、公开文档示例、受影响 feature/target |
| FFI/Web | 实际 Rust 内核返回、数组布局、异常与重试、Node/浏览器宿主；编译不替代运行 |
| 文档 | 本地和独立仓库链接、真实 API、双语含义一致、安装与发布状态准确 |

只在相关修改、失败或疑点需要时扩大测试。保留失败原件、修复结果和未验范围；不要隐藏忽略测试、把不同快照结果相加或写未经测量的加速百分比。

从独立根可使用以下定向入口：

```sh
cargo test --no-default-features --test architecture_boundaries
cargo run --manifest-path scripts/check_deps/Cargo.toml --target-dir target
cargo test --manifest-path examples/oss-rcmg-rust/Cargo.toml
cargo test -p rcmg-ffi --features javascript --lib
cargo doc --no-deps -p rcmg
```

**FFI 依赖边界：** `rcmg-ffi` 可消费 Geometry 公共核、点名的 Algo 点集和 CAD 约束，GPU 不享有这个例外，所有登记层不得反向依赖 FFI；详见 [ARCHITECTURE.md](../ARCHITECTURE.md)。新增正负控已纳入发布前工作流，结果以实际日志为准。这些检查命令不是“当前门禁已通过”的声明，不得通过关闭真实绑定或复制算法使检查变绿。

基准从所属包已有 bench/example 入口选择；不要假定存在 `mat4_bench` 之类未核实目标。操作系统性能工具和额外覆盖率工具按实际平台配置，不作为所有贡献者必装项。

## 示例和文档归属

- 精确 API 合同写在原源码 rustdoc；常用调用查 [API 速查](RCMG-API-REFERENCE.md)。
- 模块范围、源码和设计入口查 [模块目录](modules/README.md)。不要另建同类总表。
- 真实示例只登记到 [catalog.json](examples/catalog.json)，编译、执行、交互和线上分别填写。
- 当前中文/英文 README 保持能力与发布边界一致；历史规划中的日期、数字和当时失败保留，不改写成当前通过。
- 网站复用原 Markdown 与目录；不要再手工维护另一份完成率或同算法的 JavaScript 实现。

## 提交与 Pull Request

外部贡献通过自己的 fork 和目标明确的 PR 提交。一个 PR 围绕一个问题，避免把其他工作树或无关变更一起提交。标题可用 `fix(geometry): …`、`perf(mesh): …`、`docs: …` 等结构，正文说明：

- 原问题、触发输入和修改后的行为。
- 唯一实现 Owner、主要合同及必要取舍。
- 实际执行的命令、结果、构建身份与仍未验证的范围。
- 若改变 API、格式、数值或性能合同，说明消费者影响和迁移方式。

只暂存本次审查的文件或改动块。不要以虚构性能、默认勾选“全部通过”或承诺审查时限充实说明。源码、测试、示例与必要许可一起核对；第三方来源及原授权声明必须保留。
