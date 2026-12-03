use std::collections::BTreeSet;

use super::{
    query::structure_role,
    scenario::{RCMG_STRUCTURE_SCENARIO_CATALOG, StructureScenario},
    types::StructureRole,
};

/// 复合场景目录问题。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureScenarioCatalogIssueKind {
    /// 场景被重复登记。
    DuplicateScenario,
    /// 场景没有必需职责。
    MissingRequiredRole,
    /// 场景引用了未知职责。
    UnknownRole,
    /// 同一场景重复引用职责。
    DuplicateRole,
    /// 场景没有职责组合规则。
    EmptyCompositionRule,
}

/// 一个复合场景目录问题。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureScenarioCatalogIssue {
    /// 问题类别。
    pub kind: StructureScenarioCatalogIssueKind,
    /// 发生问题的专业场景。
    pub scenario: StructureScenario,
    /// 关联职责；场景级问题为 `None`。
    pub role: Option<StructureRole>,
}

/// 验证场景组合完整且全部职责存在于统一职责目录。
pub fn validate_structure_scenario_catalog() -> Result<(), Vec<StructureScenarioCatalogIssue>> {
    let mut issues = Vec::new();
    let mut scenarios = BTreeSet::new();
    for descriptor in RCMG_STRUCTURE_SCENARIO_CATALOG {
        if !scenarios.insert(descriptor.scenario) {
            issues.push(StructureScenarioCatalogIssue {
                kind: StructureScenarioCatalogIssueKind::DuplicateScenario,
                scenario: descriptor.scenario,
                role: None,
            });
        }
        if descriptor.required_roles.is_empty() {
            issues.push(StructureScenarioCatalogIssue {
                kind: StructureScenarioCatalogIssueKind::MissingRequiredRole,
                scenario: descriptor.scenario,
                role: None,
            });
        }
        if descriptor.composition_rule.trim().is_empty() {
            issues.push(StructureScenarioCatalogIssue {
                kind: StructureScenarioCatalogIssueKind::EmptyCompositionRule,
                scenario: descriptor.scenario,
                role: None,
            });
        }
        let mut roles = BTreeSet::new();
        for role in descriptor
            .required_roles
            .iter()
            .chain(descriptor.optional_roles)
        {
            if !roles.insert(*role) {
                issues.push(StructureScenarioCatalogIssue {
                    kind: StructureScenarioCatalogIssueKind::DuplicateRole,
                    scenario: descriptor.scenario,
                    role: Some(*role),
                });
            }
            if structure_role(*role).is_none() {
                issues.push(StructureScenarioCatalogIssue {
                    kind: StructureScenarioCatalogIssueKind::UnknownRole,
                    scenario: descriptor.scenario,
                    role: Some(*role),
                });
            }
        }
    }
    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}
