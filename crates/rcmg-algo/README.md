# rcmg-algo

组合通用几何、空间分割和拓扑能力，提供三角实体布尔、点列偏移/圆角及网格处理。精确 B-Rep 领域操作在 rcmg-cad，二维布尔等基础判定在相应几何 Owner。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L4-algorithms/rcmg-algo.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 最小调用

```rust
use rcmg_algo::offset::offset_curve;
use rcmg_core::XYZ;
let points = [XYZ::new(0.0_f64, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];
let shifted = offset_curve(&points, 2.0, XYZ::new(0.0, 1.0, 0.0));
assert_eq!(shifted.points[0], XYZ::new(0.0, 2.0, 0.0));
```

此 API 是恒定方向平移；`normal` 不会自动归一化。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 三角实体布尔 | `BooleanEngine`、`BooleanResult`；集合操作直接用 `rcmg_topo::BooleanOp` | 双向 BSP 分类、共面处理、边界清理、可选拓扑重建 | [源码](src/boolean/engine.rs) |
| 曲线/曲面关系 | 布尔子模块的求交与曲面求交接口 | 组合现有曲线、曲面和空间核；支持范围随几何族及终止报告区分 | [源码](src/boolean/mod.rs) |
| 点列偏移 | `OffsetCurve<T>`、`offset_curve` | 沿给定法向常量平移；另有基于局部切线的平面点列偏移 | [源码](src/offset.rs) |
| 圆角点列 | `FilletParams`、`fillet_edge`、`variable_radius_fillet` | 恒半径拐角圆弧采样与有限的变半径采样 | [源码](src/fillet.rs) |
| 网格处理 | `Mesh`、`MeshVertex`、`MeshTriangle` | 三角网格表示及平滑、清理/简化相关处理 | [源码](src/mesh_processing.rs) |

## 输入、结果与能力边界

- `BooleanEngine` 输入是闭合、有向、满足容差质量要求的三角实体；`tolerance` 是模型空间绝对容差。合法正值沿旧合同不小于 `1e-8`，非法配置在执行时拒绝。
- 布尔结果包含有向三角形、可选 `TopologyMesh` 和清理诊断。重建失败传播 `TopologyFailed`；有结果不能反推任意输入的流形性已被完整认证。
- `offset_curve(points, distance, normal)` 精确执行 `p + normal * distance`，不是通用轮廓等距偏移、stroke 或自交消解。`offset_planar_curve` 的相邻切线平均也不自动提供拓扑修复。
- `variable_radius_fillet` 等半径分支复用恒半径圆弧；不等半径仍是半径族中点采样，不保证两端切向与指定曲率律。实体边的工程圆角使用 CAD 对应合同。
- 网格处理的 `Mesh` 与 Topo 作者拓扑不是同一数据类型；跨域使用要保留调用方的来源关系。约束求解、碰撞检测分别属于 `rcmg-constraints`、`rcmg-collision`，不是本库缺失的同名模块。

## 示例与平台

示例目录尚无本库独立 example/JS 入口。源码中有布尔、偏移和圆角回归；测试与面向用户的可视化示例分别登记，不能相互充数。

默认 `std`；依赖现有 Curve、Surface、Mesh、Topo、Spatial 等公共库。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。
