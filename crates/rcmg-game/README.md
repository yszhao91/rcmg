# rcmg-game

面向游戏数据提供 TRS、相机/视锥、几何查询、插值、弹道、动画数学、噪声、散布与程序生成。复用 Core/Geometry/Mesh，不是独立渲染器或完整游戏引擎。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L5-domains/rcmg-game.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_game::{Transform, Vec3};
let transform = Transform::from_translation(Vec3::new(1.0, 2.0, 3.0));
let matrix = transform.to_matrix();
let _ = matrix;
```

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 变换/相机 | `Transform`、`PerspectiveCamera`、`OrthographicCamera`、`Frustum` | TRS、矩阵与视锥构造；区分 clip depth 约定 | [源码](src/lib.rs) |
| 几何查询 | 射线-三角形/胶囊/圆锥/圆柱/椭球/环面；线段最近点 | 游戏友好的入口；环面等复用公共几何求根核 | [源码](src/intersection.rs) |
| 动画与运动 | 插值、Dual Quaternion、spring-damper、ballistics、steering | 姿态、平滑与运动计算 | [源码](src/lib.rs) |
| PCG 与噪声 | `Maze`、`HeightMap`、洞穴/房间生成、noise/sampling | 确定种子的有限程序化数据生成与采样 | [源码](src/pcg.rs) |
| 噪声纹理 | `noise_texture::generate_perlin_noise_texture`、`PerlinNoiseTextureOptions`、`NoiseTexture` | 有界二维 Perlin fBm 样本生成，按行优先量化为 R8；不承诺周期性或 GPU 上传 | [源码](src/noise_texture/) |
| 散布 | `DensityField`、`Scatterer`、`InstanceDataGenerator` | 密度/坡度/高度/避让过滤及实例数据生成 | [源码](src/scatter.rs) |
| 体数据与基础图 | volume、graph、triangle、coordinate、color | 领域数据与计算；公共实现迁移按各 Owner 记录继续核对 | [源码](src/lib.rs) |

## 输入、结果与能力边界

- `Transform` 存 TRS；空间位置、尺度、方向与相机坐标约定由同一消费者链保持一致。视锥构造必须选择正确的深度范围，不能把所有 API 的裁剪约定混用。
- 射线环面入口是返回 `Result` 的六参数合同；调用者要传播无解与数值失败的区别，不能把所有错误转换成未命中。
- `Scatterer` 与 `InstanceDataGenerator` 产生 CPU 数据，不代表已实现 GPU 实例绘制、材质、资源流式或完整 PCG 编辑工作流。
- 高度图侵蚀、洞穴自动机和噪声是各自的有限模型，不是可直接替代所有地形系统的物理或精度保证。
- 当前显式依赖 Core、Geometry 和 Mesh，不是“零依赖”；算法名称的覆盖不代表所有调用已完成统一 Owner 迁移。
- Halton/Hammersley 与 Sobol 的唯一 Owner 是 `rcmg-stats::low_discrepancy`。Game 旧 Halton/Hammersley 路径已移除；调用方直接依赖 Stats，使用其 `XY/XYZ<f64>` 与明确错误合同。Game 剩余分层、蓝噪声及重要性采样的归集/输入域审查仍开放。

## 示例与平台

统一目录包含 Game 的噪声场、R8 噪声纹理与图路径 WASM 实验室；其它库中实现和测试仍须按原合同查阅。单个实验不代表 Game 全部能力验收。

当前没有自定义 Cargo feature。Web 使用时应区分 Rust 编译目标和额外 JS 绑定；这些游戏 API 尚未全部导出到 JS。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
