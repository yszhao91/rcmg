//! 基础结构族目录的架构审计。

use super::{LeafCatalogState, RCMG_STRUCTURE_CATALOG, StructureDomain};

/// 专业 CAD 数学底座必须覆盖的正交结构域。
///
/// 该门禁防止目录退化为空间树清单。空间查询只是其中一层，精确拓扑、稀疏数值、
/// 约束分解、装配产品结构、版本身份和外存结构同样属于不可缺失的基础能力。
pub const PROFESSIONAL_CAD_REQUIRED_STRUCTURE_DOMAINS: &[StructureDomain] = &[
    StructureDomain::CertifiedNumeric,
    StructureDomain::SpatialHierarchy,
    StructureDomain::SpatialNearest,
    StructureDomain::SpatialApproximateNearest,
    StructureDomain::SpatialRegion,
    StructureDomain::SpatialGrid,
    StructureDomain::SpatialInterval,
    StructureDomain::SpatialLocation,
    StructureDomain::SpatialVoxel,
    StructureDomain::SpatialTemporal,
    StructureDomain::ParametricIndex,
    StructureDomain::ProximitySubdivision,
    StructureDomain::Topology,
    StructureDomain::BooleanSet,
    StructureDomain::VolumetricField,
    StructureDomain::MeshConnectivity,
    StructureDomain::MultiResolution,
    StructureDomain::GraphConnectivity,
    StructureDomain::SparseNumeric,
    StructureDomain::ConstraintStructure,
    StructureDomain::AssemblyStructure,
    StructureDomain::PersistentStorage,
    StructureDomain::VersionedIdentity,
];

/// 必须独立建模的空间结构族，不能用 BVH 或 KD-tree 代替其查询语义。
pub const PROFESSIONAL_CAD_REQUIRED_SPATIAL_FAMILIES: &[&str] = &[
    "spatial.bounds_hierarchy",
    "spatial.nearest_metric",
    "spatial.approximate_nearest",
    "spatial.region_tree",
    "spatial.grid_hash",
    "spatial.interval_scan",
    "spatial.point_location",
    "spatial.voxel_field",
    "spatial.temporal",
    "spatial.space_partition",
    "spatial.ordering",
    "spatial.out_of_core",
    "parameter.curve",
    "parameter.surface",
];

/// 结构族目录问题类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FamilyCatalogIssueKind {
    /// 存在重复的稳定结构族 ID。
    DuplicateId,
    /// 稳定 ID 或显示名称为空。
    EmptyIdentity,
    /// 所有权 crate 名称不符合约定。
    InvalidOwner,
    /// 结构族没有声明能力。
    MissingCapabilities,
    /// 结构族没有代表性后端。
    MissingRepresentatives,
    /// 结构族没有声明 CAD 工作负载。
    MissingCadWorkloads,
    /// 已登记的叶级目录缺少路径。
    MissingRegisteredCatalog,
    /// 尚未建立的叶级目录意外提供了路径。
    UnexpectedRequiredCatalog,
    /// 专业 CAD 所需正交结构域没有任何结构族承载。
    MissingRequiredDomain,
    /// 具有独立查询语义的空间结构族缺失。
    MissingRequiredSpatialFamily,
}

/// 可供架构门禁和 CLI 展示的结构族目录问题。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyCatalogIssue {
    /// 发生问题的结构族或结构域稳定 ID。
    pub id: &'static str,
    /// 问题类别。
    pub kind: FamilyCatalogIssueKind,
}

