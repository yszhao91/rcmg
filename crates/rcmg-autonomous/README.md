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
| 定位与待补控制 | `Pose`、`NdtMatcher`、`IcpMatcher`、`Odometry`、`LqrController`、`TrajectoryPlanner` | Pose/里程计完整刚体复合；局部配准直达Algo，LQR等其余限制见下文 | [源码](src/lib.rs) |

## 输入、结果与能力边界

- `NdtMatcher::align` / `IcpMatcher::align` 直接调用Algo唯一配准Owner，使用已准备目标，返回真实矩阵、统计与停止原因。没有另一套定位配准循环；局部驻点不等于全局正确配准。
- `Pose` 检查并归一化有效四元数，完整旋转后平移；`Odometry::update` 按当前机体坐标复合平移和旋转，错误/历史容量不足时不写入。位置m，转角rad；零四元数不会被悄悄替换成单位姿态。
- `GroundSegmentation::segment` 仅按 z 高度阈值分类，虽有迭代字段仍未执行 RANSAC；`BoundingBox3D::contains` 忽略 rotation。
- `LqrController::compute` 目前是由 q/r 比值构成的比例反馈，没有 Riccati 方程求解；`TrajectoryPlanner` 赋统一最大速度与零加速度，不施加所存最大加速度约束。
- A*/Hybrid A* 已有搜索正文，不能统称未实现。但地图尺寸、分辨率、起终点/航向域、步长和车辆尺度由调用者保持合法；有限离散状态搜索不等于完整车辆动力学、连续碰撞认证或安全驾驶系统。
- 传感器接入、硬件实时调度和完整 SLAM 不在当前公共实现中。上述具体缺口应先于将这些占位入口投入真实导航闭环。

## 示例与平台

统一目录包含独立机体里程计演示；ICP/NDT页面属于Algo，定位层只适配它们。库内简单测试不能替代真实车辆、机器人或传感器链路验收；同时不能因缺少示例否认已有 A*、PID、聚类等实现。

默认 `std`；没有面向硬件安全等级或实时截止期的认证承诺。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。

Local ICP/NDT matching consumes the canonical Algo targets and reports; this crate does not duplicate
registration kernels. Pose applies rotation and translation. Odometry composes body-local increments
and refuses invalid data or exhausted history capacity atomically. This is not a complete SLAM stack.
