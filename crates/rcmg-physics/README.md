# rcmg-physics

提供 RCMG 自有碰撞形状合同、包围盒计算、刚体状态、积分、约束岛、材质混合、休眠与一个基础 PhysicsWorld；另外提供有明确 SI 单位的光伏直射功率计算。当前世界调度仍有具体形状限制。

**完整度状态：** 本 crate 的 `PhysicsWorld` 仍是按半径 1 球近似所有刚体、用索引 0 表示简化地面的基础实现，不是可覆盖生产场景的通用物理引擎。Xor 当前在 `xor-physics` 使用 Rapier 0.32；Rapier/Jolt/PhysX 用作内部实现的参考，目标是在 RCMG 内部实现完整仿真内核，不将这些引擎引入 RCMG 运行依赖。新内核完成原生/WASM、Xor 产品场景与性能验收前，现有 Xor 后端保持可用。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L5-domains/rcmg-physics.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_physics::photovoltaic::direct_panel_power_w;
use rcmg_core::XYZ;
let watts = direct_panel_power_w(
    XYZ::new(0.0, -1.0, 0.0), XYZ::new(0.0, 1.0, 0.0),
    1000.0, 2.0, 0.2, 0.25,
).expect("有效直射输入");
assert_eq!(watts, 300.0);
```

输入依次为光传播方向、外法线、W/m²、m²、效率与遮挡比例；返回 W。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 碰撞形状合同 | `PhysicsShape`、`PhysicsColliderDescriptor`、`HeightfieldResolution/Scale`、`ColliderError` | 球、盒、胶囊、`XYZ<f32>` 米制三角网格和具名 X/Z 高度场合同；局部/世界 AABB | [源码](src/collider.rs) |
| 刚体与事件合同 | `RigidBodyId/Type/Descriptor/State`、`PhysicsContactEvent/State`、`RigidBodyDataError` | 稳定身份、RCMG `XYZ` / `Quat`、m / kg / m·s⁻¹ / rad·s⁻¹、静态表面限制和输入验证 | [源码](src/contract.rs) |
| 刚体状态 | `RigidBody` | 位置、旋转、速度、力/力矩、质量和惯性 | [源码](src/rigidbody.rs) |
| 积分与世界 | `Integrator`、`IntegratorType`、`PhysicsWorld` | 积分、重力、接触约束生成、求解与休眠更新 | [源码](src/world.rs) |
| 约束组织 | `IslandBuilder`、`Island` | 按连接关系组织约束岛，调用 Constraints 顺序冲量求解 | [源码](src/island.rs) |
| 材质与休眠 | `PhysicsMaterial`、`MaterialCombineMode`、`SleepConfig/State/Tracker` | 接触参数混合与睡眠状态管理 | [源码](src/lib.rs) |
| 直射光伏 | `direct_panel_power_w`、`PanelPowerError` | 单面板直流功率、背光/掠射、输入域和范围错误 | [源码](src/photovoltaic.rs) |

## 输入、结果与能力边界

- RCMG 物理形状使用 RCMG 数学类型表达空间向量，长度字段带 `_m` 单位后缀；高度场把 X/Z 样本数与 X/Z/垂直尺度拆为具名字段。Xor 的数组、ECS 组件与欧拉角仅在宿主边界转换，不是 RCMG 的规范数据模型。
- 公开描述符保留可组合、可序列化前检查的普通数据形式；写入世界前必须调用合同验证。后端句柄、第三方向量类型和宿主容量上限不进入规范数据，标量精度在字段合同里明确。
- `RigidBodyDescriptor`是创建输入，`RigidBodyState`是指定时刻的只读查询快照；后者不保存第二份可修改世界。旧`RigidBody`仍承载基础积分器的力/惯性状态，接入完整新世界的迁移未完成，不能把它与新规范合同混称同一作者对象。
- 当前形状/刚体字段明确使用f32；现有`XYZ<T>`和`Quat<T>`仍是共同数值类型，并未引入新的专用向量。三角面退化复用Geometry原认证谓词；无法认证保留原错误，派生范围不可表示则明确失败。
- `PhysicsWorld::detect_collisions` 当前将所有刚体按半径 1 的球处理；若索引 0 为静态体，还将其作为简化地面。不能用于任意网格/胶囊/凸体的自动碰撞世界。
- 当前岛内求解仍是顺序遍历；存在岛数据结构不等于已有并行调度器。默认世界也不是连续碰撞、软体或流体求解系统。
- 世界使用 `Vec` 索引关联约束；删除刚体后的引用维护需要调用者谨慎处理，不能将索引当稳定全局 ID。
- `step(dt)` 接受时间步，调用者应使用与力、质量、长度一致的单位与有效步长；它没有自动把任意调用变成固定步长/稳定性保证。
- 光伏入口明确使用 SI：直射辐照度 W/m²、面积 m²、功率 W，方向有限非零、效率与遮挡比例在 `[0,1]`。接入其他长度单位时仅在边界换算面积。
- 光伏函数不建模散射、反照、温度或局部遮挡串联失配；这些是外部环境/电路模型的职责。

## 示例与平台

[physics_simple.rs](https://github.com/yszhao91/rcmg/blob/HEAD/examples/physics_simple.rs) 是基础刚体示例。目录登记过编译检查，尚无该例的独立运行或网页验收；不能将其当作复杂形状世界的覆盖。

默认 `std`；约束和数值能力依赖现有 Constraints、Spatial、Calculus 等库。此包不等于 Xor 产品中所有物理后端。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

### 规范数据的可运行入口

`examples/showcase` 的 `physics-body-data` 使用同一 Rust 内核提供原生/WASM 消费者；
盒体与有符号非方形高度场展示局部和世界保守范围（m），网页仅显示内核回执。
这不代表窄相接触、时间步推进或完整物理世界已验收。

Xor 宿主通过 `xor.physics.body.inspect` 将 JSON 投影到这些规范类型，提供相同的
CLI/MCP Schema，覆盖五种形状与刚体字段校验；刚体身份使用十进制字符串避免 JS
丢失完整 `u64` 精度。该适配器属于 Xor，不是 RCMG 运行时依赖。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
