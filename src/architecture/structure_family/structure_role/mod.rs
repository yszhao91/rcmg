//! 面向工作负载的基础结构职责目录。
//!
//! 这里描述“系统必须解决什么问题”，不记录具体后端的交付状态。后端成熟度仍由
//! 各所有权 crate 的叶级 catalog 维护，避免形成第二份实现事实来源。

mod audit;
mod entries;
mod query;
mod role_binding;
mod scenario;
mod scenario_audit;
mod scenario_delivery;
mod taxonomy_audit;
mod types;

pub use audit::{
    StructureRoleCatalogIssue, StructureRoleCatalogIssueKind, validate_structure_role_catalog,
};
pub use entries::RCMG_STRUCTURE_ROLE_CATALOG;
pub use query::{structure_role, structure_roles_in_domain, structure_roles_requiring};
pub use role_binding::{
    BoundStructureRoleDeliveryResolver, StructureFamilyDeliveryResolver,
    StructureRoleFamilyBinding, StructureRoleFamilyBindingIssue,
    StructureRoleFamilyBindingIssueKind, validate_structure_role_family_bindings,
};
pub use scenario::{
    RCMG_STRUCTURE_SCENARIO_CATALOG, StructureScenario, StructureScenarioDescriptor,
    structure_scenario,
};
pub use scenario_audit::{
    StructureScenarioCatalogIssue, StructureScenarioCatalogIssueKind,
    validate_structure_scenario_catalog,
};
pub use scenario_delivery::{
    StructureRoleDeliveryCounts, StructureRoleDeliveryResolver, StructureRoleScenarioBlockers,
    StructureScenarioDeliveryError, StructureScenarioDeliveryPolicy,
    StructureScenarioDeliveryReport, StructureScenarioPortfolioReport,
    StructureScenarioRoleDelivery, audit_structure_scenario_delivery,
    audit_structure_scenario_portfolio,
};
pub use taxonomy_audit::{StructureTaxonomyCatalogIssue, validate_structure_taxonomy_catalogs};
pub use types::{
    StructureProperty, StructureRole, StructureRoleDescriptor, StructureRoleDomain,
    StructureRoleTier,
};
