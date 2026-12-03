//! RCMG 模块边界与能力所有权契约。
//!
//! 此模块是源码、文档和架构门禁共同使用的唯一事实来源。新增能力必须先登记唯一
//! owner；领域 crate 只能组合能力，不得复制通用算法实现。

mod boundary;
mod capability;
mod implementation_surface;
#[cfg(feature = "algorithm")]
mod integrated_structure_audit;
mod structure_family;

pub use boundary::{CRATE_BOUNDARIES, CrateBoundary, Layer, crate_boundary, dependency_allowed};
pub use capability::{
    ArchitectureRegistryError, CAPABILITY_BOUNDARIES, Capability, CapabilityBoundary,
    capabilities_owned_by, capability_boundary, capability_owner, validate_architecture_registry,
};
pub use implementation_surface::{
    IMPLEMENTATION_SURFACE_BOUNDARIES, ImplementationSurfaceBoundary,
    ImplementationSurfaceRegistryError, implementation_surface_owner,
    validate_implementation_surface_registry,
};
#[cfg(feature = "algorithm")]
pub use integrated_structure_audit::{
    RcmgStructureCatalogIssue, RcmgStructureDeliveryReport, rcmg_structure_delivery_report,
    validate_rcmg_structure_catalogs,
};
pub use structure_family::{
    BoundStructureRoleDeliveryResolver, FamilyCatalogIssue, FamilyCatalogIssueKind,
    LeafBackendMaturity, LeafCatalogState, LeafStructureBackend, LeafStructureCatalog,
    LeafStructureCatalogIssue, LeafStructureCatalogIssueKind, LeafStructureCatalogSummary,
    RCMG_STRUCTURE_CATALOG, RCMG_STRUCTURE_ROLE_CATALOG, RCMG_STRUCTURE_SCENARIO_CATALOG,
    RCMG_STRUCTURE_WORKLOAD_PROFILES, StructureAuthority, StructureBackendAssessment,
    StructureBackendCandidate, StructureBackendDelivery, StructureBackendState,
    StructureCapability, StructureCatalogSummary, StructureCorrectnessClass,
    StructureDimensionality, StructureDomain, StructureFamilyDeliveryResolver,
    StructureFamilyDescriptor, StructureMaturity, StructureMutationPattern, StructurePlanStage,
    StructurePolicyDecision, StructureProperty, StructureQueryShape, StructureRequirement,
    StructureRole, StructureRoleCatalogIssue, StructureRoleCatalogIssueKind,
    StructureRoleDeliveryCounts, StructureRoleDeliveryResolver, StructureRoleDescriptor,
    StructureRoleDomain, StructureRoleFamilyBinding, StructureRoleFamilyBindingIssue,
    StructureRoleFamilyBindingIssueKind, StructureRoleScenarioBlockers, StructureRoleTier,
    StructureScenario, StructureScenarioCatalogIssue, StructureScenarioCatalogIssueKind,
    StructureScenarioDeliveryError, StructureScenarioDeliveryPolicy,
    StructureScenarioDeliveryReport, StructureScenarioDescriptor, StructureScenarioPortfolioReport,
    StructureScenarioRoleDelivery, StructureSelectionContext, StructureSelectionError,
    StructureSelectionPlan, StructureSelectionPolicy, StructureSelectionResult,
    StructureTaxonomyCatalogIssue, StructureUpdateModel, StructureWorkloadAuditIssue,
    StructureWorkloadProfile, audit_structure_scenario_delivery,
    audit_structure_scenario_portfolio, audit_structure_workload_profiles, families_owned_by,
    select_structure_backend, select_structure_plan, structure_catalog_summary,
    structure_families_by_capability, structure_families_matching, structure_family,
    structure_role, structure_roles_in_domain, structure_roles_requiring, structure_scenario,
    structure_workload_profile, structure_workloads_requiring, summarize_leaf_structure_catalog,
    validate_leaf_structure_catalog, validate_structure_family_catalog,
    validate_structure_role_catalog, validate_structure_role_family_bindings,
    validate_structure_scenario_catalog, validate_structure_taxonomy_catalogs,
};
