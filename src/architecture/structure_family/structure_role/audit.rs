use std::collections::BTreeSet;

use super::{
    entries::RCMG_STRUCTURE_ROLE_CATALOG,
    types::{StructureRole, StructureRoleDomain},
};

/// 职责目录的架构问题类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StructureRoleCatalogIssueKind {
    /// 同一职责被重复登记。
    DuplicateRole,
    /// 职责没有代表性结构。
    EmptyRepresentativeSet,
    /// 职责没有专业使用场景。
    EmptyUseCaseSet,
    /// 职责没有结构选择规则。
    EmptySelectionRule,
    /// 问题域没有任何职责覆盖。
    UncoveredDomain,
}

/// 职责目录的单个架构问题。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StructureRoleCatalogIssue {
    /// 问题类别。
    pub kind: StructureRoleCatalogIssueKind,
    /// 关联职责；问题域级错误为 `None`。
    pub role: Option<StructureRole>,
    /// 发生问题的职责域。
    pub domain: StructureRoleDomain,
}

/// 验证职责目录没有重复、空说明或被完全遗漏的问题域。
pub fn validate_structure_role_catalog() -> Result<(), Vec<StructureRoleCatalogIssue>> {
    let mut issues = Vec::new();
    let mut roles = BTreeSet::new();
    let mut domains = BTreeSet::new();

    for descriptor in RCMG_STRUCTURE_ROLE_CATALOG {
        domains.insert(descriptor.domain);
        if !roles.insert(descriptor.role) {
            issues.push(StructureRoleCatalogIssue {
                kind: StructureRoleCatalogIssueKind::DuplicateRole,
                role: Some(descriptor.role),
                domain: descriptor.domain,
            });
        }
        if descriptor.representative_structures.is_empty() {
            issues.push(StructureRoleCatalogIssue {
                kind: StructureRoleCatalogIssueKind::EmptyRepresentativeSet,
                role: Some(descriptor.role),
                domain: descriptor.domain,
            });
        }
        if descriptor.use_cases.is_empty() {
            issues.push(StructureRoleCatalogIssue {
                kind: StructureRoleCatalogIssueKind::EmptyUseCaseSet,
                role: Some(descriptor.role),
                domain: descriptor.domain,
            });
        }
        if descriptor.selection_rule.trim().is_empty() {
            issues.push(StructureRoleCatalogIssue {
                kind: StructureRoleCatalogIssueKind::EmptySelectionRule,
                role: Some(descriptor.role),
                domain: descriptor.domain,
            });
        }
    }

    for domain in StructureRoleDomain::ALL {
        if !domains.contains(&domain) {
            issues.push(StructureRoleCatalogIssue {
                kind: StructureRoleCatalogIssueKind::UncoveredDomain,
                role: None,
                domain,
            });
        }
    }

    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}
