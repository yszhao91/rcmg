# rcmg-constraints

约束系统库，提供几何约束、运动学约束、接触约束及 PGS 求解器。

## 功能特性

- **几何约束**: 点在平面/线上、距离约束、角度约束、平行/垂直约束（用于 CAD 装配）
- **运动学约束**: 铰链关节、滑动关节、球窝关节、固定关节（用于机器人和多体动力学）
- **接触约束**: 接触点、摩擦、恢复系数（用于碰撞响应）
- **PGS 求解器**: Projected Gauss-Seidel 迭代求解器（工业标准，用于 Bullet Physics 和 PhysX）
- **统一约束表示**: 支持多体、优先级、软约束、力限制
- **no_std 支持**: 可在嵌入式环境使用

## 快速开始

```rust
use rcmg_constraints::{Constraint, ConstraintType, JointType};
use rcmg_core::{XYZ, Quat};

// 创建铰链关节约束
let hinge = Constraint::new(
    1,
    ConstraintType::Joint {
        joint_type: JointType::Hinge {
            axis: XYZ::new(0.0, 1.0, 0.0), // Y 轴旋转
            angle_limits: Some((-1.57, 1.57)), // ±90°
        },
        anchor_a: XYZ::new(0.0, 0.0, 0.0),
        anchor_b: XYZ::new(0.0, 0.0, 0.0),
        ref_orientation_a: Quat::IDENTITY,
        ref_orientation_b: Quat::IDENTITY,
    },
    vec![0, 1], // 连接刚体 0 和 1
);
```

## 核心 API

### 运动学约束

运动学约束用于连接刚体，限制其相对运动。

#### 铰链关节（Hinge Joint）

1 自由度旋转关节，绕单一轴旋转。

```rust
use rcmg_constraints::{JointType, JointConstraint};
use rcmg_core::{XYZ, Quat};

let hinge = JointConstraint {
    joint_type: JointType::Hinge {
        axis: XYZ::new(0.0, 1.0, 0.0), // Y 轴
        angle_limits: Some((-1.57, 1.57)), // ±90°
    },
    anchor_a: XYZ::new(0.0, 0.0, 0.0),
    anchor_b: XYZ::new(0.0, 0.0, 0.0),
    ref_orientation_a: Quat::IDENTITY,
    ref_orientation_b: Quat::IDENTITY,
};
```

#### 滑动关节（Prismatic Joint）

1 自由度平移关节，沿单一轴滑动。

```rust
let prismatic = JointConstraint {
    joint_type: JointType::Prismatic {
        axis: XYZ::new(1.0, 0.0, 0.0), // X 轴
        distance_limits: Some((0.0, 2.0)), // 0-2 米
    },
    anchor_a: XYZ::new(0.0, 0.0, 0.0),
    anchor_b: XYZ::new(0.0, 0.0, 0.0),
    ref_orientation_a: Quat::IDENTITY,
    ref_orientation_b: Quat::IDENTITY,
};
```

#### 球窝关节（Ball-Socket Joint）

3 自由度旋转关节，允许任意方向旋转。

```rust
let ball_socket = JointConstraint {
    joint_type: JointType::BallSocket {
        cone_limit: Some(1.0), // 圆锥角限制（弧度）
    },
    anchor_a: XYZ::new(0.0, 0.0, 0.0),
    anchor_b: XYZ::new(0.0, 0.0, 0.0),
    ref_orientation_a: Quat::IDENTITY,
    ref_orientation_b: Quat::IDENTITY,
};
```

#### 固定关节（Fixed Joint）

0 自由度，刚性连接两个刚体。

```rust
let fixed = JointConstraint {
    joint_type: JointType::Fixed,
    anchor_a: XYZ::new(0.0, 0.0, 0.0),
    anchor_b: XYZ::new(0.0, 0.0, 0.0),
    ref_orientation_a: Quat::IDENTITY,
    ref_orientation_b: Quat::IDENTITY,
};
```

### 接触约束

接触约束用于处理碰撞响应，包括法向力和摩擦力。

```rust
use rcmg_constraints::{ContactPoint, ContactConstraint};
use rcmg_core::XYZ;

let contact = ContactPoint {
    point: XYZ::new(0.0, 0.0, 0.0),
    normal: XYZ::new(0.0, 1.0, 0.0),
    penetration: 0.1,
};

let contact_constraint = ContactConstraint {
    contact,
    restitution: 0.5, // 恢复系数（0=完全非弹性，1=完全弹性）
    friction: 0.3,    // 摩擦系数
};
```

### 几何约束

几何约束用于 CAD 装配，定义零件之间的几何关系。

```rust
use rcmg_constraints::GeometricConstraint;
use rcmg_core::XYZ;

// 点在平面上约束
let point_on_plane = GeometricConstraint::PointOnPlane {
    point: XYZ::new(1.0, 2.0, 3.0),
    plane_origin: XYZ::new(0.0, 0.0, 0.0),
    plane_normal: XYZ::new(0.0, 1.0, 0.0),
};

// 距离约束
let distance = GeometricConstraint::Distance {
    point_a: XYZ::new(0.0, 0.0, 0.0),
    point_b: XYZ::new(1.0, 0.0, 0.0),
    distance: 1.0,
};

// 角度约束
let angle = GeometricConstraint::Angle {
    axis_a: XYZ::new(1.0, 0.0, 0.0),
    axis_b: XYZ::new(0.0, 1.0, 0.0),
    angle: 1.57, // 90°
};
```

