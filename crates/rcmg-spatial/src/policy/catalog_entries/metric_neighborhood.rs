//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const METRIC_KD_TREE: SpatialStructureDescriptor = entry!(
    "metric.kd_tree",
    F::MetricNeighborhood,
    M::Implemented,
    D::Three,
    U::ImmutableBuild,
    &[Q::Nearest, Q::KNearest, Q::Radius, Q::OrthogonalRange],
    Some("kdtree"),
    "低维欧氏点集查询高效",
    "高维退化且动态更新需重建",
    "草图吸附、点云最近点、配准候选",
);

pub(super) const METRIC_BALL_TREE: SpatialStructureDescriptor = entry!(
    "metric.ball_tree",
    F::MetricNeighborhood,
    M::Planned,
    D::Arbitrary,
    U::ImmutableBuild,
    &[Q::Nearest, Q::KNearest, Q::Radius],
    None,
    "适合一般度量和中高维聚类",
    "构建质量依赖分割策略",
    "曲线描述子、点云邻域",
);

pub(super) const METRIC_VP_TREE: SpatialStructureDescriptor = entry!(
    "metric.vp_tree",
    F::MetricNeighborhood,
    M::Experimental,
    D::Arbitrary,
    U::ImmutableBuild,
    &[Q::Nearest, Q::KNearest, Q::Radius],
    Some("vp_tree"),
    "只依赖距离函数",
    "非均匀数据可能失衡",
    "拓扑签名、特征匹配",
);

pub(super) const METRIC_COVER_TREE: SpatialStructureDescriptor = entry!(
    "metric.cover_tree",
    F::MetricNeighborhood,
    M::Planned,
    D::Arbitrary,
    U::Incremental,
    &[Q::Nearest, Q::KNearest, Q::Radius],
    None,
    "支持一般度量和增量数据",
    "常数与实现复杂度较高",
    "在线扫描、增量配准",
);

pub(super) const METRIC_GNAT: SpatialStructureDescriptor = entry!(
    "metric.gnat",
    F::MetricNeighborhood,
    M::Planned,
    D::Arbitrary,
    U::ImmutableBuild,
    &[Q::Nearest, Q::KNearest, Q::Radius],
    None,
    "多枢轴度量空间剪枝",
    "内存和构建成本高",
    "高维形状检索、特征数据库",
);
