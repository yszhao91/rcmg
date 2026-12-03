# RCMG 常用类型与调用速查

本页按 2026-12-03 当前公开导出核对，帮助区分常用数据类型、字段和调用方式。完整签名、泛型约束及前置条件查对应 crate 的 Rustdoc 和原实现；本页不维护第二份完整 API 清单或能力完成度。

- [模块与数据结构分类](modules/README.md)：查职责及算法 Owner。
- [示例与验收目录](examples/README.md)：查真实可运行入口和分阶段证据。
- [Rust / Web 接入合同](WEB_AND_RUST_USAGE.md)：查依赖、features、平台和构建方式。

以下 Rust 片段使用直接子 crate 路径。使用根 facade 时，应选择相应 feature 并按 [根导出](../src/lib.rs) 查路径，不能只把 crate 名替换成 `rcmg`。

## 坐标、向量和点

| 类型与原实现 | 构造 | 分量读取 | 类型边界 |
| --- | --- | --- | --- |
| [XYZ<T>](../crates/rcmg-core/src/xyz.rs) | `XYZ::new(x, y, z)` | `.x`、`.y`、`.z`；也支持索引 | 公开坐标分量及数值运算；默认 `T = f32` |
| [Vec3<T>](../crates/rcmg-core/src/vec3.rs) | `Vec3::new(x, y, z)`、`Vec3::from_xyz(xyz)` | `.x()`、`.y()`、`.z()` | `XYZ<T>` 的向量包装；`inner` 为 crate 内部字段 |
| [Point3<T>](../crates/rcmg-geometry/src/point.rs) | `Point3::new(x, y, z)`、`Point3::from_xyz(xyz)` | `.x()`、`.y()`、`.z()` | 点包装；`inner` 为 crate 内部字段；`to_vec()` 返回 `Vec3<T>` |
| [XYZW<T>](../crates/rcmg-core/src/xyzw.rs) | `XYZW::new(x, y, z, w)` | `.x`、`.y`、`.z`、`.w` | `truncate()` 丢弃 w，返回 `XYZ<T>`；不执行透视除法 |

`Vec3` 确实由 [rcmg-core](../crates/rcmg-core/src/lib.rs) 公开导出。`.x` 与 `.x()` 取决于具体类型；不能把 `XYZ` 的字段规则套给 `Vec3` 或 `Point3`。库外不能构造 `Point3 { inner: ... }` 或读取 `point.inner`。

```rust
use rcmg_core::{Vec3, XYZ};
use rcmg_geometry::Point3;

let xyz = XYZ::new(1.0_f32, 2.0, 3.0);
let vector = Vec3::from_xyz(xyz);
let point = Point3::from_xyz(xyz);
assert_eq!(xyz.x, vector.x());
assert_eq!(point.z(), 3.0);
let coordinates = XYZ::new(point.x(), point.y(), point.z());
assert_eq!(coordinates, xyz);
```

### 归一化与方向

`XYZ`、`Vec3` 的浮点实现提供 `dot`、`cross`、`length`、`normalize`、`try_normalize`、`normalize_or_zero`。这些返回新值，不原地修改接收者。

- `normalize()` 直接按长度相除；零长度、非有限输入或中间溢出不能被当作有效单位向量，不应依赖它稳定 panic。
- 当前 `XYZ::try_normalize()` 按**平方长度大于 `1e-10`**判定，`Vec3` 复用它；返回 `Option` 不等于已验证全部有限性或所有数值尺度。
- `normalize_or_zero()` 沿同一 `try_normalize()` 结果回退零向量。这个回退是否符合业务语义由调用方决定。
- [Direction3<T>](../crates/rcmg-geometry/src/direction/direction3.rs) 是几何库实际导出的方向类型，使用 `new`、`from_vec`、`try_from_vec`、`as_vec`；不要假定类型名为 `Dir3`。其 `try_from_vec` 检查的是**长度**阈值，与上述平方长度合同不同。

调用方应先满足相应算法对有限性、尺度和方向的前置条件，不能把这些便捷构造当成通用数值认证入口。

## 矩阵与四元数

| 类型与原实现 | 公共布局 | 常用入口 |
| --- | --- | --- |
| [Mat3<T>](../crates/rcmg-core/src/mat3.rs) | `x_axis`、`y_axis`、`z_axis` 为三列 `XYZ<T>` | `from_cols`、`identity`、`transpose`、`determinant`；矩阵乘 `XYZ` |
| [Mat4<T>](../crates/rcmg-core/src/mat4.rs) | 四列 `XYZW<T>`，第四列名为 `w_axis` | `from_cols`、`identity`、`transpose`；矩阵乘 `XYZW` |
| [Quat<T>](../crates/rcmg-core/src/quat.rs) | 公开 `x`、`y`、`z`、`w`，w 为实部 | `from_xyzw`、`identity`、`normalize`、`conjugate`、`mul_vec3`、`to_mat3` |

