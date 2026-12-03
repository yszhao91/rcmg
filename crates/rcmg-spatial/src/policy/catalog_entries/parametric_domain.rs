//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const PARAMETER_CURVE_INTERVAL: SpatialStructureDescriptor = entry!(
    "parameter.curve_interval",
    F::ParametricDomain,
    M::Implemented,
    D::One,
    U::ImmutableBuild,
    &[Q::IntervalOverlap, Q::ParameterDomain],
    Some("parameter_domain"),
    "保留 f64 参数区间和稳定 span ID",
    "不提供 Bezier 凸包剪枝",
    "曲线求交、投影、细分候选",
);

pub(super) const PARAMETER_SURFACE_PATCH: SpatialStructureDescriptor = entry!(
    "parameter.surface_patch",
    F::ParametricDomain,
    M::Implemented,
    D::Two,
    U::ImmutableBuild,
    &[Q::PointLocation, Q::ParameterDomain],
    Some("parameter_domain"),
    "U/V 区间组合且不降为屏幕精度",
    "当前不是自适应 NURBS patch 层次",
    "曲面求交、最近点、网格化",
);

pub(super) const PARAMETER_BEZIER_CLIP_TREE: SpatialStructureDescriptor = entry!(
    "parameter.bezier_clip_tree",
    F::ParametricDomain,
    M::Planned,
    D::Arbitrary,
    U::ImmutableBuild,
    &[Q::ParameterDomain, Q::Nearest],
    None,
    "利用凸包和参数细分强剪枝",
    "需认证终止与退化回退",
    "曲线曲面求交、反求参数",
);

pub(super) const PARAMETER_NURBS_PATCH_HIERARCHY: SpatialStructureDescriptor = entry!(
    "parameter.nurbs_patch_hierarchy",
    F::ParametricDomain,
    M::Planned,
    D::Two,
    U::Refit,
    &[Q::BoundsOverlap, Q::ParameterDomain, Q::Nearest],
    None,
    "连接参数域、对象域包围体和误差界",
    "缓存失效与 knot 修改传播复杂",
    "精确曲面求交、投影、细分",
);
