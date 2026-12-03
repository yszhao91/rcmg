# rcmg-physics

物理仿真适配层 - 提供刚体动力学、约束求解、碰撞响应等物理仿真功能。

## 功能特性

- **刚体动力学** - 质量属性、惯性张量、运动状态
- **物理世界管理** - 多刚体系统、碰撞检测、约束求解
- **数值积分器** - 欧拉法、RK4、Verlet、辛算法
- **约束系统** - 关节约束、接触约束、PGS/TGS 求解器
- **材质系统** - 摩擦系数、恢复系数、密度
- **休眠系统** - 自动休眠和唤醒优化性能
- **岛屿分组** - Union-Find 算法实现并行求解

## 快速开始

```rust
use rcmg_physics::{PhysicsWorld, RigidBody, Integrator, IntegratorType};

// 创建物理世界
let mut world = PhysicsWorld::new();

// 创建刚体
let mut body = RigidBody::new();
body.set_mass(1.0);
body.set_position([0.0, 10.0, 0.0]);

// 添加到世界
let body_id = world.add_body(body);

// 设置积分器
world.set_integrator(IntegratorType::RK4);

// 仿真步进
let dt = 1.0 / 60.0; // 60 FPS
world.step(dt);
```

## 核心 API

### 刚体 (RigidBody)

```rust
use rcmg_physics::RigidBody;

let mut body = RigidBody::new();
body.set_mass(10.0);
body.set_position([0.0, 5.0, 0.0]);
body.set_velocity([1.0, 0.0, 0.0]);
body.apply_force([0.0, -9.8, 0.0]); // 重力
```

### 物理世界 (PhysicsWorld)

```rust
use rcmg_physics::PhysicsWorld;

let mut world = PhysicsWorld::new();
world.set_gravity([0.0, -9.8, 0.0]);
world.add_body(body);
world.step(0.016); // 仿真一帧
```

### 材质系统

```rust
use rcmg_physics::{PhysicsMaterial, MaterialCombineMode};

let material = PhysicsMaterial {
    friction: 0.5,
    restitution: 0.3,
    density: 1000.0,
    combine_mode: MaterialCombineMode::Average,
};
```

## 依赖关系

- `rcmg-core` - 核心数学类型
- `rcmg-linalg` - 线性代数
- `rcmg-calculus` - 数值积分
- `rcmg-spatial` - 空间数据结构
- `rcmg-constraints` - 约束求解

## 参考资料

- [Game Physics Engine Development](https://www.crcpress.com/Game-Physics-Engine-Development/Millington/p/book/9780123819765)
- [Rapier Physics Engine](https://rapier.rs/)
- [Box2D Documentation](https://box2d.org/documentation/)
