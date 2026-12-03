# RCMG 独立 Rust 消费者

这个独立 workspace 通过根 `rcmg` facade 调用原算法，不依赖 Xor 应用。示例使用 `algorithm` feature：

- checked 线段最近点：两条平行线段真实平方距离为 4，返回保守区间须包含它。
- 带孔平面三角化：外方形面积 16、内孔面积 4，结果为 8 个正绕序三角形，材料面积 12。
- 所有输出使用输入顶点索引；验收面积计算是独立 oracle，不是另一套三角化实现。

[src/lib.rs](src/lib.rs)提供可复用 `run_contract() -> Result<ConsumerReport, String>`；[src/main.rs](src/main.rs)打印其结果。它们是示例 API，不属于 RCMG 库的公开根导出。

## 运行与路径

需要 Rust 1.94 或以上。在**独立 RCMG 仓库根**或 **Xor 根**运行：

```powershell
cargo run --manifest-path examples/oss-rcmg-rust/Cargo.toml
cargo test --manifest-path examples/oss-rcmg-rust/Cargo.toml
cargo check --manifest-path examples/oss-rcmg-rust/Cargo.toml --lib --target wasm32-unknown-unknown
cargo check --manifest-path examples/oss-rcmg-rust/Cargo.toml --lib --features cad --target wasm32-unknown-unknown
```

首次使用 WASM 时安装 `rustup target add wasm32-unknown-unknown`。这些编译命令不执行浏览器，也不认证所有 CAD 能力。

| manifest 中的 RCMG 路径 | 对应目录 |
| --- | --- |
| Xor 源树：`../../rcmg` | 原算法 workspace |
| 独立 RCMG 导出：`../..` | 当前仓库根 |

导出工具调整这一处路径，示例正文保持同一份。导出后可将依赖换成 [RCMG Git 仓库](https://github.com/yszhao91/rcmg)和验证过的 `rev`；本地 path 编译与 Git 消费是不同验收。

## Rust 与 Web 的区别

Rust 编译为 WASM 时继续直接调用原 Rust API。要在 JavaScript 中使用，参考相邻 [oss-rcmg-web](../oss-rcmg-web/README.md)，它使用现有 `rcmg-ffi/javascript` 的两个有限绑定，不能自动调用所有 Rust 模块。

示例坐标无量纲；真实应用须统一坐标与长度容差单位，平方距离/面积使用对应平方单位。数值或预算失败保留错误，不能当空结果。

独立消费者有自己的 `Cargo.lock`；首次解析后保留锁，后续相同快照可加 `--locked`。Xor 开发树内先通过实际 target 的原空间准入，设置 `CARGO_INCREMENTAL=0` 并复用统一 target，不为此示例新建缓存。运行结果与 commit 一起记录，README 命令本身不代表已经通过。