矩阵按列组织。`Quat::mul_vec3` 接收和返回 `XYZ<T>`；表示旋转时需要满足单位四元数前置条件。`Quat::normalize` 同样不是零值或非有限值的校验 API。

```rust
use rcmg_core::{Mat4, Quat, XYZ, XYZW};

let rotation = Quat::<f32>::identity();
assert_eq!(rotation.mul_vec3(XYZ::X), XYZ::X);
let point = XYZW::new(1.0_f32, 2.0, 3.0, 1.0);
assert_eq!(Mat4::<f32>::identity() * point, point);
```

## 常用几何对象

下表均从 [rcmg-geometry 根导出](../crates/rcmg-geometry/src/lib.rs) 使用；各行的 T 是否允许整数、需要哪些 trait，以原方法签名为准。

| 类型与原实现 | 确认的公共字段 / 调用 |
| --- | --- |
| [Triangle3<T>](../crates/rcmg-geometry/src/triangle.rs) | `.a`、`.b`、`.c` 是 `Point3<T>`；`Triangle3::new(a, b, c)`；`vertices()` 返回 `[Point3<T>; 3]`，没有 `vertices` 字段 |
| [Sphere<T>](../crates/rcmg-geometry/src/sphere.rs) | `.center: Point3<T>`、`.radius: T`；`Sphere::new(center, radius)`；球心分量使用 `sphere.center.x()` |
| [OBB<T>](../crates/rcmg-geometry/src/obb.rs) | `.center: Point3<T>`、`.axes: Mat3<T>`、`.half_extents: Vec3<T>`；例如 `obb.axes.x_axis` 与 `obb.half_extents.x()` |
| [Cylinder<T>](../crates/rcmg-geometry/src/cylinder.rs) | `.base: Point3<T>`、`.axis: Vec3<T>`、`.radius`、`.height`；`Cylinder::new(base, axis, radius, height)` |
| [Plane<T>](../crates/rcmg-geometry/src/plane.rs) | `.origin: XYZ<T>`、`.normal: XYZ<T>`；`Plane::new(origin, normal)`；`Plane3` 是 `Plane<f32>` 的别名 |
| [Ray](../crates/rcmg-geometry/src/ray.rs) | `.origin`、`.direction` 都是 `XYZ<f32>`；`Ray::new(origin, direction)`、`point_at(t)` |
| [Line3<T>](../crates/rcmg-geometry/src/primitives.rs) | `.origin`、`.direction` 都是 `XYZ<T>`；`Line3::new(origin, direction)`、`point_at(t)` |

`Cylinder::new` 不替调用方归一化 axis，`OBB::new` 不替调用方正交化 axes。`Plane::new`、`Ray::new` 和 `Line3::new` 会调用归一化；正常输入须满足有效方向要求。各查询对退化和数值范围的处理仍按自身合同，不能从字段公开或构造成功推断几何有效。

```rust
use rcmg_core::Vec3;
use rcmg_geometry::{Cylinder, Point3, Triangle3};

let origin = Point3::new(0.0_f32, 0.0, 0.0);
let triangle = Triangle3::new(
    origin,
    Point3::new(1.0, 0.0, 0.0),
    Point3::new(0.0, 1.0, 0.0),
);
assert_eq!(triangle.vertices()[1].x(), 1.0);
let cylinder = Cylinder::new(origin, Vec3::Z, 2.0, 3.0);
assert_eq!(cylinder.axis.z(), 1.0);
```

## 装配所用坐标系

CAD 装配复用 [rcmg-geometry::CoordinateSystem<T>](../crates/rcmg-geometry/src/coordinate_system.rs)，例如 [Component.transform](../crates/rcmg-cad/src/assembly/component.rs)。它不是装配层另定义的 `origin + axes` 结构。

三维坐标系有四个公开 `XYZ<T>` 字段：`origin`、`x_axis`、`y_axis`、`z_axis`。构造为 `CoordinateSystem::new(origin, x_axis, y_axis, z_axis)`，会分别归一化轴，但**不会正交化**；调用方须提供有效正交轴。

- `identity()`、`translated(offset)`：单位坐标系和返回新坐标系的平移。
- `to_global(local)`、`to_local(global)`：在有效正交坐标架下转换。
- `to_matrix()`：返回 `Mat4<T>`。
- `compose(&other)`：先应用 other，再应用 self。

```rust
use rcmg_core::{Quat, XYZ};
use rcmg_geometry::CoordinateSystem;

let axes = Quat::<f32>::identity().to_mat3();
let frame = CoordinateSystem::new(
    XYZ::new(10.0, 0.0, 0.0),
    axes.x_axis,
    axes.y_axis,
    axes.z_axis,
);
assert_eq!(frame.to_global(XYZ::ZERO), frame.origin);
```

