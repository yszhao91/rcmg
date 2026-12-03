//! 核心图、身份、版本和持久存储结构的唯一叶级目录。

use crate::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, StructureCapability,
    StructureDimensionality, StructureUpdateModel,
};

/// `rcmg-core` 唯一结构目录身份。
pub const CORE_LEAF_STRUCTURE_CATALOG: LeafStructureCatalog = LeafStructureCatalog {
    id: "rcmg-core.structures",
    owner_crate: "rcmg-core",
    rust_path: "rcmg_core::structure_catalog",
};

/// 一个核心结构后端的机器可读描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoreStructureDescriptor {
    /// 稳定后端标识。
    pub id: &'static str,
    /// 根结构族标识。
    pub family_id: &'static str,
    /// 用户可读名称。
    pub display_name: &'static str,
    /// 实际交付成熟度。
    pub maturity: LeafBackendMaturity,
    /// 已实现类型；规划项为 `None`。
    pub implementation_type: Option<&'static str>,
    /// 主要更新模型。
    pub update_model: StructureUpdateModel,
    /// 通用能力端口。
    pub capabilities: &'static [StructureCapability],
    /// 典型工作负载和限制。
    pub workload_tags: &'static str,
}

impl LeafStructureBackend for CoreStructureDescriptor {
    fn id(&self) -> &'static str {
        self.id
    }
    fn family_id(&self) -> &'static str {
        self.family_id
    }
    fn display_name(&self) -> &'static str {
        self.display_name
    }
    fn maturity(&self) -> LeafBackendMaturity {
        self.maturity
    }
    fn implementation_type(&self) -> Option<&'static str> {
        self.implementation_type
    }
    fn update_model(&self) -> StructureUpdateModel {
        self.update_model
    }
    fn dimensionality(&self) -> StructureDimensionality {
        StructureDimensionality::Arbitrary
    }
    fn capability_count(&self) -> usize {
        self.capabilities.len()
    }
    fn capability(&self, index: usize) -> Option<StructureCapability> {
        self.capabilities.get(index).copied()
    }
    fn workload_tags(&self) -> &'static str {
        self.workload_tags
    }
}