### PGS 求解器

PGS（Projected Gauss-Seidel）是工业标准的迭代约束求解器。

```rust
use rcmg_constraints::solver::pgs::{BodyState, solve_constraints};
use rcmg_core::XYZ;

// 创建刚体状态
let mut body_a = BodyState::new(
    XYZ::new(1.0, 0.0, 0.0), // 线速度
    XYZ::new(0.0, 0.0, 0.0), // 角速度
    1.0,                      // 逆质量
    XYZ::new(1.0, 1.0, 1.0), // 逆惯性张量
);

let mut body_b = BodyState::static_body(); // 静态刚体

// 求解约束（迭代 10 次）
let mut bodies = vec![body_a, body_b];
solve_constraints(&mut bodies, &constraints, 10);
```

### 统一约束表示

统一约束结构支持多体、优先级、软约束。

```rust
use rcmg_constraints::{Constraint, ConstraintType};

let constraint = Constraint {
    id: 1,
    constraint_type: ConstraintType::Joint { /* ... */ },
    body_indices: vec![0, 1, 2], // 支持多体约束
    priority: 100,                // 优先级（0-255）
    is_soft: true,                // 软约束
    stiffness: 1000.0,            // 刚度
    damping: 10.0,                // 阻尼
    enabled: true,
    max_force: 1000.0,            // 力限制
};
```

## 约束求解算法

### PGS 算法原理

PGS（Projected Gauss-Seidel）是一种迭代求解器，逐个处理约束：

1. **初始化**: 设置初始冲量为 0
2. **迭代求解**:
   - 对每个约束计算违反量（constraint violation）
   - 计算修正冲量（corrective impulse）
   - 投影到约束空间（projection）
   - 应用冲量到刚体
3. **收敛检查**: 重复直到收敛或达到最大迭代次数

时间复杂度：O(n × k)，n 为约束数量，k 为迭代次数（通常 10-20）

### 约束违反量计算

约束违反量（constraint violation）衡量约束被破坏的程度：

```rust
// 距离约束违反量
let violation = (point_a - point_b).length() - target_distance;

// 角度约束违反量
let violation = axis_a.dot(axis_b).acos() - target_angle;

// 接触约束违反量（穿透深度）
let violation = -penetration_depth;
```

### Jacobian 矩阵

Jacobian 矩阵描述约束对刚体速度的影响：

```
C = J × v
```

- C: 约束违反量
- J: Jacobian 矩阵（6×n，n 为刚体数量）
- v: 刚体速度向量（线速度 + 角速度）

### 冲量计算

修正冲量通过 Jacobian 转置计算：

```
λ = -(C + bias) / (J × M^-1 × J^T)
impulse = J^T × λ
```

- λ: 拉格朗日乘子
- M: 质量矩阵
- bias: Baumgarte 稳定项

## 性能特性

### 时间复杂度

- PGS 求解器: O(n × k)，n 为约束数量，k 为迭代次数
- 单个约束求解: O(1)
- Jacobian 计算: O(1) 每个约束
- 优先级排序: O(n log n)

### 空间复杂度

- 约束存储: O(n)
- 刚体状态: O(m)，m 为刚体数量
- Jacobian 矩阵: O(n × m)
- 冲量缓存: O(n)

### 收敛性

- 典型迭代次数: 10-20 次
- 收敛速度: 线性（Gauss-Seidel）
- 稳定性: 高（投影保证约束满足）

## 使用示例

### 示例 1: 机器人手臂

```rust
use rcmg_constraints::{Constraint, ConstraintType, JointType};
use rcmg_core::{XYZ, Quat};

// 创建 3 自由度机器人手臂
let shoulder = Constraint::new(
    1,
    ConstraintType::Joint {
        joint_type: JointType::Hinge {
            axis: XYZ::new(0.0, 1.0, 0.0),
            angle_limits: Some((-3.14, 3.14)),
        },
        anchor_a: XYZ::new(0.0, 0.0, 0.0),
        anchor_b: XYZ::new(0.0, 0.0, 0.0),
        ref_orientation_a: Quat::IDENTITY,
        ref_orientation_b: Quat::IDENTITY,
    },
    vec![0, 1], // 基座 -> 上臂
);

let elbow = Constraint::new(
    2,
    ConstraintType::Joint {
        joint_type: JointType::Hinge {
            axis: XYZ::new(0.0, 0.0, 1.0),
            angle_limits: Some((0.0, 2.35)),
        },
        anchor_a: XYZ::new(0.0, 1.0, 0.0),
        anchor_b: XYZ::new(0.0, 0.0, 0.0),
        ref_orientation_a: Quat::IDENTITY,
        ref_orientation_b: Quat::IDENTITY,
    },
    vec![1, 2], // 上臂 -> 前臂
);

let wrist = Constraint::new(
    3,
    ConstraintType::Joint {
        joint_type: JointType::BallSocket {
            cone_limit: Some(1.57),
        },
        anchor_a: XYZ::new(0.0, 1.0, 0.0),
        anchor_b: XYZ::new(0.0, 0.0, 0.0),
        ref_orientation_a: Quat::IDENTITY,
        ref_orientation_b: Quat::IDENTITY,
    },
    vec![2, 3], // 前臂 -> 手
);
```

