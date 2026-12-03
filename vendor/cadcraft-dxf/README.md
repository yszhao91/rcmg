# CADCraft DXF 独立叶库

原项目：[storytold/cadcraft](https://github.com/storytold/cadcraft)。
固定 revision：`9b2308b138e90a01d28d46c84021a74b1ae7ef4a`。
该提交 workspace package 版本 `0.7.0`、edition 2024、最低 Rust 1.90；本地装配清单保持这些值。
只采用 `crates/dxf` 的三个源码文件，未采用原文档、engine、历史、渲染器或 GUI。
源码、原清单及两份许可证保持下载原字节，路径和 SHA-256 见 `UPSTREAM.json`。

采用 `MIT OR Apache-2.0`；原作者版权及完整许可保留在本目录。
本地 `Cargo.toml` 只把上游 workspace 继承项写为独立清单；依赖仍只有
`thiserror`、`log`、`encoding_rs`，未改上游算法。工作区排除此目录的独立 package，
产品只通过 `rcmg-cad` 的 std 交换来源适配使用它。

Xor 不使用上游会宽松修正非法数字的 ASCII 解析入口；原严格实体解析、
单位策略、稳定 ID、历史及保存协议不变。上游二进制文本处理存在 UTF-8 失败后
兼容 Windows-1252 的行为；未知声明代码页和产生 U+FFFD 的结果在 Xor 边界拒绝。
此快照不是“所有 DXF 内容无损往返”的承诺，二进制源在导入记录中保存为规范 UTF-8 组码文本。

更新时重新核对上游 revision、许可证、MSRV、三个源码的依赖和行为，并更新原件摘要；
通过 `scripts/check-workspace-layout.py`、上游自测、Xor 适配/命令/保存验收后更新。
GitHub Git 协议在当前环境连接失败，故保留可离线复验的小型快照；不依赖浮动分支或本机路径。
