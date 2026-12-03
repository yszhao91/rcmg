# RCMG 文档框架

固定使用 VitePress 1.6.4，发布基路径为 `/rcmg/`。配置、Vue 组件和构建脚本属于呈现层；算法、示例预设与绘图继续消费原 Owner。正文从根 README、原接入说明、模块索引生成至忽略的 `generated/`，完成状态直接读取 `docs/examples/catalog.json`。不要手改生成正文或另建完成度表。

从独立 RCMG 根运行：

```text
npm ci --prefix docs
npm --prefix docs run docs:build -- --assets-root <资源阶段绝对目录>
```

Xor 源树加 `--layout xor`；`assets-root` 相对路径始终按 RCMG 库根解析。默认 `standalone` 要求正式导出 `SOURCES.json`，不能回溯 Xor 父目录。

资源阶段须已包含真实 `api/rcmg/index.html`、`demos/pkg/rcmg_ffi.js`、同包 `_bg.wasm`、`licenses/` 和声明 `repository=rcmg` 的 `build.json`。构建不运行 Cargo，不安装 WASM 工具，不执行发布。缺资源、缺新增导出、无效 WASM、越界链接或超 512 MiB 预算都会失败。

产物为 `docs/.vitepress/dist/`。只吸收原资源阶段的 `api/`、`demos/pkg/`、`licenses/`；旧首页、导航与实验 HTML 不参与文档框架。新实验使用 Vue 输入/Canvas 和原 WASM，不使用 iframe。框架依赖的原许可和安装身份另投影至 `licenses/npm/`；缺少包根声明时显式登记，不能将清单生成视为许可完整性认证。

`npm --prefix docs test` 检查参数与路径；浏览器验收脚本在 `tests/browser.mjs`，要求显式提供 `--playwright`、`--browser`、`--evidence` 路径，使用现有浏览器工具，不为文档依赖自动安装浏览器。静态构建不把目录状态改成通过，也不证明公网部署。

配置依据 [VitePress 1.6.4 配置](https://vuejs.github.io/vitepress/v1/reference/site-config)、[Vue 文档组件](https://vuejs.github.io/vitepress/v1/guide/using-vue)与[项目子路径部署](https://vuejs.github.io/vitepress/v1/guide/deploy)。