### 示例 2: 物理仿真

```rust
use rcmg_constraints::solver::pgs::{BodyState, solve_constraints};
use rcmg_core::XYZ;

// 创建刚体
let mut bodies = vec![
    BodyState::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        XYZ::new(1.0, 1.0, 1.0),
    ),
    BodyState::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 0.0),
        1.0,
        XYZ::new(1.0, 1.0, 1.0),
    ),
];

// 创建约束
let constraints = vec![
    // 铰链关节
    hinge_constraint,
    // 接触约束
    contact_constraint,
];

// 物理仿真循环
let dt = 1.0 / 60.0; // 60 FPS
for _ in 0..1000 {
    // 应用外力（重力）
    for body in &mut bodies {
        body.apply_linear_impulse(XYZ::new(0.0, -9.8, 0.0) * dt);
    }
    
    // 求解约束
    solve_constraints(&mut bodies, &constraints, 10);
    
    // 更新位置
    // ...
}
```

### 示例 3: CAD 装配

```rust
use rcmg_constraints::{Constraint, ConstraintType, GeometricConstraint};
use rcmg_core::XYZ;

// 创建装配约束
let constraints = vec![
    // 零件 A 的孔中心在零件 B 的平面上
    Constraint::new(
        1,
        ConstraintType::Geometric {
            constraint: GeometricConstraint::PointOnPlane {
                point: XYZ::new(0.0, 0.0, 0.0),
                plane_origin: XYZ::new(0.0, 0.0, 0.0),
                plane_normal: XYZ::new(0.0, 1.0, 0.0),
            },
        },
        vec![0, 1],
    ),
    
    // 零件 A 和零件 B 的轴平行
    Constraint::new(
        2,
        ConstraintType::Geometric {
            constraint: GeometricConstraint::Parallel {
                axis_a: XYZ::new(1.0, 0.0, 0.0),
                axis_b: XYZ::new(1.0, 0.0, 0.0),
            },
        },
        vec![0, 1],
    ),
    
    // 零件 A 和零件 B 的距离为 10mm
    Constraint::new(
        3,
        ConstraintType::Geometric {
            constraint: GeometricConstraint::Distance {
                point_a: XYZ::new(0.0, 0.0, 0.0),
                point_b: XYZ::new(0.0, 0.0, 0.0),
                distance: 10.0,
            },
        },
        vec![0, 1],
    ),
];
```

### 示例 4: 软约束

```rust
use rcmg_constraints::Constraint;

// 创建软约束（弹簧-阻尼系统）
let mut spring = Constraint::new(
    1,
    ConstraintType::Joint { /* ... */ },
    vec![0, 1],
);

spring.is_soft = true;
spring.stiffness = 1000.0; // 刚度（N/m）
spring.damping = 10.0;     // 阻尼（N·s/m）

// 软约束会产生弹性力：
// F = -k × x - c × v
// k: 刚度，x: 位移，c: 阻尼，v: 速度
```

## 依赖关系

### 必需依赖

- `rcmg-core`: 核心数学类型（XYZ、Quat）
- `rcmg-linalg`: 线性代数（矩阵运算、求解器）
- `rcmg-collision`: 碰撞检测（接触点生成）

### 可选依赖

- `rcmg-geometry`: 几何图元（用于几何约束）

### 被依赖模块

- `rcmg-physics`: 物理仿真（刚体动力学）
- `rcmg-robot`: 机器人学（运动学、动力学）
- `rcmg-cad`: CAD 系统（装配约束）

## 参考资料

### 算法论文

- [Iterative Dynamics with Temporal Coherence](https://box2d.org/files/ErinCatto_IterativeDynamics_GDC2005.pdf) - Erin Catto, GDC 2005
- [Fast and Simple Physics using Sequential Impulses](https://www.gdcvault.com/play/1020603/Physics-for-Game-Programmers-Understanding) - Erin Catto, GDC 2006
- [Projected Gauss-Seidel Method](https://www.cs.ubc.ca/~rbridson/docs/rigid_body_contact.pdf) - Bridson et al., 2002

### 实现参考

- [Bullet Physics](https://github.com/bulletphysics/bullet3) - PGS 求解器实现
- [Box2D](https://box2d.org/) - 2D 约束求解器
- [PhysX](https://github.com/NVIDIAGameWorks/PhysX) - NVIDIA 物理引擎

## 许可证

MIT OR Apache-2.0

## 贡献

欢迎提交 Issue 和 Pull Request！详见 [CONTRIBUTING.md](../../docs/CONTRIBUTING.md)
