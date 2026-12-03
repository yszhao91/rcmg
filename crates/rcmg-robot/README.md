# rcmg-robot

机器人学库 - 提供机器人运动学、动力学、轨迹规划等功能。

## 功能特性

- **正向运动学** - DH 参数、变换矩阵
- **逆向运动学** - 雅可比矩阵、数值求解
- **动力学** - 拉格朗日方程、牛顿-欧拉法
- **轨迹规划** - 关节空间、笛卡尔空间
- **碰撞检测** - 自碰撞、环境碰撞
- **控制器** - PID、力矩控制

## 快速开始

```rust
use rcmg_robot::{Robot, DHParameter};

// 定义 DH 参数
let dh_params = vec![
    DHParameter::new(0.0, 0.0, 0.5, 0.0),
    DHParameter::new(0.0, std::f64::consts::FRAC_PI_2, 0.0, 0.0),
];

// 创建机器人
let robot = Robot::from_dh_parameters(dh_params);

// 正向运动学
let joint_angles = vec![0.0, std::f64::consts::FRAC_PI_4];
let end_effector_pose = robot.forward_kinematics(&joint_angles);
```

## 依赖关系

- `rcmg-core` - 核心数学类型
- `rcmg-linalg` - 线性代数
- `rcmg-optim` - 优化算法

## 参考资料

- [Modern Robotics](http://hades.mech.northwestern.edu/index.php/Modern_Robotics)
- [Robotics: Modelling, Planning and Control](https://www.springer.com/gp/book/9781846286414)