macro_rules! d {
    (
        $id:expr,
        $family_id:expr,
        $display_name:expr,
        $maturity:expr,
        $implementation_type:expr,
        $update_model:expr,
        $capabilities:expr,
        $workload_tags:expr $(,)?
    ) => {
        CoreStructureDescriptor {
            id: $id,
            family_id: $family_id,
            display_name: $display_name,
            maturity: $maturity,
            implementation_type: $implementation_type,
            update_model: $update_model,
            capabilities: $capabilities,
            workload_tags: $workload_tags,
        }
    };
}
/// 已实现核心结构和必须显式追踪的规划结构。
pub const CORE_STRUCTURE_CATALOG: &[CoreStructureDescriptor] = &[
    d!(
        "graph.directed_dependency",
        "graph.dependency",
        "确定性有向依赖图",
        LeafBackendMaturity::Experimental,
        Some("rcmg_core::DirectedGraph"),
        StructureUpdateModel::Incremental,
        &[
            StructureCapability::DependencyOrdering,
            StructureCapability::DynamicConnectivity,
        ],
        "稳定拓扑排序和强连通分量；尚无删除、动态森林和压缩存储",
    ),
    d!(
        "graph.compressed_sparse",
        "graph.sparse_storage",
        "压缩稀疏图存储",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::ImmutableBuild,
        &[
            StructureCapability::TopologyIncidence,
            StructureCapability::DependencyOrdering,
        ],
        "CSR/CSC graph、压缩 DAG 和大图顺序遍历；RevisionDag使用有序映射，不是压缩稀疏存储",
    ),
    d!(
        "graph.dynamic_forest",
        "graph.dynamic_connectivity",
        "动态连通与森林",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::Incremental,
        &[
            StructureCapability::DynamicConnectivity,
            StructureCapability::IncrementalInsert,
            StructureCapability::IncrementalRemove,
        ],
        "rollback union-find、Euler tour tree、link-cut tree 和动态森林",
    ),
    d!(
        "graph.disjoint_set",
        "graph.dynamic_connectivity",
        "路径压缩并查集",
        LeafBackendMaturity::Experimental,
        Some("rcmg_core::DisjointSet"),
        StructureUpdateModel::Incremental,
        &[
            StructureCapability::DynamicConnectivity,
            StructureCapability::IncrementalInsert,
        ],
        "拓扑分量、约束岛、区域聚类和只增加关系的近常数摊销连通查询",
    ),
    d!(
        "graph.rollback_disjoint_set",
        "graph.dynamic_connectivity",
        "可回滚并查集",
        LeafBackendMaturity::Experimental,
        Some("rcmg_core::RollbackDisjointSet"),
        StructureUpdateModel::Transactional,
        &[
            StructureCapability::DynamicConnectivity,
            StructureCapability::IncrementalInsert,
            StructureCapability::VersionedAccess,
        ],
        "布尔试探事务、区域构造回退、求解器分支和离线动态连通遍历",
    ),
    d!(
        "graph.offline_dynamic_connectivity",
        "graph.dynamic_connectivity",
        "离线动态连通求解",
        LeafBackendMaturity::Experimental,
        Some("rcmg_core::solve_offline_dynamic_connectivity"),
        StructureUpdateModel::ImmutableBuild,
        &[
            StructureCapability::DynamicConnectivity,
            StructureCapability::IncrementalInsert,
            StructureCapability::IncrementalRemove,
            StructureCapability::TimeWindow,
        ],
        "边有效时间区间、时间段树、回滚并查集和确定性批量连通查询",
    ),
    d!(
        "time.segment_tree_schedule",
        "time.segment_tree",
        "时间段树调度",
        LeafBackendMaturity::Experimental,
        Some("rcmg_core::SegmentTreeSchedule"),
        StructureUpdateModel::Incremental,
        &[
            StructureCapability::IntervalStabbing,
            StructureCapability::TimeWindow,
            StructureCapability::IncrementalInsert,
        ],
        "约束启停、机构事件、版本有效期、连续碰撞时间窗和可回滚离线遍历",
    ),
    d!(
        "graph.revision_dag",
        "graph.revision_cache",
        "版本修订DAG",
        LeafBackendMaturity::Experimental,
        Some("rcmg_core::RevisionDag"),
        StructureUpdateModel::Versioned,
        &[
            StructureCapability::DependencyOrdering,
            StructureCapability::VersionedAccess,
        ],
        "有序映射保存不可变revision、分支、合并、父子查询和乐观编辑；派生缓存与精确失效由独立后端负责",
    ),
    d!(
        "graph.revision_derived_cache",
        "graph.revision_cache",
        "修订依赖派生缓存",
        LeafBackendMaturity::Experimental,
        Some("rcmg_core::RevisionDerivedCache"),
        StructureUpdateModel::Versioned,
        &[
            StructureCapability::RevisionInvalidation,
            StructureCapability::VersionedAccess,
        ],
        "按revision和依赖键保存派生结果、精确失效、预算淘汰与候选晋升；不提供图拓扑排序",
    ),
    d!(
        "identity.generational_arena",
        "identity.stable_handle",
        "代际稳定句柄表",
        LeafBackendMaturity::Experimental,
        Some("rcmg_core::GenerationalArena"),
        StructureUpdateModel::Incremental,
        &[
            StructureCapability::StableIdentity,
            StructureCapability::IncrementalInsert,
            StructureCapability::IncrementalRemove,
        ],
        "局部代际身份、文档作用域隔离、拓扑引用、槽永久退役和悬空引用检测",
    ),
    d!(
        "identity.versioned_snapshot",
        "identity.versioned_snapshot",
        "版本化不可变快照",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::Versioned,
        &[
            StructureCapability::StableIdentity,
            StructureCapability::VersionedAccess,
            StructureCapability::DependencyOrdering,
        ],
        "Arc 结构共享、撤销重做定位、分支配置、合并父和协作快照基线",
    ),
    d!(
        "storage.paged_spatial",
        "storage.paged_spatial",
        "外存空间分页",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::Versioned,
        &[
            StructureCapability::OutOfCoreAccess,
            StructureCapability::BoundsRange,
            StructureCapability::VersionedAccess,
        ],
        "B+Tree、空间填充曲线页、内存映射页表和按需加载",
    ),
    d!(
        "storage.log_structured",
        "storage.log_structured",
        "日志结构版本存储",
        LeafBackendMaturity::Planned,
        None,
        StructureUpdateModel::Versioned,
        &[
            StructureCapability::OutOfCoreAccess,
            StructureCapability::VersionedAccess,
        ],
        "追加段、快照清单、增量保存和协同事务",
    ),
];