不要访问不存在的 `frame.axes` 或 `frame.translation`。二维 `CoordinateSystem2::rotated(angle)` 与三维坐标系是不同接口，不能按名称互相套用。装配领域操作查 [CAD 公共门面](../crates/rcmg-cad/src/api/mod.rs)，不在调用处复制装配求解或变换链。

## checked 查询与报告入口

下列是已经存在、旧概览容易漏列的公共入口。它们有各自的数据和终止合同，不与前面的便捷类型混用，也不构成全库符号清单。

| 问题 | 当前入口 | 需要消费的合同 |
| --- | --- | --- |
| 线段到线段最近点 | [segment_pair::closest_segment_pair_checked](../crates/rcmg-geometry/src/segment_pair.rs) | 原端点/参数、平方距离保守区间、坐标误差；不是拓扑相交判据 |
| f64 射线基础查询 | [ray_query::Ray3](../crates/rcmg-geometry/src/ray_query/ray.rs) 与 [查询导出](../crates/rcmg-geometry/src/ray_query/mod.rs) | `Ray3::new` 返回 Result，稳定归一化；坐标绝对值限 1e100，命中 distance 为长度，错误与 `Ok(None)` 未命中区分 |
| 三角网格射线 | [ray_triangle_mesh](../crates/rcmg-geometry/src/ray_query/mesh.rs) | 查询预算、命中源三角身份与真实距离，不能丢弃停止/数值错误 |
| 区间与多项式实根 | [Interval64](../crates/rcmg-scalar/src/interval.rs)、[Polynomial64 / isolate_real_roots](../crates/rcmg-scalar/src/polynomial/mod.rs) | 区间边界、误差、容量、深度限制和终止身份；估计值不替代隔离证书 |
| 对称特征分解 | [Eigen2::try_new_symmetric](../crates/rcmg-linalg/src/eigen/fixed2.rs)、[Eigen3](../crates/rcmg-linalg/src/eigen/fixed3.rs) | 对称输入、迭代上限、容差、`SpectralDiagnostics` / `SpectralError` |
| 稀疏求解 | [solve_sparse_system 与迭代入口](../crates/rcmg-linalg/src/sparse/mod.rs) | 矩阵结构/预条件器资格、终止报告、数值范围和工作区复用身份 |
| 曲线拟合 | [fitting 三入口](../crates/rcmg-curve/src/fitting.rs) | `Result<FitResult<T>,FitError<T>>`；error 为 RMS，max_error 为最大样本距离，并非连续 Hausdorff 界 |
| 曲线求交 | [CurveIntersectionReport](../crates/rcmg-curve/src/intersection/types.rs) | 已复验交点和未决参数区域分开；未决不等于无交点 |
| NURBS 解析微分 | [evaluate_nurbs_surface_jet](../crates/rcmg-surface/src/nurbs_differential.rs) | 当前作者 `NurbsSurface` 为 f32；原生 UV、有限正权重、范围与退化错误。点求值的 checked 函数在同模块内 |
| 主曲率及方向 | [SurfaceAnalysis](../crates/rcmg-surface/src/analysis/curvature.rs) | Result、U×V 法向、成对的 k1/k2 与三维方向；脐点方向状态为 Indeterminate |
| 自动微分与 ODE | [calculus 导出](../crates/rcmg-calculus/src/lib.rs) | 稀疏前向一/二阶微分、checked 差分、RK45 事件和 BDF DAE 各自的错误/终止报告 |

通用容差由 [Tolerance](../crates/rcmg-scalar/src/tolerance.rs) 明确量纲；不能只传一个未说明单位的 epsilon 给所有算法。公开方法存在、数值边界已定义、特定测试通过和完整领域可投产须分别判断。所有 JS 导出及 f64 传输/f32 BVH 的区别见 [FFI 说明](../crates/rcmg-ffi/README.md)。

## 查询签名与生成 Rustdoc

优先查对应 crate 的 `src/lib.rs` 导出，再进入上面的原实现链接核对签名。`rg` 可用于定位；不要依据“可能是包装类型”一类猜测访问私有字段。

从独立 RCMG 仓库根生成本页所涉基础 API 文档：

```text
cargo doc --manifest-path Cargo.toml -p rcmg-core -p rcmg-geometry --no-deps
```

在 Xor 源树根则将 manifest 改为 `rcmg/Cargo.toml`，并遵守原统一 Cargo 调度、空间准入与关闭增量构建规则。输出位于所选 target 的 `doc` 目录。安装、平台与完整构建说明继续由[接入文档](WEB_AND_RUST_USAGE.md)维护；本页命令不是已编译或已验收声明。
