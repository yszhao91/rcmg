# rcmg-autonomous

提供栅格/车道数据、A*/Hybrid A* 路径搜索、PID/几何跟踪、点云聚类等有限实现，同时保留若干尚未完成的定位与控制入口。文档将两者明确区分。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L6-extensions/rcmg-autonomous.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_autonomous::PidController;
let mut pid = PidController::new(1.0, 0.0, 0.0);
assert_eq!(pid.compute(10.0, 5.0, 0.1), 5.0);
```

这里 `dt` 为正的时间步；输入/输出单位由控制对象定义。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 地图数据 | `GridMap`、`OccupancyGrid`、`Lane`、`HdMap` | 栅格占据、坐标换算和车道组织/查找 | [源码](src/mapping.rs) |
| 路径搜索 | `AStarPlanner`、`HybridAStarPlanner` | 栅格 A* 与含航向/转向离散状态的车辆路径扩展 | [源码](src/planning.rs) |
| 控制 | `PidController`、`PurePursuitController`、`StanleyController` | PID 与几何路径跟踪计算 | [源码](src/control.rs) |
| 点云感知 | `Point3D`、`EuclideanClustering`、`ObjectDetector` | 距离聚类和包围盒等有限处理 | [源码](src/perception.rs) |
| 有限/待补入口 | `Pose`、`NdtMatcher`、`IcpMatcher`、`Odometry`、`LqrController`、`TrajectoryPlanner` | 存在公共类型，但若干主要步骤仍为简化或占位；见下表述 | [源码](src/lib.rs) |

## 输入、结果与能力边界

- `NdtMatcher::align` 直接返回初始位姿；`IcpMatcher::align` 查找对应后也未更新位姿。它们不是已完成的配准算法；真正的 checked 点到点 ICP 在 `rcmg-ai::pointcloud::icp::try_icp`，数值类型和合同不同。
- 本库 `Pose::transform_point` 当前只平移，`Odometry::update` 只累加平移；不能用于要求旋转复合的定位链。
- `GroundSegmentation::segment` 仅按 z 高度阈值分类，虽有迭代字段仍未执行 RANSAC；`BoundingBox3D::contains` 忽略 rotation。
- `LqrController::compute` 目前是由 q/r 比值构成的比例反馈，没有 Riccati 方程求解；`TrajectoryPlanner` 赋统一最大速度与零加速度，不施加所存最大加速度约束。
- A*/Hybrid A* 已有搜索正文，不能统称未实现。但地图尺寸、分辨率、起终点/航向域、步长和车辆尺度由调用者保持合法；有限离散状态搜索不等于完整车辆动力学、连续碰撞认证或安全驾驶系统。
- 传感器接入、硬件实时调度和完整 SLAM 不在当前公共实现中。上述具体缺口应先于将这些占位入口投入真实导航闭环。

## 示例与平台

当前统一目录没有 Autonomous 独立 Rust example 或 Web 演示。库内简单测试不能替代真实车辆、机器人或传感器链路验收；同时不能因缺少示例否认已有 A*、PID、聚类等实现。

默认 `std`；没有面向硬件安全等级或实时截止期的认证承诺。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
