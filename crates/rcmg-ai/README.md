# rcmg-ai

提供点云采样、基于共同 SVD 的法线估计与局部 ICP，以及 SDF、网格算子和简单隐式网络前向计算。已实现的 checked 数值入口与尚未实现的训练/框架集成需要区分。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L5-domains/rcmg-ai.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_ai::pointcloud::normal::try_estimate_normal_pca;
use rcmg_core::XYZ;
let points = [
    XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0),
    XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0),
];
let normal = try_estimate_normal_pca(points[0], &points).expect("平面邻域");
assert!(normal.z.abs() > 0.999);
```

PCA 法线的正负未定；朝向选择是另一个明确步骤。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 点云采样 | `uniform_sample`、`random_sample`、`poisson_disk_sample`、`voxel_grid_sample` | 点集下采样与给定种子的选择 | [源码](src/pointcloud/sampling.rs) |
| 法线 | `try_estimate_normal_pca`、KNN/半径邻域、朝向调整 | 复用 DenseSvd，检查退化/非有限/非收敛 | [源码](src/pointcloud/normal.rs) |
| 配准 | `try_icp`、`ICPReport`、`ICPTermination` | 局部点到点 ICP；对公开 f32 变换重新测量残差 | [源码](src/pointcloud/icp.rs) |
| SDF/网格运算 | 解析 SDF、布尔组合、差分梯度、网格变换/法线/平滑 | 普通数值函数；自动微分能力不能仅凭模块名推定 | [源码](src/differentiable/mod.rs) |
| 隐式网络 | `MLPLayer`、`ImplicitSDFNetwork`、`OccupancyNetwork` | 可设置权重的 CPU 前向查询和位置编码 | [源码](src/neural/mod.rs) |

## 输入、结果与能力边界

- PCA checked 入口对邻域中心化/缩放并调用共同 DenseSvd；重复/共线、最小方向不唯一、非有限或分解失败均不发布默认成功法线。旧 Option 入口保留，可恢复诊断应选 `try_*`。
- `try_icp` 是局部点到点配准，先对齐质心再迭代最近对应；不保证大旋转、非重叠或任意初值的全局收敛。容差以输入空间单位衡量 RMS/相邻变化。
- `ICPReport` 区分收敛和迭代耗尽；返回误差对应公开 f32 矩阵。旧 `icp` 入口对非法/欠约束输入可能 panic，接外部数据优先 checked 入口。
- `differentiable` 当前含普通 f32 网格/SDF 运算和有限差分梯度；它本身不是自动求导图、可微渲染器或完整训练框架。
- MLP 默认权重/偏置为零，仅有前向计算与位置编码；没有由此自动获得训练好的 NeRF、PointNet 或 PyTorch 桥。`pytorch` feature 当前为空，不能当作已接入 PyTorch。

## 示例与平台

当前目录没有 AI 独立 example 或 JS 实验室。PCA/ICP 已有公开 checked 实现及对应测试；缺少可视化样例不表示仍是空壳。

默认 `std`，依赖 Core/Traits/Linalg/Tensor/Mesh；`pytorch = []` 只是一项空 feature，不会安装或导出框架。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
