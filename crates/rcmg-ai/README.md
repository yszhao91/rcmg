# rcmg-ai

提供 SDF/网格数值适配和简单隐式网络前向计算。通用点云算法已整体归集到 `rcmg-algo::pointcloud`，本库不保留第二正文或旧路径转发；网络前向和训练/框架集成需要区分。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L5-domains/rcmg-ai.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_ai::neural::implicit::MLPLayer;
let mut layer = MLPLayer::new(3, 1);
layer.weights[0] = vec![1.0, 2.0, 3.0];
layer.bias[0] = 0.5;
assert_eq!(layer.forward(&[1.0, 0.0, 0.0]), vec![1.5]);
```

这是手动设置权重的CPU前向计算，不是训练或预训练几何。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| SDF/网格运算 | 解析 SDF、布尔组合、差分梯度、网格变换/法线/平滑 | 普通数值函数；自动微分能力不能仅凭模块名推定 | [源码](src/differentiable/mod.rs) |
| 隐式网络 | `MLPLayer`、`ImplicitSDFNetwork`、`OccupancyNetwork` | 可设置权重的 CPU 前向查询和位置编码 | [源码](src/neural/mod.rs) |

## 输入、结果与能力边界

- `differentiable` 当前含普通 f32 网格/SDF 运算和有限差分梯度；它本身不是自动求导图、可微渲染器或完整训练框架。
- MLP 默认权重/偏置为零，仅有前向计算与位置编码；没有由此自动获得训练好的 NeRF、PointNet 或 PyTorch 桥。`pytorch` feature 当前为空，不能当作已接入 PyTorch。

## 示例与平台

通用点云的源码、测试、数据与示例均由 [rcmg-algo](../rcmg-algo/README.md) 统一维护。当前神经/SDF示例范围按目录查询，不从模块名字推断已有训练能力。

默认 `std`，直接依赖 Core/Mesh；`pytorch = []` 只是一项空 feature，不会安装或导出框架。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。

Common point-cloud sampling, PCA and registration now live in `rcmg-algo::pointcloud`. This crate keeps neural/AI-specific computation; no compatibility forwarding module is retained.
