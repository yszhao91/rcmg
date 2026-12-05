//! 原结构族的职责分组；成熟度与叶级目录合同保持原记录。
use super::*;

pub(super) const GRAPH_SPARSE_STORAGE: F = f!(
    "graph.sparse_storage",
    "稀疏图存储",
    D::GraphConnectivity,
    "rcmg-core",
    A::Workspace,
    U::Incremental,
    M::Planned,
    CORE_CATALOG,
    Registered,
    &[C::TopologyIncidence, C::DependencyOrdering],
    &[
        "CSR Graph",
        "CSC Graph",
        "Adjacency List",
        "Edge List",
        "Compressed DAG",
    ],
    "依赖图、拓扑图、装配图、任务图",
);

pub(super) const GRAPH_DYNAMIC_CONNECTIVITY: F = f!(
    "graph.dynamic_connectivity",
    "动态连通结构",
    D::GraphConnectivity,
    "rcmg-core",
    A::Workspace,
    U::Incremental,
    M::Planned,
    CORE_CATALOG,
    Registered,
    &[
        C::DynamicConnectivity,
        C::IncrementalInsert,
        C::IncrementalRemove,
        // 原回滚快照与离线边时间窗已在Core叶库登记，根合同须覆盖相同语义。
        C::VersionedAccess,
        C::TimeWindow,
    ],
    &[
        "Union-Find",
        "Rollback Union-Find",
        "Euler Tour Tree",
        "Link-Cut Tree",
        "Dynamic Forest",
    ],
    "约束岛、装配连通、撤销式拓扑事务",
);

pub(super) const GRAPH_DEPENDENCY: F = f!(
    "graph.dependency",
    "依赖与分解图",
    D::GraphConnectivity,
    "rcmg-core",
    A::Workspace,
    U::Versioned,
    M::Partial,
    CORE_CATALOG,
    Registered,
    &[C::DependencyOrdering, C::DynamicConnectivity],
    &[
        "Dependency DAG",
        "SCC Condensation",
        "Block-Cut Tree",
        "Elimination Graph",
    ],
    "特征重建、循环检测、增量失效传播",
);

pub(super) const GRAPH_REVISION_CACHE: F = f!(
    "graph.revision_cache",
    "Revision 依赖缓存",
    D::GraphConnectivity,
    "rcmg-core",
    A::Derived,
    U::Versioned,
    M::Partial,
    CORE_CATALOG,
    Registered,
    &[
        C::DependencyOrdering,
        C::RevisionInvalidation,
        C::VersionedAccess,
    ],
    &[
        "Revision Key",
        "Dependency DAG",
        "Invalidation Queue",
        "Budget Cache",
        "Snapshot Index",
    ],
    "特征重建、网格缓存、选择缓存、装配包围传播",
);

/// 原叶级 SegmentTreeSchedule 已实现；补齐缺失根归属，不提升原成熟度。
pub(super) const TIME_SEGMENT_TREE: F = f!(
    "time.segment_tree",
    "时间区间调度",
    D::SpatialTemporal,
    "rcmg-core",
    A::Derived,
    U::Incremental,
    M::Partial,
    CORE_CATALOG,
    Registered,
    &[C::IntervalStabbing, C::TimeWindow, C::IncrementalInsert],
    &["SegmentTreeSchedule"],
    "约束启停、机构事件、版本有效期、连续碰撞时间窗与离线回滚遍历",
);
