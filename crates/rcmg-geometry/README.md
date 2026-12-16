# rcmg-geometry：图元、精确谓词与 checked 几何查询

`collinear3d_checked`在原认证谓词Owner组合三次二维方向认证，使用原`XYZ<f64>`并覆盖全部有限f32精确扩宽输入；重复点视为共线。它区分已认证共线、已认证非共线与未认证数值域，不把普通叉积的数值零当作退化；Physics网格验证消费同一实现。


更新：2026-12-12。以下是当前源码入口与合同核对，不是全库完成率或本次重新运行测试的声明。

本库同时提供基础图元和带数值合同的通用查询。线段最近点、射线查询、精确谓词、凸选择体与稳定三角法向都已有原公共 Owner，不能因旧概览漏列而当成算法缺口。

## 当前实现与使用入口

| 能力 | 公开类型、行为与数据合同 | 唯一实现入口 |
| --- | --- | --- |
| 图元与坐标架 | `Point2/3`、`Segment2/3`、`Triangle2/3`、圆/弧/椭圆/多边形、AABB/OBB、球/圆柱/圆锥/胶囊/环面、平面与坐标系。 | [源码](src/lib.rs) |
| 精确谓词 | `orient2d_sign`、`orient3d_sign`、`incircle_sign`、`insphere_sign` 返回 `CertifiedPredicate` / `PredicateError`；一般展开式归Scalar，圆内使用固定robust1.2.0自适应后端，保原指数门禁。 | [源码](src/certified_predicates.rs) · [后端与许可](THIRD_PARTY_NOTICES.md) |
| 线段最近点 | `segment_pair::closest_segment_pair` 与 `closest_segment_pair_checked`；后者给平方距离保守区间/坐标误差，保留退化和近乎平行数值合同。 | [源码](src/segment_pair.rs) |
| f64 射线 | `ray_query::Ray3`、`RayTarget3`、`RayTargetHit`、`RayQueryLimits`、单目标 `ray_aabb`/`ray_sphere`/`ray_plane`/`ray_triangle` 及 `ray_triangle_mesh`。混合批查原子失败，按距离/输入索引排序，并在错误中保留输入索引。 | [源码](src/ray_query/mod.rs) |
| 选择和裁剪 | `ConvexVolume`、`HalfSpace3`、`ConvexClipRegion` 及凸交顶点；不依赖 UI/App 状态。 | [源码](src/convex_volume.rs) |
| 拓扑前置查询 | `line_incidence`、线支撑关系、平面架关系、绕数和有向面积；根据原报告区分几何关系与数值拒绝。 | [源码](src/line_support_relation.rs) |
| 稳定法向/环面 | `triangle_unit_normal_f32` 复用精确子式与缩放范数；`ray_torus` 复用多项式实根核。 | [源码](src/triangle/normal.rs) |

### 线性集合 / Linear domains

`line_incidence::certify_line_incidence_domains_f32(first, first_domain, second, second_domain)`
使用原两点定义`a+(b-a)t`，`LineParameterDomain::{Segment,Ray,Infinite}`分别为[0,1]、
[0,+∞)和整实数域。不使用世界epsilon改变相交资格，不先窄化方向；不同长度单位
必须在调用边界统一，Xor使用m。结果`LineIncidenceExact`区分Disjoint/Point/Overlap，
认证失败是Result错误，不是无交。

重叠`boundaries()`按第一来源参数升序保两个可选边界；首/尾None分别代表负/正无界，
两个None是整线重合。`ends/into_ends`只投影有限双端并返回Result，不人工截断无限线。
每个有限边界/交点复用原`CertifiedLineIntersection`缓存参数和ties-even舍入；
`RoundedLineIntersection`是派生存储值，唯一Owner登记在根架构表；不是空间索引后端，
不为它新建结构族。公开字段不提供认证资格，不能拿用户构造的存储值替代原私有证书。
`round_within(tolerance)`校验正有限长度误差，None表示f32存储不足，不改变几何关系。
`project_point_parameter_f32`只是原点到线域的候选参数/重建残差验证，不是精确交点证书。

*The original f32 two-point model and exact parameter evidence are reused for segment, ray and
infinite-line sets. Continuous overlap, unbounded boundaries and storage precision remain explicit.
No new author model, world-space welding epsilon or false empty result is introduced.*

