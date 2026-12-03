use std::collections::HashSet;

use super::{
    LandscapeRoutingPolicy, PROFESSIONAL_USE_CASES, REQUIRED_STRUCTURE_FAMILIES,
    StructureCapability, route_use_case,
};

/// 结构全景治理问题。问题存在时，不应宣称 RCMG 对应能力已经完整。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LandscapeAuditIssue {
    DuplicateFamilyKey(&'static str),
    DuplicateUseCaseKey(&'static str),
    FamilyWithoutAlgorithm(&'static str),
    FamilyWithoutCapability(&'static str),
    FamilyWithoutUpdateModel(&'static str),
    FamilyWithoutResidencyModel(&'static str),
    UseCaseWithoutRequiredCapability(&'static str),
    MissingRequiredProvider {
        use_case: &'static str,
        capability: StructureCapability,
    },
}

/// 审计结构家族目录、专业场景目录以及两者之间的能力闭包。
pub fn audit_structure_landscape() -> Vec<LandscapeAuditIssue> {
    let mut issues = Vec::new();
    audit_family_catalog(&mut issues);
    audit_use_case_catalog(&mut issues);
    audit_required_capability_routes(&mut issues);
    issues
}

pub fn structure_landscape_is_complete() -> bool {
    audit_structure_landscape().is_empty()
}

fn audit_family_catalog(issues: &mut Vec<LandscapeAuditIssue>) {
    let mut keys = HashSet::new();
    for family in REQUIRED_STRUCTURE_FAMILIES {
        if !keys.insert(family.key) {
            issues.push(LandscapeAuditIssue::DuplicateFamilyKey(family.key));
        }
        if family.representative_algorithms.is_empty() {
            issues.push(LandscapeAuditIssue::FamilyWithoutAlgorithm(family.key));
        }
        if family.capabilities.is_empty() {
            issues.push(LandscapeAuditIssue::FamilyWithoutCapability(family.key));
        }
        if family.update_models.is_empty() {
            issues.push(LandscapeAuditIssue::FamilyWithoutUpdateModel(family.key));
        }
        if family.residency_models.is_empty() {
            issues.push(LandscapeAuditIssue::FamilyWithoutResidencyModel(family.key));
        }
    }
}

fn audit_use_case_catalog(issues: &mut Vec<LandscapeAuditIssue>) {
    let mut keys = HashSet::new();
    for use_case in PROFESSIONAL_USE_CASES {
        if !keys.insert(use_case.key) {
            issues.push(LandscapeAuditIssue::DuplicateUseCaseKey(use_case.key));
        }
        if use_case.required.is_empty() {
            issues.push(LandscapeAuditIssue::UseCaseWithoutRequiredCapability(
                use_case.key,
            ));
        }
    }
}

fn audit_required_capability_routes(issues: &mut Vec<LandscapeAuditIssue>) {
    for use_case in PROFESSIONAL_USE_CASES {
        let plan = route_use_case(use_case, LandscapeRoutingPolicy::unrestricted());
        issues.extend(plan.unresolved_required().map(|capability| {
            LandscapeAuditIssue::MissingRequiredProvider {
                use_case: use_case.key,
                capability,
            }
        }));
    }
}
