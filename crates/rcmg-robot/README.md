# rcmg-robot

提供关节与运动链、正向运动学、位置 IK、几何 Jacobian，以及 RRT/RRT* 配置空间规划和简化动力学。各部分成熟度不同，不能将类型名称等同完整工业机器人控制器。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L6-extensions/rcmg-robot.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_robot::{Joint, JointType, KinematicChain};
use rcmg_core::XYZ;
let mut chain = KinematicChain::new();
chain.add_joint(Joint::new(JointType::Revolute, XYZ::new(0.0, 0.0, 1.0), 1.0));
let position = chain.end_effector_position(&[0.0]);
let _ = position;
```

关节配置长度应与运动链自由度一致；转动关节按弧度。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 关节与链 | `JointType`、`Joint`、`KinematicChain` | 正运动学、末端位置/姿态与位置逆解 | [源码](src/kinematics.rs) |
| Jacobian | `RobotJacobian` | 6×n 存储、几何 Jacobian、奇异性/可操作度相关计算 | [源码](src/jacobian.rs) |
| 路径规划 | `PlannerConfig`、`RRTPlanner`、`RRTStarPlanner` | 给定配置域与有效性回调，采样扩展与重连 | [源码](src/planning.rs) |
| 动力学数据 | `RigidBodyParams`、`RigidBodyDynamics`、`LagrangianDynamics` | 当前简化的惯性/重力/速度项与能量模型 | [源码](src/dynamics.rs) |

## 输入、结果与能力边界

- 正运动学、独立 `RobotJacobian::compute_geometric` 与链内 IK 的数值 Jacobian 是不同入口，不能把后者的限制泛化为整个库没有几何 Jacobian。
- `KinematicChain::inverse_kinematics` 当前只拟合末端位置，使用中心差分与缩放 Jacobian 转置更新 `α Jᵀe`；角速度三行置零。它不是完整姿态 IK，也未真正求出 DLS 逆矩阵。
- 动力学当前按各连杆惯性 z 分量和简化重力项计算，速度项使用固定系数模型，质量矩阵为对角。不能称完整耦合递归 Newton–Euler 或任意机构动力学。
- RRT/RRT* 由调用方提供状态有效性；离散路径检查与真实机器人连续扫掠碰撞不等价。配置域、维数、迭代/步长/重连参数需与机器人单位及碰撞核一致。
- `Option` 未找到解不证明目标不可达或路径不存在；采样规划的有限额度结果与确定性完备证明不同。

## 示例与平台

[robot_ik.rs](https://github.com/yszhao91/rcmg/blob/HEAD/examples/robot_ik.rs) 是位置 IK 程序，目录记录该程序的编译检查。另有[正运动学独立 Web 页面](https://yszhao91.github.io/rcmg/examples/showcase-robot-forward.html)，其输入、结果和验收身份与 IK 程序分开；不能因正运动学可视化而推断全部逆解、姿态或动力学已验收，也不能再将本库概括为没有 Web 示例。

当前没有自定义 Cargo feature；复用 Core/Linalg/Optim。机器人运行硬件、驱动与控制周期属于外部宿主。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
