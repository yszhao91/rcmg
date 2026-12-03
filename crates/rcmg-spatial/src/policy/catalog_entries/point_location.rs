//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const LOCATION_INTERVAL_TREE: SpatialStructureDescriptor = entry!(
    "location.interval_tree",
    F::PointLocation,
    M::Implemented,
    D::One,
    U::ImmutableBuild,
    &[Q::PointLocation, Q::IntervalOverlap],
    Some("interval_tree"),
    "稳定区间重叠和包含查询",
    "只解决一维定位",
    "参数 span、时间区间、投影候选",
);

pub(super) const LOCATION_SEGMENT_TREE: SpatialStructureDescriptor = entry!(
    "location.segment_tree",
    F::PointLocation,
    M::Planned,
    D::One,
    U::Versioned,
    &[Q::PointLocation, Q::IntervalOverlap],
    None,
    "区间聚合与离散坐标查询稳定",
    "坐标压缩和动态版本管理复杂",
    "扫描线、工程图区间分析",
);

pub(super) const LOCATION_TRAPEZOIDAL_MAP: SpatialStructureDescriptor = entry!(
    "location.trapezoidal_map",
    F::PointLocation,
    M::Planned,
    D::Two,
    U::Incremental,
    &[Q::PointLocation],
    None,
    "平面细分点定位查询快",
    "退化线段和增量历史 DAG 复杂",
    "草图区域、投影轮廓命中",
);

pub(super) const LOCATION_KIRKPATRICK: SpatialStructureDescriptor = entry!(
    "location.kirkpatrick",
    F::PointLocation,
    M::Planned,
    D::Two,
    U::ImmutableBuild,
    &[Q::PointLocation],
    None,
    "静态平面细分对数级定位",
    "需要可靠三角化和层次简化",
    "稳定工程图、静态区域查询",
);

pub(super) const LOCATION_WINDING_HIERARCHY: SpatialStructureDescriptor = entry!(
    "location.winding_hierarchy",
    F::PointLocation,
    M::Planned,
    D::Three,
    U::Refit,
    &[Q::PointLocation, Q::Nearest],
    None,
    "适合非闭合或复杂网格内外分类",
    "需要误差界和近场精确回退",
    "导入网格修复、内外判定",
);
