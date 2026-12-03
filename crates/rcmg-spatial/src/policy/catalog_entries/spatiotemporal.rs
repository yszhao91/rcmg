//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const TIME_SWEPT_BVH: SpatialStructureDescriptor = entry!(
    "time.swept_bvh",
    F::Spatiotemporal,
    M::Implemented,
    D::Three,
    U::Kinetic,
    &[Q::BoundsOverlap, Q::CandidatePairs, Q::ContinuousTime],
    Some("swept_bvh"),
    "用扫掠包围体保守覆盖运动",
    "高速旋转会造成包围过松",
    "连续碰撞、机构运动包络",
);

pub(super) const TIME_TEMPORAL_INTERVAL_TREE: SpatialStructureDescriptor = entry!(
    "time.temporal_interval_tree",
    F::Spatiotemporal,
    M::Implemented,
    D::One,
    U::ImmutableBuild,
    &[Q::IntervalOverlap, Q::ContinuousTime],
    Some("temporal_interval"),
    "事件和有效时间窗查询直接",
    "必须与空间候选结构组合",
    "驱动时律、接触事件、动画区间",
);

pub(super) const TIME_EVENT_CALENDAR: SpatialStructureDescriptor = entry!(
    "time.event_calendar",
    F::Spatiotemporal,
    M::Implemented,
    D::One,
    U::Incremental,
    &[Q::ContinuousTime],
    Some("event_calendar"),
    "稳定 ID 取消、重排和确定性同刻排序",
    "只管理事件时序，不计算空间或机构状态",
    "动力学事件、证书失效、接触切换、机构控制",
);

pub(super) const TIME_BVH4D: SpatialStructureDescriptor = entry!(
    "time.bvh4d",
    F::Spatiotemporal,
    M::Planned,
    D::Arbitrary,
    U::ImmutableBuild,
    &[Q::BoundsOverlap, Q::ContinuousTime],
    None,
    "统一查询时空轨迹包围体",
    "维数增加导致重叠和内存增长",
    "离线运动研究、轨迹干涉",
);

pub(super) const TIME_KINETIC_CERTIFICATES: SpatialStructureDescriptor = entry!(
    "time.kinetic_certificates",
    F::Spatiotemporal,
    M::Planned,
    D::Arbitrary,
    U::Kinetic,
    &[Q::Nearest, Q::CandidatePairs, Q::ContinuousTime],
    None,
    "只在证书失效事件更新组合关系",
    "解析运动假设和事件鲁棒性要求高",
    "齿轮链条、动态最近关系、机构求解",
);
