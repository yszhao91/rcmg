# rcmg-autonomous

自主系统库 - 提供自主导航、定位、感知等功能。

## 功能特性

- **定位** - 卡尔曼滤波、粒子滤波、SLAM
- **路径规划** - RRT、RRT*、PRM
- **轨迹跟踪** - Pure Pursuit、Stanley、MPC
- **传感器融合** - IMU、GPS、激光雷达
- **地图构建** - 栅格地图、拓扑地图
- **避障** - 动态窗口法、人工势场

## 快速开始

```rust
use rcmg_autonomous::{KalmanFilter, RRT};

// 卡尔曼滤波定位
let mut kf = KalmanFilter::new(state_dim, measurement_dim);
kf.predict(dt);
kf.update(&measurement);

// RRT 路径规划
let planner = RRT::new(start, goal, obstacles);
let path = planner.plan();
```

## 依赖关系

- `rcmg-core` - 核心数学类型
- `rcmg-linalg` - 线性代数
- `rcmg-spatial` - 空间数据结构

## 参考资料

- [Probabilistic Robotics](http://www.probabilistic-robotics.org/)
- [Planning Algorithms](http://lavalle.pl/planning/)