/// 审计跨域结构族目录，不检查叶级后端实现成熟度。
pub fn validate_structure_family_catalog() -> Result<(), Vec<FamilyCatalogIssue>> {
    let mut issues = Vec::new();
    for (index, descriptor) in RCMG_STRUCTURE_CATALOG.iter().enumerate() {
        if descriptor.id.is_empty() || descriptor.display_name.is_empty() {
            issues.push(issue(descriptor.id, FamilyCatalogIssueKind::EmptyIdentity));
        }
        if !descriptor.owner_crate.starts_with("rcmg-") {
            issues.push(issue(descriptor.id, FamilyCatalogIssueKind::InvalidOwner));
        }
        if descriptor.capabilities.is_empty() {
            issues.push(issue(
                descriptor.id,
                FamilyCatalogIssueKind::MissingCapabilities,
            ));
        }
        if descriptor.representative_backends.is_empty() {
            issues.push(issue(
                descriptor.id,
                FamilyCatalogIssueKind::MissingRepresentatives,
            ));
        }
        if descriptor.cad_workloads.is_empty() {
            issues.push(issue(
                descriptor.id,
                FamilyCatalogIssueKind::MissingCadWorkloads,
            ));
        }
        if descriptor.leaf_catalog_state == LeafCatalogState::Registered
            && descriptor.leaf_catalog.is_none()
        {
            issues.push(issue(
                descriptor.id,
                FamilyCatalogIssueKind::MissingRegisteredCatalog,
            ));
        }
        if descriptor.leaf_catalog_state == LeafCatalogState::Required
            && descriptor.leaf_catalog.is_some()
        {
            issues.push(issue(
                descriptor.id,
                FamilyCatalogIssueKind::UnexpectedRequiredCatalog,
            ));
        }
        if RCMG_STRUCTURE_CATALOG[..index]
            .iter()
            .any(|previous| previous.id == descriptor.id)
        {
            issues.push(issue(descriptor.id, FamilyCatalogIssueKind::DuplicateId));
        }
    }
    for domain in PROFESSIONAL_CAD_REQUIRED_STRUCTURE_DOMAINS {
        if !RCMG_STRUCTURE_CATALOG
            .iter()
            .any(|descriptor| descriptor.domain == *domain)
        {
            issues.push(issue(
                structure_domain_id(*domain),
                FamilyCatalogIssueKind::MissingRequiredDomain,
            ));
        }
    }
    for family_id in PROFESSIONAL_CAD_REQUIRED_SPATIAL_FAMILIES {
        if !RCMG_STRUCTURE_CATALOG
            .iter()
            .any(|descriptor| descriptor.id == *family_id)
        {
            issues.push(issue(
                family_id,
                FamilyCatalogIssueKind::MissingRequiredSpatialFamily,
            ));
        }
    }
    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}

const fn issue(id: &'static str, kind: FamilyCatalogIssueKind) -> FamilyCatalogIssue {
    FamilyCatalogIssue { id, kind }
}

const fn structure_domain_id(domain: StructureDomain) -> &'static str {
    match domain {
        StructureDomain::CertifiedNumeric => "domain.certified_numeric",
        StructureDomain::SpatialHierarchy => "domain.spatial_hierarchy",
        StructureDomain::SpatialNearest => "domain.spatial_nearest",
        StructureDomain::SpatialApproximateNearest => "domain.spatial_approximate_nearest",
        StructureDomain::SpatialRegion => "domain.spatial_region",
        StructureDomain::SpatialGrid => "domain.spatial_grid",
        StructureDomain::SpatialInterval => "domain.spatial_interval",
        StructureDomain::SpatialLocation => "domain.spatial_location",
        StructureDomain::SpatialVoxel => "domain.spatial_voxel",
        StructureDomain::SpatialTemporal => "domain.spatial_temporal",
        StructureDomain::ParametricIndex => "domain.parametric_index",
        StructureDomain::ProximitySubdivision => "domain.proximity_subdivision",
        StructureDomain::Topology => "domain.topology",
        StructureDomain::BooleanSet => "domain.boolean_set",
        StructureDomain::VolumetricField => "domain.volumetric_field",
        StructureDomain::MeshConnectivity => "domain.mesh_connectivity",
        StructureDomain::MultiResolution => "domain.multi_resolution",
        StructureDomain::GraphConnectivity => "domain.graph_connectivity",
        StructureDomain::SparseNumeric => "domain.sparse_numeric",
        StructureDomain::ConstraintStructure => "domain.constraint_structure",
        StructureDomain::AssemblyStructure => "domain.assembly_structure",
        StructureDomain::PersistentStorage => "domain.persistent_storage",
        StructureDomain::VersionedIdentity => "domain.versioned_identity",
    }
}
