//! 原结构族的职责分组；成熟度与叶级目录合同保持原记录。
use super::*;

pub(super) const PARAMETER_CURVE: F = f!(
    "parameter.curve",
    "曲线参数域索引",
    D::ParametricIndex,
    "rcmg-spatial",
    A::Derived,
    U::ImmutableBuild,
    M::Partial,
    SPATIAL_CATALOG,
    Registered,
    &[
        C::BoundsRange,
        C::ParameterLookup,
        C::IntervalStabbing,
        C::Nearest,
    ],
    &[
        "Arc-Length Table",
        "Knot Span Index",
        "Curve Segment BVH",
        "Monotone Interval Index",
    ],
    "曲线求交、投影、最近点、弧长参数化",
);

pub(super) const PARAMETER_SURFACE: F = f!(
    "parameter.surface",
    "曲面参数域索引",
    D::ParametricIndex,
    "rcmg-spatial",
    A::Derived,
    U::ImmutableBuild,
    M::Partial,
    SPATIAL_CATALOG,
    Registered,
    &[
        C::BoundsRange,
        C::ParameterLookup,
        C::PointLocation,
        C::Nearest,
    ],
    &[
        "UV Patch Tree",
        "Trim Loop Index",
        "Parameter-Domain BVH",
        "Knot Cell Index",
    ],
    "曲面求交、裁剪定位、投影、细分",
);

pub(super) const GEOMETRY_PROXIMITY_SUBDIVISION: F = f!(
    "geometry.proximity_subdivision",
    "邻近与剖分结构",
    D::ProximitySubdivision,
    "rcmg-algo",
    A::Derived,
    U::Transactional,
    M::Planned,
    ALGORITHM_CATALOG,
    Registered,
    &[
        C::Nearest,
        C::PointLocation,
        C::TopologyIncidence,
        C::StableIdentity,
    ],
    &[
        "Delaunay",
        "Constrained Delaunay",
        "Voronoi",
        "Medial Axis",
        "Nearest Feature Graph",
    ],
    "网格生成、净空、偏置、自适应采样、中轴",
);
