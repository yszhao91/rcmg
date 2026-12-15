# rcmg-mesh

提供带来源的平面三角化、索引网格、邻接、细分、简化和规则标量场等值面提取。约束三角化的唯一 Owner 在本库；CAD/拓扑层负责提供参数域、材料标签和来源身份。

[设计职责导航](https://github.com/yszhao91/rcmg/blob/HEAD/docs/modules/L3-geometry/rcmg-mesh.md) · [源码入口](src/lib.rs) · [RCMG 安装与平台说明](https://yszhao91.github.io/rcmg/guide.html)

## 同格网挖填测量

[EarthworkGrid](src/measurement/earthwork.rs) 借用两张同配准、同拓扑的局部正交高度面。规则格网传采样数和实际 XZ 跨距，不等距格网传严格递增的 X、Z 米制坐标。高度按行存放，X 变化最快。两面共用高度倍率和从 (x+1,z) 至 (x,z+1) 的对角线。每片按零高差线分别积分，输出原地挖方、填方 m³。选区外不扫描，支持预算及按格取消。源地形精度、配准、不同三角网的叠合和地下空洞须由输入方另行处理。

[独立示例](../../examples/showcase/src/cases/earthwork.rs) 与 MCP 案例 `terrain-earthwork` 共用实现。先用 `rcmg_describe` 取参数，再用 `rcmg_run` 选择 `benched-hillside`。该预设为 100 m 等截面直线段，解析挖方 5,250 m³、填方 3,600 m³。工具限制每轴 2 至 256 点，合计至多 4,096 点。示例 JSON 另受 64 KiB 限制。

## 最小调用

```rust
use rcmg_mesh::{PlanarConstraint, PlanarConstraintLimits, triangulate_planar_constraints};
let points = [[0.0, 0.0], [2.0, 0.0], [0.0, 2.0]];
let edges = [[0, 1], [1, 2], [2, 0]].map(|vertices| PlanarConstraint {
    vertices, regions: Some([Some(7_u32), None]),
});
let limits = PlanarConstraintLimits { max_vertices: 3, max_constraints: 3, max_triangles: 1 };
let triangles = triangulate_planar_constraints(&points, &edges, limits).expect("有效三角区域");
assert_eq!(triangles.len(), 1);
```

上例外环逆时针，材料在有向边左侧；不是让后端自动修复任意交叉线网。

片段展示当前公开签名；集成项目还需按 [Cargo.toml](Cargo.toml) 声明直接使用的依赖。完整函数签名以 Rustdoc 为准。

## 数据结构与实际能力

本 README 是该模块能力与使用边界的规范入口；完整签名由源码生成的 Rustdoc 维护。

| 用途 | 数据结构 / API | 实现范围 | Owner |
|---|---|---|---|
| 平面材料域 | `PlanarConstraint<R>`、`PlanarConstrainedTriangle<R>` | `triangulate_planar_constraints[_with_work]`；输出原点索引、区域标签、约束边来源/方向 | [源码](src/constrained.rs) |
| 带孔多边形 | `PlanarPolygonVertex<T>`、`PolygonBoundaryTriangle<T>` | 多边形三角化、边界来源、工作量回调；Metric 与 CertifiedF32 边界策略 | [源码](src/triangulation.rs) |
| 网格数据与邻接 | `HalfedgeMesh`、`IndexedTriangleMesh` | 面/边/顶点访问、邻接组织、保内容身份的简化 | [源码](src/lib.rs) |
| 细分 | `IndexedPolygonMesh`、`CatmullClarkAttributes` | Loop 三角细分、Catmull–Clark 多边形细分及属性传递 | [源码](src/subdivision/mod.rs) |
| 顶点变形 | `IndexedPolygonMesh<T=f32>`、`MeshDisplacementLimits` | `displace_vertices_by_face_normals`：原生f32/f64，保原顶点和面索引、等权平均单位面法向 | [源码](src/displacement/vertices.rs) |
| 等值面 | `ScalarGrid`、`IsosurfaceOptions`、`IsosurfaceLimits` | 经典 256 项 Marching Cubes，复用边/端点索引 | [源码](src/isosurface/mod.rs) |
| 显示数据 | `MeshPresentation`、`MeshPresentationOptions` | 从源网格生成显示数据；保源映射供高层使用 | [源码](src/presentation.rs) |

## 输入、结果与能力边界

- 严格 PSLG 接口接收已原子化的二维线网：相交处已分割、同位置点身份已统一。它不隐式求交、近点焊接或新增作者点；重复点、交叉、非原子约束、冲突区域均有明确错误。
- `regions = Some([left, right])` 指有向边两侧材料，侧值 `None` 表示外部/孔；整个 `regions = None` 表示内部作者约束，不能混为同一含义。
- `PlanarConstraintLimits` 约束点、边和输出数量；`with_work` 传播停止原因。单次 Spade 原子操作内部没有更细的取消点，数量预算也不是全进程内存硬上限。
- 多边形入口可对合格多孔环复用同一约束后端，其余受支持输入沿原路径；这不扩大严格 PSLG 公开接口的准入。
- Loop/Catmull–Clark 是已实现能力，不应因没有网页演示标成待实现。具体拓扑和属性长度要求以各 checked 入口为准。
- Marching Cubes 使用经典表，不是 MC33；鞍形面/内部歧义不保证三线性场拓扑，不能当作闭合流形或精确实体布尔证书。

## 示例与平台

[多边形实验室](https://yszhao91.github.io/rcmg/labs.html#polygons) 调用原 Rust/WASM 三角化；当前 JS 入口 `triangulatePolygon` 不代表细分、简化或等值面均已绑定。

仓库还含 `examples/polygon_public_profile.rs` 与 `examples/subdivision_profile.rs` 性能输入。它们的编译/运行状态与 Web 实验室分别登记在示例目录，不能把性能源码存在算作已运行基准。

默认 `std`，该 feature 启用 `spade/std`；当前没有 `parallel`、`rayon` 或 `serde` feature。

[示例目录](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/README.md)区分源码、编译、实际运行、交互和公开部署；其 [catalog.json](https://github.com/yszhao91/rcmg/blob/HEAD/docs/examples/catalog.json) 是状态来源。本页不复制完成率或累计测试数量。

## 表面与单位密度测度 / Surface and unit-density properties

`measurement` 是三角边界测度的唯一 Owner；CAD 保留作者闭合校验与曲面离散，
Topo 将凹面/孔环和无向壳关联投影到本模块，不各自保存扇形面积或惯性近似。

```rust
use rcmg_core::XYZ;
use rcmg_mesh::measurement::{measure_triangle_surface, MeshMeasureOptions, MeshMeasureError};

fn main() -> Result<(), MeshMeasureError> {

let vertices = [XYZ::new(0_f64, 0., 0.), XYZ::new(2., 0., 0.), XYZ::new(0., 1., 0.)];
let surface = measure_triangle_surface(&vertices, &[[0, 1, 2]], MeshMeasureOptions::default())?;
assert!((surface.area - 1.).abs() < 1e-14);
assert!((surface.centroid.x - 2./3.).abs() < 1e-14);
Ok(())
}
```

`integrate_triangle_boundary` 返回同一规范 `BoundaryMassProperties`，质心使用 `XYZ<f64>`，
完整惯性使用 Core 列主序 `Mat3<f64>`。输入 f32 明确提升到 f64 累加，f64 不窄化。
借用输入、局部锚点/尺度、Core补偿归约；时间 O(V+T)，积分暂存 O(1)，不复制整个网格。
长度为 L（Xor 为 m），面积 L²、体积 L³、单位密度惯性 L⁵；实际密度另以一致量纲施加。

体积分入口要求调用方已证明闭合、相容绕序、无自交和正确空腔方向；它只检查索引、
有限性和预算，不自动焊接，也不提供嵌入或精确误差证书。空/退化/数值范围、容量和取消
分别拒绝，不返回原点或部分属性。`*_with_work` 保留调用方原始错误。

Surface and volume centroids are distinct. The generic tetrahedral moment implementation
has one Mesh owner; CAD/Topo supply author/topology adapters. Inputs are borrowed; f32 values
are accumulated in f64 and f64 values are never narrowed. Solid properties assume a valid
closed oriented embedding. Incidence checks are not a self-intersection or nesting certificate.

两页独立交互示例：
[面积与面积质心](https://yszhao91.github.io/rcmg/examples/showcase-mesh-surface-properties.html) ·
[体积与完整惯性](https://yszhao91.github.io/rcmg/examples/showcase-mesh-mass-properties.html)。
各预设单独导航，可编辑尺寸、孔/空腔、原顶点/索引、种子及预算；实际验收状态以目录为准。

## 许可

[MIT](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-MIT) 或 [Apache-2.0](https://github.com/yszhao91/rcmg/blob/HEAD/LICENSE-APACHE)；第三方资料保留各自声明。

## 法向与顶点变形 / Normals and vertex deformation

`polygon_unit_normal` 用完整有向面环的 Newell 平均法向，不采用前三点代表凹面。
先平移、消除尺度，复用Core补偿求和与checked归一化；这不是精确平面/退化证书。
`displace_vertices_by_face_normals` 返回同序位置；面列表借用，孤立点保留。
四类记录预算、取消、非法索引、零面积估计和相消法向均明确报告；零距离保原数据。
O(V+F+C)时间、O(V+最大单面角)暂存。预算不是进程峰值内存承诺。
立方体沿顶点平均法向移动d时支撑面只移动d/√3，因此不得称为等距壳偏移。

Native f32/f64 vertex deformation preserves indices and uses equal-weight unit face normals.
Concave faces use the full winding. Invalid indices, cancellation, capacity and undefined normals
are explicit failures. This operation neither rebuilds topology nor certifies equidistant solid shells.
