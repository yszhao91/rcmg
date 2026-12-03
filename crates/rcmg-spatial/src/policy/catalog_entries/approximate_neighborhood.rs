//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const APPROX_HNSW: SpatialStructureDescriptor = entry!(
    "approx.hnsw",
    F::ApproximateNeighborhood,
    M::Planned,
    D::Arbitrary,
    U::Incremental,
    &[Q::Nearest, Q::KNearest, Q::Radius],
    None,
    "高维、大规模数据的高召回图导航",
    "必须报告 recall@k、ef、随机种子和峰值内存，不能用于精确判定",
    "点云粗配准、形状描述子检索",
);

pub(super) const APPROX_LSH: SpatialStructureDescriptor = entry!(
    "approx.lsh",
    F::ApproximateNeighborhood,
    M::Planned,
    D::Arbitrary,
    U::ImmutableBuild,
    &[Q::Nearest, Q::KNearest, Q::Radius],
    None,
    "可按概率界和哈希表数量调节召回",
    "度量族受限且内存放大明显",
    "海量特征候选、相似零件检索",
);

pub(super) const APPROX_IVF_PQ: SpatialStructureDescriptor = entry!(
    "approx.ivf_pq",
    F::ApproximateNeighborhood,
    M::Planned,
    D::Arbitrary,
    U::ImmutableBuild,
    &[Q::Nearest, Q::KNearest],
    None,
    "倒排分区与乘积量化适合内存受限的超大集合",
    "训练分布漂移和量化误差必须诊断",
    "超大点云、远程模型检索",
);

pub(super) const APPROX_RANDOMIZED_KD_FOREST: SpatialStructureDescriptor = entry!(
    "approx.randomized_kd_forest",
    F::ApproximateNeighborhood,
    M::Planned,
    D::Arbitrary,
    U::ImmutableBuild,
    &[Q::Nearest, Q::KNearest],
    None,
    "按检查叶节点预算调节延迟和召回",
    "高维性能仍会退化且构建需要确定性随机种子",
    "交互式点云与描述子查询",
);
