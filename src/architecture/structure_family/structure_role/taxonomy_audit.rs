//! 基础结构职责与专业场景的统一架构门禁。

use std::collections::BTreeSet;

use super::{
    audit::{StructureRoleCatalogIssue, validate_structure_role_catalog},
    entries::RCMG_STRUCTURE_ROLE_CATALOG,
    scenario::RCMG_STRUCTURE_SCENARIO_CATALOG,
    scenario_audit::{StructureScenarioCatalogIssue, validate_structure_scenario_catalog},
    types::StructureRole,
};

/// 统一结构体系中的目录问题。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructureTaxonomyCatalogIssue {
    /// 基础结构职责目录问题。
    Role(StructureRoleCatalogIssue),
    /// 专业场景目录问题。
    Scenario(StructureScenarioCatalogIssue),
    /// 已登记但没有任何专业场景引用的职责。
    UnreferencedRole(StructureRole),
}

/// 同时验证结构职责和专业场景，避免两份目录独立漂移。
pub fn validate_structure_taxonomy_catalogs() -> Result<(), Vec<StructureTaxonomyCatalogIssue>> {
    let mut issues = Vec::new();
    if let Err(role_issues) = validate_structure_role_catalog() {
        issues.extend(
            role_issues
                .into_iter()
                .map(StructureTaxonomyCatalogIssue::Role),
        );
    }
    if let Err(scenario_issues) = validate_structure_scenario_catalog() {
        issues.extend(
            scenario_issues
                .into_iter()
                .map(StructureTaxonomyCatalogIssue::Scenario),
        );
    }
    let referenced_roles = RCMG_STRUCTURE_SCENARIO_CATALOG
        .iter()
        .flat_map(|scenario| {
            scenario
                .required_roles
                .iter()
                .chain(scenario.optional_roles)
        })
        .copied()
        .collect::<BTreeSet<_>>();
    for descriptor in RCMG_STRUCTURE_ROLE_CATALOG {
        if !referenced_roles.contains(&descriptor.role) {
            issues.push(StructureTaxonomyCatalogIssue::UnreferencedRole(
                descriptor.role,
            ));
        }
    }
    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}
