//! 跨域基础结构族目录。
//!
//! 本目录只管理结构族、能力和唯一所有权。具体后端、成熟度和基准数据由所有权
//! crate 的叶级 catalog 管理，避免在架构层复制第二份实现状态。

mod audit;
mod entries;
mod leaf_catalog;
mod query;
mod structure_role;
mod types;

pub use audit::{FamilyCatalogIssue, FamilyCatalogIssueKind, validate_structure_family_catalog};
pub use entries::RCMG_STRUCTURE_CATALOG;
pub use leaf_catalog::{
    LeafBackendMaturity, LeafStructureBackend, LeafStructureCatalog, LeafStructureCatalogIssue,
    LeafStructureCatalogIssueKind, LeafStructureCatalogSummary, StructureDimensionality,
    summarize_leaf_structure_catalog, validate_leaf_structure_catalog,
};
pub use query::{
    StructureCatalogSummary, StructureRequirement, families_owned_by, structure_catalog_summary,
    structure_families_by_capability, structure_families_matching, structure_family,
};
pub use structure_role::{
    BoundStructureRoleDeliveryResolver, RCMG_STRUCTURE_ROLE_CATALOG,
    RCMG_STRUCTURE_SCENARIO_CATALOG, StructureFamilyDeliveryResolver, StructureProperty,
    StructureRole, StructureRoleCatalogIssue, StructureRoleCatalogIssueKind,
    StructureRoleDeliveryCounts, StructureRoleDeliveryResolver, StructureRoleDescriptor,
    StructureRoleDomain, StructureRoleFamilyBinding, StructureRoleFamilyBindingIssue,
    StructureRoleFamilyBindingIssueKind, StructureRoleScenarioBlockers, StructureRoleTier,
    StructureScenario, StructureScenarioCatalogIssue, StructureScenarioCatalogIssueKind,
    StructureScenarioDeliveryError, StructureScenarioDeliveryPolicy,
    StructureScenarioDeliveryReport, StructureScenarioDescriptor, StructureScenarioPortfolioReport,
    StructureScenarioRoleDelivery, StructureTaxonomyCatalogIssue,
    audit_structure_scenario_delivery, audit_structure_scenario_portfolio, structure_role,
    structure_roles_in_domain, structure_roles_requiring, structure_scenario,
    validate_structure_role_catalog, validate_structure_role_family_bindings,
    validate_structure_scenario_catalog, validate_structure_taxonomy_catalogs,
};
pub use types::{
    LeafCatalogState, StructureAuthority, StructureCapability, StructureDomain,
    StructureFamilyDescriptor, StructureMaturity, StructureUpdateModel,
};
mod workload_audit;
mod workload_candidates;
mod workload_entries;
mod workload_profile;
mod workload_selection;

pub use workload_audit::{StructureWorkloadAuditIssue, audit_structure_workload_profiles};
pub use workload_entries::{
    RCMG_STRUCTURE_WORKLOAD_PROFILES, structure_workload_profile, structure_workloads_requiring,
};
pub use workload_profile::{
    StructureBackendCandidate, StructureCorrectnessClass, StructureMutationPattern,
    StructureQueryShape, StructureWorkloadProfile,
};
pub use workload_selection::{
    StructureBackendAssessment, StructureBackendDelivery, StructureBackendState,
    StructurePlanStage, StructurePolicyDecision, StructureSelectionContext,
    StructureSelectionError, StructureSelectionPlan, StructureSelectionPolicy,
    StructureSelectionResult, select_structure_backend, select_structure_plan,
};
