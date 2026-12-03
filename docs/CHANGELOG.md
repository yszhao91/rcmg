# RCMG 更新日志

本文档记录 RCMG 项目的所有重要变更。

格式基于 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.0.0/)，
版本号遵循 [语义化版本](https://semver.org/lang/zh-CN/)。

---

## [Unreleased]

### 新增
- P5 阶段文档：用户指南、API 参考、贡献指南
- 示例代码：robot_ik、physics_simple、cad_features

### 变更
- 更新 README 以反映 P3-P5 阶段进度

---

## [0.1.0-alpha] - 2026-04-24

### 新增

#### P0: 架构级缺陷修复
- 修复 Jacobian 矩阵计算错误
- 修复接触流形生成问题
- 完善约束系统基础架构

#### P1: 核心功能实现（24 个 crate）

**L0-L1 核心层**：
- `rcmg-core`: 向量（XY/XYZ/XYZW）、矩阵（Mat2/Mat3/Mat4）、四元数（Quat）
- `rcmg-simd`: SIMD 抽象层（SSE4.1）
- `rcmg-traits`: 通用 trait 定义

**L2 数学基础层**：
- `rcmg-linalg`: 线性代数（LU/QR/SVD 分解、特征值求解）
- `rcmg-calculus`: 微积分（数值微分/积分）
- `rcmg-stats`: 统计学（均值、方差、分布）

**L3 几何描述层**：
- `rcmg-geometry`: 基础几何图元（AABB、Plane、Ray、Axis、CoordinateSystem）
- `rcmg-curve`: 曲线（Bezier、B-Spline、NURBS）
- `rcmg-surface`: NURBS 曲面
- `rcmg-mesh`: 网格处理
- `rcmg-topo`: B-Rep 拓扑结构

**L4 高级算法层**：
- `rcmg-collision`: 碰撞检测（GJK、EPA、SAT）
- `rcmg-constraints`: 约束求解（PGS、Jacobian）
- `rcmg-spatial`: 空间索引（BVH、Octree、KD-Tree）
- `rcmg-optim`: 优化算法（梯度下降、牛顿法）

**L5-L6 领域适配层**：
- `rcmg-physics`: 物理仿真（刚体动力学、摩擦、休眠、岛屿分组）
- `rcmg-robot`: 机器人学（FK/IK、动力学、RRT/RRT* 路径规划）
- `rcmg-cad`: CAD 建模（拉伸、旋转、布尔运算、STEP/IGES/OBJ）
- `rcmg-bim`: 建筑信息模型（IFC STEP 文件 I/O）
- `rcmg-autonomous`: 自动驾驶（Hybrid A* 路径规划）
- `rcmg-game`: 游戏引擎适配层（Transform、Camera）

#### P2: 基础测试覆盖
- 370+ 单元测试（全部通过）
- 文档测试覆盖核心 API
- 集成测试验证跨模块功能

#### P3: 性能优化与扩展

**SIMD 优化**：
- Mat4::mul_simd: 23.69ns → 16.47ns（-30.5%）
- Mat4::mul: 17.76ns → 7.93ns（-55.3%）
- Quat::mul: 12.34ns → 8.15ns（-33.9%）

**数学库扩展**：
- SVD 分解（Jacobi 算法）
- 特征值求解（QR 迭代）
- EPA 算法（穿透深度计算）
- SAT 算法（2D 凸多边形碰撞）

**系统完善**：
- 约束系统：多体支持、优先级系统、过约束检测（68 测试）
- 物理系统：摩擦模型、休眠机制、岛屿分组（52 测试）

#### P4: 领域扩展

**机器人学**：
- 数值 IK 求解器（阻尼最小二乘法）
- 雅可比矩阵计算（数值微分）
- RRT/RRT* 路径规划算法

**自动驾驶**：
- Hybrid A* 路径规划器
- 车辆运动学模型
- 碰撞检测集成

**BIM**：
- IFC STEP 文件解析器
- IFC STEP 文件导出器
- 基础 IFC 实体支持

**CAD**：
- 草图绘制（Profile）
- 拉伸操作（extrude）
- 旋转操作（revolve）
- STEP/IGES/OBJ 文件 I/O

### 性能

| 操作 | 时间 (ns) | 对比 glam |
|------|-----------|-----------|
| Mat4 mul (SIMD) | 16.47 | 7.07 (43%) |
| Mat4 mul (标量) | 7.93 | 7.07 (89%) |
| Quat mul | 8.15 | 4.69 (58%) |

### 文档
- 架构设计文档（CAD-ARCHITECTURE.md）
- 项目状态报告（PROJECT-STATUS-REPORT.md）
- P3 完成报告（P3-COMPLETION-REPORT.md）
- 开发进度报告（DEVELOPMENT-PROGRESS.md）

### 测试统计
- 总测试数：440+
- 代码量：36,655 行
- 模块数：24 个 crate

---

## [0.0.1] - 2026-04-21

### 新增
- 初始项目结构
- `rcmg-core` 基础实现（3967 行，65 测试）
- `rcmg-game` 游戏引擎适配层（786 行）
- Xor Engine 集成（完全替换 glam）

### 变更
- 确定分层架构（L0-L6）
- 泛型类型系统（支持 f32/f64/i32/u32）

---

## 版本说明

### 版本号规则

- **主版本号（Major）**：不兼容的 API 变更
- **次版本号（Minor）**：向后兼容的功能新增
- **修订号（Patch）**：向后兼容的问题修复

### 开发阶段

- **alpha**：早期开发阶段，API 可能频繁变动
- **beta**：功能基本完成，进行稳定性测试
- **rc**：候选发布版本，准备正式发布
- **stable**：稳定版本，可用于生产环境

---

## 路线图

### v0.2.0（计划中）
- [ ] 完成 P5 文档与示例阶段
- [ ] 性能基准测试报告
- [ ] 更多示例代码（碰撞检测、数学库、CAD 建模）
- [ ] API 稳定性改进

### v0.3.0（计划中）
- [ ] GPU 加速支持（wgpu 集成）
- [ ] 并行计算优化（rayon 集成）
- [ ] 更多 CAD 功能（倒角、圆角、扫掠）

### v1.0.0（目标）
- [ ] API 稳定
- [ ] 完整文档
- [ ] 生产环境验证
- [ ] 发布到 crates.io

---

## 贡献者

感谢所有为 RCMG 做出贡献的开发者！

- Claude Sonnet 4.6 - 核心开发
- [您的名字] - 欢迎贡献！

---

## 许可证

MIT + Apache 2.0 双许可

---

[Unreleased]: https://github.com/your-org/rcmg/compare/v0.1.0-alpha...HEAD
[0.1.0-alpha]: https://github.com/your-org/rcmg/releases/tag/v0.1.0-alpha
[0.0.1]: https://github.com/your-org/rcmg/releases/tag/v0.0.1
