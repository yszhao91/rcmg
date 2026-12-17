# RCMG 文档索引

RCMG 提供数据结构和计算算法。查找接口先看源码与 Rustdoc；判断示例可用性先看验证证据；架构规划用于约束归属与演进，不能替代实现事实。

| 需要什么 | 当前入口 | 内容边界 |
| --- | --- | --- |
| 发行范围 / Release scope | [0.2.0](releases/0.2.0.md) | 已交付的二维区域、DT/Voronoi、正式绑定、复杂示例与验收边界 |
| 阅读路线 / Documentation map | [从这里开始](START_HERE.md) | 入门、演示、模块参考和验证记录分层阅读 |
| 直观查找示例 / Example directory | [按能力分类的完整目录](EXAMPLE_DIRECTORY.md) | 每个入口唯一归类，交互与源码明确区分 |
| 快速接入 / Getting started | [中文 README](../README.md) · [English README](../README.en.md) | 定位、feature、Rust / WASM / TypeScript 调用 |
| 按问题选模块 | [27 个子库分类](modules/README.md) | 每个子库的职责、源码入口及设计说明 |
| 主流缺口与接口设计 / Capability audit | [按问题核查](architecture/mainstream-audit.md) | 实现、部分、候选、占位和未定位分开；不以示例数估计完整度 |
| 空间折线扫掠 | [双孔管廊转角对照](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep.html) · [操作步骤](START_HERE.md) | 调整壁厚、抬升和弯道半径，对照四种转角 |
| 示例及完成度 | [统一示例目录](examples/catalog.json) | 唯一当前状态：用例、调用面、覆盖、待验项及证据引用 |
| 平台与调用合同 | [Rust / Web 接入边界](WEB_AND_RUST_USAGE.md) | Rust/WASM 与显式 JS 绑定、宿主职责、复验方法 |
| 查询具体 API | [API 速查](RCMG-API-REFERENCE.md)及对应 crate 的 `src/lib.rs` / Rustdoc | 速查不是完整 API 清单；签名和前置条件以源码为准 |
| 增加或调整算法 | [专业架构规范](../RCMG_PROFESSIONAL_MATH_ARCHITECTURE.md)、[贡献指南](CONTRIBUTING.md)、[架构治理](ARCHITECTURE_GOVERNANCE.md) | 唯一归属、依赖和数值合同；其中规划项需另核实现 |

## 状态与证据的归属

README 和模块设计不再累积逐轮测试数、完成百分比或部署日志。示例状态统一维护在 `examples/catalog.json`，原始验收保留在其引用的 review / 日志中；新增例、已构建、实际执行、数值核对和线上部署分别记录，不互相代替。

GitHub Pages 应消费同一目录，展示真实 WASM 调用及结果；没有演示的模块保留源码导航与明确边界，不制造占位成功状态。修改目录时同步实际入口和证据，不另建一套进度表。

## 文档站框架

2026-12-03 选定 [VitePress 稳定分支 1.6.4](https://vuejs.github.io/vitepress/v1/) 作为文档站框架。框架负责文档导航、主题、全文搜索及移动布局；Markdown 内容仍由本目录和根 README 单源维护，Rustdoc 继续生成 Rust API，`examples/catalog.json` 继续作为示例状态的唯一来源。

选择依据是现有 Markdown 可以复用，内置[本地全文搜索](https://vuejs.github.io/vitepress/v1/reference/default-theme-search)，并可在 Markdown 中使用 [Vue 组件](https://vuejs.github.io/vitepress/v1/guide/using-vue)承载浏览器端 WASM/Canvas 演示。WASM 仍调用原 Rust 内核；部署按官方 [GitHub Pages 合同](https://vuejs.github.io/vitepress/v1/guide/deploy#github-pages)设置项目路径。

VitePress 已接入原正文、目录和真实 WASM 案例，替换自建首页与导航；数量和逐项状态只读原目录。实验室直接读取 Rust 能力登记，显示全库的示例关系与缺口。[构建说明](.vitepress/README.md)定义独立仓库布局、资源阶段与项目子路径；本地构建和交互验证不代表 Pages 已公开部署。历史材料不作为当前说明加入默认导航。

## 历史材料

Xor 研发源树中具名的旧状态表、阶段报告和旧格式草案保留原件供追溯，不随独立 RCMG 发布。筛选规则由发布工具的 `documentation.py` 明确列举，不按泛化关键词删除新文档。旧表中既有把标量、trait 写成空壳的低估，也有把 GPU 后端或少量测试概括为完整能力的高估，均不能用于判断当前实现。

Current public documentation describes source interfaces and their limits. Internal historical status snapshots are retained upstream, but are not distributed as current capability documentation. Missing examples or fresh validation do not mean a Rust implementation is absent.

旧报告引用而现已不存在的临时比较稿不再补造。当前使用入口集中在本页、根 README、模块索引与统一示例目录；历史架构论证仍留在原文档中。
