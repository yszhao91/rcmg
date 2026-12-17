# rcmg-cad

组合通用曲线、曲面、拓扑、三角化和求解库，提供参数化与直接建模、精确 B-Rep 操作、装配、测量、制造数据和交换入口。公开 API 已远超二维草图，具体操作仍有明确几何族与输入域。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L5-domains/rcmg-cad.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 双孔管廊转角对照

[打开空间扫掠四视图](https://yszhao91.github.io/rcmg/examples/showcase-cad-space-sweep.html) · [单独查看平面接头](https://yszhao91.github.io/rcmg/examples/showcase-cad-sweep.html)

`api::modeling::generated::sweep_exact_polyline` 沿开放空间折线扫掠带通孔的直边等截面。长度用 m。每处折点可以单独指定接法。

- **Round Join** 以原折点为轴心，外侧形成旋转面，内侧裁交。外轨半径取决于截面相对转轴的偏距。
- **Fillet Sweep** 按给定的中心线半径裁出相切弯道，让整个截面沿圆弧转动。半径过小或直段长度不足时会拒绝输入。
- **Mixed** 让首弯使用 Round，抬升段使用 Fillet。**Miter** 延长两侧壁至交线，保留尖角。

切到俯视并打开「透视孔道」，检查两条内壁在转角处的走向。网页中的体积以 m³ 表示，由显示网格估算。

## 最小调用

```rust
use rcmg_cad::{Profile, extrude};
let profile = Profile::rectangle(2.0, 1.0);
let mesh = extrude(&profile, 3.0);
assert!(!mesh.vertices.is_empty());
```

这是轮廓拉伸的网格入口；需要精确源曲面和稳定子形引用时，请从 `api::modeling` 与 `api::kernel` 选择对应接口。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 直接/参数化作者 | `api::modeling::{direct,parametric}` | 原生直接来源、参数/表达式、特征树与重建状态 | [源码](src/api/modeling.rs) |
| 实体与生成几何 | `api::modeling::{solid,primitives,generated,edit}` | 拉伸、旋转、扫掠、放样、基本实体、阵列、镜像与编辑入口 | [源码](src/api/modeling.rs) |
| 精确内核 | `api::kernel::{topology,boolean,intersection,surface}` | B-Rep 布尔、交线图、修剪、反求、微分、缝合与诊断 | [源码](src/api/kernel.rs) |
| 稳定引用 | `api::kernel::reference` | 子形引用、命名、来源谱系与拓扑文档 | [源码](src/api/kernel.rs) |
| 装配 | `Assembly`、`ComponentInstance`、`AssemblyTree`、`MateConstraint`、`AssemblySolver` | 零件实例、配合、自由度/求解、干涉/间隙和装配分析 | [源码](src/api/assembly.rs) |
| 工程数据 | `api::analysis`、`api::documentation` | 面积/体积/质心/惯性、工程图和 PMI 语义/诊断 | [源码](src/api/analysis.rs) |
| 制造 | `api::manufacturing::{sheet_metal,frame}` | 钣金折弯/法兰/展开与框架接头、斜接和制造数据 | [源码](src/api/manufacturing.rs) |
| 交换 | `api::exchange::{step,iges,mesh,native}` | STEP、IGES、OBJ/STL 与原生文档入口；具体实体支持见各解析器 | [源码](src/api/exchange.rs) |

## 输入、结果与能力边界

- 推荐按 `api` 语义门面接入；根导出保留原公共类型。三角网格特征与精确 B-Rep 作者源不是同一个结果合同，不能拿网格预览替代源几何成功。
- 几何容差、曲线原生参数域、周期、环方向、材料孔域和来源 ID 都参与操作。缩放/重建后应按相应映射和版本重新确认缓存，不能仅按临时面编号复用。
- 精确布尔/SSI/推拉/倒角等按各接口支持的曲面族、开放/闭合壳条件和数值报告执行；未知、未支持和预算耗尽不能当作没有相交。`exact` 名称不表示任意曲面均能解析求解。
- 装配具有真实层级、实例、配合与求解 API；不能再写成“三维装配未实现”。另一方面，接口存在不代表所有机械配合、制造路线或完整 XDM 用户交互均已生产验收。
- 文件交换入口不意味着覆盖 STEP/IGES/IFC 的全部标准实体；请检查解析/导出报告和未支持内容。BIM 的简化 IFC 元数据入口不能替代这里的几何交换。
- CAD 持有领域规则；基本数值、求交、空间索引和三角化继续使用原公共 Owner，不能由客户端复制一套布尔/选中算法。
- 基础BRep健康报告、`ExactCurveKind/ExactSurfaceKind`与表示分类直接依赖`rcmg_topo::diagnostics`；旧`rcmg_cad::exact_brep_diagnostics`和两处纯转发已删除。CAD继续负责曲面/材料/质量积分的完整实体组合审计，Xor诊断与修复命令直接消费Topo原报告，并分别呈现保留元数据和真实缺陷。
- `ExactAnalyticSurface<T = f32>`直接使用Surface原有泛型曲面，支持原生f32/f64求值和投影。B-Rep、草图ParametricCurve及原生pcurve作者仍是f32；宽中间值不会找回输入已经丢失的信息，也不代表整个CAD存档已迁到f64。
- 共面聚面保留原面pcurve的端点和近似合同。同Frame保持原值，不同Frame由`PlanarBRepProjection::reframe`转换原UV，不能重新投影三维支撑代替已有曲线。`ParametricCurve2D::spatial_affine_transformed`复用Core矩阵，区别于改变一维t的重参数化。

## 示例与平台

[cad_features.rs](https://github.com/yszhao91/rcmg/blob/HEAD/examples/cad_features.rs) 是轮廓拉伸/网格输出程序，目录登记了该程序的编译检查。独立 Web 页面已包括[布尔复制阵列](https://yszhao91.github.io/rcmg/examples/showcase-boolean-copy-array.html)、[薄交体与精度](https://yszhao91.github.io/rcmg/examples/showcase-boolean-precision.html)、[约束矩形系统](https://yszhao91.github.io/rcmg/examples/showcase-constraint-system-rectangle.html)和[跨面添加几何](https://yszhao91.github.io/rcmg/examples/showcase-model-cross-faces.html)。各页展示限定输入、参数和原回执，不能据此宣称全部精确布尔、装配和编辑工作流均已生产验收；源码程序与网页的检查状态分别以目录及其证据为准。

默认 `std` 接通 serde_json、serde_yaml、bincode 和 DXF 依赖；现有 `step`、`iges`、`pgs-solver` feature 项本身为空列表，不能将开关名字当作独立后端或完整标准支持证明。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。


## 八孔性能复现 / Eight-hole workload

`cargo bench -p rcmg-cad --bench eight_hole_sequence -- --iterations 20`

输入0.130m×0.110m×0.006m，单样本包含八次连续通孔布尔及完整来源、拓扑、质量/重心断言；
编译和进程启动不计入操作时间。原130m压力回归另保留，不能混为同一尺度或单次布尔。
峰值、设备、profile及逐轮记录见[性能回执](../../docs/examples/evidence/release-performance-20261212.json)。

*Versioned fixture shared by tests and bench. This measures a complete eight-cut transaction
sequence with assertions, not a universal latency guarantee, standalone Boolean, or App frame.*
