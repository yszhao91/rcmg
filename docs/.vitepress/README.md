# RCMG 文档框架

固定使用 VitePress 1.6.4，发布基路径为 `/rcmg/`。配置、Vue 组件和构建脚本属于呈现层；算法、示例预设与绘图继续消费原 Owner。正文从根 README、原接入说明、模块索引生成至忽略的 `generated/`，完成状态直接读取 `docs/examples/catalog.json`。不要手改生成正文或另建完成度表。

从独立 RCMG 根运行；需要 Node 和 Python 3.12+（仅使用标准库读取编译器文档）：

```text
npm ci --prefix docs
npm --prefix docs run docs:build -- --assets-root <资源阶段绝对目录> --ffi-root examples/oss-rcmg-web/pkg --showcase-root examples/showcase/pkg
```

Xor 源树加 `--layout xor`；`assets-root` 相对路径始终按 RCMG 库根解析。默认 `standalone` 要求正式导出 `SOURCES.json`，不能回溯 Xor 父目录。

本地修改根库公开入口后，先用同一target生成Rustdoc，再显式传 `--api-root <target/doc>`，避免借用旧API资源来检验新入口；发布CI仍使用同提交完整资源阶段。各覆盖包独立校验，旧验收资源不原地改写。

资源阶段须已包含真实 `api/rcmg/index.html`、`demos/pkg/rcmg_ffi.js`、同包 `_bg.wasm`、`licenses/` 和声明 `repository=rcmg` 的 `build.json`。`--ffi-root` 显式指定本次生成的正式 FFI 包（含 `.d.ts`），保留原 API/许可阶段不变；`--showcase-root` 指定独立示例消费者的 JS/WASM/类型包。后者还要求 `licenses/registry-licenses.json` 及实际依赖原声明，使用既有发布工具按 Cargo metadata 收集，正式 Pages 工作流给出完整命令。构建不运行 Cargo、不安装工具、不执行发布。缺资源、缺导出/声明、无效 WASM、越界链接或超 512 MiB 预算都会失败。

产物为 `docs/.vitepress/dist/`。吸收原资源阶段的 `api/`、`demos/pkg/`、`licenses/` 和显式声明的消费者包；旧首页、导航与实验 HTML 不参与文档框架。新实验使用 Vue 输入/Canvas 和原 WASM，不使用 iframe。框架依赖的原许可和安装身份另投影至 `licenses/npm/`；缺少包根声明时显式登记，不能将清单生成视为许可完整性认证。

`npm --prefix docs test` 检查参数与路径；浏览器验收脚本在 `tests/browser.mjs`，要求显式提供 `--playwright`、`--browser`、`--evidence` 路径，使用现有浏览器工具，不为文档依赖自动安装浏览器。静态构建不把目录状态改成通过，也不证明公网部署。

公网验收另传 `--url` 和对应CI制品的 `--site-directory`；逐文件核对原字节后访问实际站点。网络需要代理时可显式传 `--proxy <代理地址>`，默认不指定代理；首次网络失败的报告保留，再用同一提交复验，不把下载失败当成算法失败，也不计作通过。

配置依据 [VitePress 1.6.4 配置](https://vuejs.github.io/vitepress/v1/reference/site-config)、[Vue 文档组件](https://vuejs.github.io/vitepress/v1/guide/using-vue)与[项目子路径部署](https://vuejs.github.io/vitepress/v1/guide/deploy)。

## 具体条目与示例缺口

实验室区分三个层次：原能力所有权族、原具体结构后端，以及 Rustdoc 编译出的公开路径。结构类型绑定、登记成熟度、直接示例和验收状态分别显示。
`tools/public_api_index.py` 只读取同一 API 资源阶段的 `api/rcmg/all.html`，生成忽略的查询缓存；不按源码关键词扫描，也不维护第二份手工 API 登记。公开路径包含别名、错误和辅助类型，不能当成算法数量；类型的方法继续链接原 Rustdoc。该查询数据仅在展开时加载，分页显示，避免将所有行挂到页面。

具体用法关系仍登记在原 `catalog.json` 的 `rustdoc_paths` / `structure_ids`。关联一个用法不代表覆盖其所有操作；原结构登记本身也不是全部算法清单。新增案例要逐项记录真实调用和原核证据，不能靠创建页面或绑定类型报完成。

## 三维示例显示

线段距离、矩阵变换、Bézier、BVH 和新增消费者的结果使用固定版本 Three.js 0.187.0；多边形和多项式继续原二维显示。新消费者用真实回执的 dimension 区分二维平移与三维旋转。Three.js 仅为本文档的开发依赖，不加入 RCMG 的 Rust/WASM/npm 计算依赖。全部运算沿原 WASM，显示层只拆读回执和处理相机；GPU 显示坐标的平移/归一化不改写原始输入、f64 输出或 XYZW 的 W 分量。

每次只为当前案例创建一个 WebGL 视图。输入或视角变化时绘制，静止无动画循环；切换案例释放 controls、observer、geometry、material 和 context，保留 Vue 缓存的原输入/结果。错误显示在预览区；WebGL2 不可用不伪造成功或补一套 JS 算法。

渲染与释放依据 Three.js 官方 [WebGLRenderer](https://threejs.org/docs/pages/WebGLRenderer) 和 [OrbitControls](https://threejs.org/docs/pages/OrbitControls)。浏览器验收同时保留原数值断言、复制执行、输入失败恢复，并核对三维交互、静止帧计数及切换资源；不将显示能力计成新的算法案例。

## 阅读与示例目录

`docs/START_HERE.md` 负责阅读路线，`docs/EXAMPLE_DIRECTORY.md` 负责完整示例目录，原 `catalog.json` 仍唯一管理条目、分类和验证状态。`navigation_groups` 是每入口唯一归类；`problem_groups` 仍管理跨模块问题检索，不能把交叉索引重复加成例子数量。

模块说明由原 crate README 生成站内 `/reference/<crate>` 页面，不维护另一份正文。实验室按分类折叠导航，默认预览，原始诊断按需展开；参数控件只写原输入，步骤叠加只读原快照，残差图只消费原生历史，Three.js 不实现算法。
