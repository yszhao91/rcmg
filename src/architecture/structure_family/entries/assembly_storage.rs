//! 原结构族的职责分组；成熟度与叶级目录合同保持原记录。
use super::*;

pub(super) const ASSEMBLY_OCCURRENCE_GRAPH: F = f!(
    "assembly.occurrence_graph",
    "装配 Occurrence 图",
    D::AssemblyStructure,
    "rcmg-cad",
    A::Authoritative,
    U::Versioned,
    M::Partial,
    CAD_CATALOG,
    Registered,
    &[
        C::BoundsRange,
        C::DependencyOrdering,
        C::RevisionInvalidation,
        C::StableIdentity,
        C::VersionedAccess,
    ],
    &[
        "Occurrence DAG",
        "Instance Table",
        "Pose Hierarchy",
        "Configuration Graph",
        "BOM Index",
    ],
    "大型装配、零件复用、配置变体、BOM、轻量化",
);

pub(super) const STORAGE_PAGED_SPATIAL: F = f!(
    "storage.paged_spatial",
    "外存空间分页",
    D::PersistentStorage,
    "rcmg-core",
    A::Derived,
    U::Versioned,
    M::Planned,
    CORE_CATALOG,
    Registered,
    &[C::OutOfCoreAccess, C::BoundsRange, C::VersionedAccess],
    &[
        "B+Tree",
        "Morton Page Index",
        "Hilbert Page Index",
        "Chunk Tree",
        "Memory-Mapped Page Table",
    ],
    "超大装配、BIM、按需加载、远程模型",
);

pub(super) const STORAGE_LOG_STRUCTURED: F = f!(
    "storage.log_structured",
    "日志结构持久化",
    D::PersistentStorage,
    "rcmg-core",
    A::Authoritative,
    U::Versioned,
    M::Planned,
    CORE_CATALOG,
    Registered,
    &[C::OutOfCoreAccess, C::VersionedAccess],
    &[
        "LSM Adapter",
        "Append-Only Segment",
        "Versioned Page Map",
        "Snapshot Manifest",
    ],
    "事务、撤销重做、协同编辑、增量保存",
);

pub(super) const IDENTITY_STABLE_HANDLE: F = f!(
    "identity.stable_handle",
    "稳定句柄与代际存储",
    D::VersionedIdentity,
    "rcmg-core",
    A::Authoritative,
    U::Versioned,
    M::Planned,
    CORE_CATALOG,
    Registered,
    &[
        C::StableIdentity,
        C::IncrementalInsert,
        C::IncrementalRemove,
    ],
    &[
        "Generational Arena",
        "Slot Map",
        "Stable Handle Table",
        "Tombstone Map",
    ],
    "文档引用、拓扑身份、选择与历史引用",
);

pub(super) const IDENTITY_VERSIONED_SNAPSHOT: F = f!(
    "identity.versioned_snapshot",
    "版本化快照结构",
    D::VersionedIdentity,
    "rcmg-core",
    A::Authoritative,
    U::Versioned,
    M::Planned,
    CORE_CATALOG,
    Registered,
    &[C::StableIdentity, C::VersionedAccess, C::DependencyOrdering],
    &[
        "Copy-on-Write DAG",
        "Persistent Vector",
        "Versioned Snapshot",
        "Delta Chain",
    ],
    "参数方案、撤销重做、分支配置、协作",
);