## 适用边界

- 本轮解析量合同：`Sphere<T>`的球心/半径，以及`Cylinder<T>`的底面中心/半径/高度按m传递；轴向是无量纲单位向量。`surface_area/lateral_area`返回m²，`volume`返回m³。`Axis2/Direction2/Direction3`的平行/正交判定容差按rad；方向分量无量纲。泛型π与4/3在目标精度计算；构造器仍保原合法域前置，不把本轮常量修订当作新增checked准入或全有限数值域认证。
- 原 `AABB::try_from_min_max` / `validate` 返回 `AabbInputError`，区分非有限输入和反向范围；允许零厚度与点盒。沿用原公开字段和 `AABB::EMPTY` 累积哨兵，修改字段后须重新校验；不另加宿主包围盒模型。
- 根导出的 `Ray` 是 f32 便捷类型，`ray_query::Ray3` 是 checked f64 查询类型，二者构造/方向/参数合同不同。批查询距离沿用输入坐标单位；Xor 调用链以 m 传入。
- 距离及其误差证书不等于拓扑相交证书；近乎平行的最近参数可不唯一。
- 精确谓词判断的是输入浮点数对应的符号，仍有有限性/容量/数值范围合同；不能把 Result 错误解释为未命中。
- 本库不实现所有图元两两组合，也不因有 Triangle/Polygon 类型便等于任意 BRep 或网格布尔；构造修改由各原 Owner 负责。

## Rust、FFI 与 Web

Rust：基础和 checked 查询均有真实接口。FFI/Web：segmentClosestPair 直接绑定 checked 最近点；混合图元批查通过 `showcase-ray-batch` 调用原 Rust/WASM 接口；三角化/BVH 演示分别由 mesh/spatial 拥有，不能都计成本库新算法。默认 std；关闭自身 feature 与全依赖 no_std 验证分开。

依赖与 features 以 [Cargo.toml](Cargo.toml) 为准；接入步骤见 [Rust/Web 指南](https://yszhao91.github.io/rcmg/guide.html)。本说明不把版本字段当成 crates.io 已发布证明。

## 可核验依据

[最近点独立合同](tests/segment_pair_contract.rs)、[谓词数值范围](tests/certified_predicate_range.rs)、[法向尺度合同](tests/triangle_normal_contract.rs)、[基础几何合同](tests/basic_geometry_contract.rs)、[混合射线批查合同](src/ray_query/targets_tests.rs)。这些是实现或测试源码入口，存在测试不等于本次已执行；实际 Native、WASM、Node、浏览器证据按 [示例目录](https://github.com/yszhao91/rcmg/blob/main/docs/examples/catalog.json) 分项记录。没有演示也不等于对应 Rust 能力未实现。

许可见根 [MIT](https://github.com/yszhao91/rcmg/blob/main/LICENSE-MIT) / [Apache-2.0](https://github.com/yszhao91/rcmg/blob/main/LICENSE-APACHE)；第三方依赖按发布包所附原许可另核。

## 单位方向不变量 / Unit-direction invariants

`Direction2/3::try_from_vec`直接调用Core检查归一化，有限非零的微小/巨大向量均可用。
`new/from_vec`与文档一致，对零或非有限输入panic；需要拒绝回执时用checked入口。
`Direction3::cross`现返回`Option<Direction3>`，平行None；不得构造NaN单位方向。
serde仍用原`inner`结构，只接受有限非零单位值（每分量32*Scalar EPSILON，无量纲），
通过时保原位模式，不静默归一化存档；不把结构化serde流测试当成全部编码器已验。

Checked construction shares Core normalization. Cross returns None when its direction is undefined.
The existing serde wire shape remains unchanged; accepted unit values preserve their bits.

## 星体固连与局部坐标

`geodesy::ReferenceEllipsoid` 接受赤道和极半径（m）。`GeodeticPosition` 使用东经、北纬（rad）和椭球高（m）。正反算使用 f64，`enu_frame` 返回可直接用于 to_local 和 to_global 的 CoordinateSystem。两极法线确定，东向由输入锚点经度指定。反算旋转轴上的经度约定为 0。调用者保证参考系、历元和高程来源一致。未提供投影、地球与月球间的基准变换或大地水准面修正。
