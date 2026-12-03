//! 结构工作负载画像的静态一致性审计。

use std::collections::BTreeSet;

use super::query::structure_family;
use super::workload_entries::RCMG_STRUCTURE_WORKLOAD_PROFILES;

/// 工作负载画像目录问题。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StructureWorkloadAuditIssue {
    /// 画像稳定标识重复。
    DuplicateProfileId(&'static str),
    /// 画像没有登记根结构族。
    MissingRequiredFamily(&'static str),
    /// 画像没有首选后端。
    MissingPreferredBackend(&'static str),
    /// 同一画像重复登记后端。
    DuplicateBackend {
        /// 画像稳定标识。
        profile_id: &'static str,
        /// 重复的后端标识。
        backend_id: &'static str,
    },
    /// 必需结构族标识重复。
    DuplicateRequiredFamily {
        /// 画像稳定标识。
        profile_id: &'static str,
        /// 重复的结构族标识。
        family_id: &'static str,
    },
    /// 画像引用了根目录不存在的结构族。
    UnknownRequiredFamily {
        /// 画像稳定标识。
        profile_id: &'static str,
        /// 未登记的结构族。
        family_id: &'static str,
    },
    /// 候选引用了根目录不存在的所属族。
    UnknownCandidateFamily {
        /// 画像稳定标识。
        profile_id: &'static str,
        /// 候选后端标识。
        backend_id: &'static str,
        /// 未登记的结构族。
        family_id: &'static str,
    },
    /// 候选所属族不在画像需求中。
    CandidateOutsideRequirements {
        /// 画像稳定标识。
        profile_id: &'static str,
        /// 候选后端标识。
        backend_id: &'static str,
        /// 候选所属族。
        family_id: &'static str,
    },
    /// 必需结构族没有任何优先或回退候选。
    MissingFamilyCandidate {
        /// 画像稳定标识。
        profile_id: &'static str,
        /// 缺少候选的结构族。
        family_id: &'static str,
    },
}

/// 审计全部画像自身的稳定性与完整性。
#[must_use]
pub fn audit_structure_workload_profiles() -> Vec<StructureWorkloadAuditIssue> {
    let mut issues = Vec::new();
    let mut profile_ids = BTreeSet::new();
    for profile in RCMG_STRUCTURE_WORKLOAD_PROFILES {
        if !profile_ids.insert(profile.id) {
            issues.push(StructureWorkloadAuditIssue::DuplicateProfileId(profile.id));
        }
        if profile.required_family_ids.is_empty() {
            issues.push(StructureWorkloadAuditIssue::MissingRequiredFamily(
                profile.id,
            ));
        }
        if profile.preferred_backends.is_empty() {
            issues.push(StructureWorkloadAuditIssue::MissingPreferredBackend(
                profile.id,
            ));
        }

        let mut families = BTreeSet::new();
        for &family_id in profile.required_family_ids {
            if !families.insert(family_id) {
                issues.push(StructureWorkloadAuditIssue::DuplicateRequiredFamily {
                    profile_id: profile.id,
                    family_id,
                });
            }
            if structure_family(family_id).is_none() {
                issues.push(StructureWorkloadAuditIssue::UnknownRequiredFamily {
                    profile_id: profile.id,
                    family_id,
                });
            }
        }
        let mut backend_ids = BTreeSet::new();
        for backend in profile.backend_candidates() {
            if !backend_ids.insert(backend.backend_id) {
                issues.push(StructureWorkloadAuditIssue::DuplicateBackend {
                    profile_id: profile.id,
                    backend_id: backend.backend_id,
                });
            }
            if structure_family(backend.family_id).is_none() {
                issues.push(StructureWorkloadAuditIssue::UnknownCandidateFamily {
                    profile_id: profile.id,
                    backend_id: backend.backend_id,
                    family_id: backend.family_id,
                });
            } else if !profile.requires_family(backend.family_id) {
                issues.push(StructureWorkloadAuditIssue::CandidateOutsideRequirements {
                    profile_id: profile.id,
                    backend_id: backend.backend_id,
                    family_id: backend.family_id,
                });
            }
        }
        for &family_id in profile.required_family_ids {
            if !profile
                .backend_candidates()
                .any(|backend| backend.family_id == family_id)
            {
                issues.push(StructureWorkloadAuditIssue::MissingFamilyCandidate {
                    profile_id: profile.id,
                    family_id,
                });
            }
        }
    }
    issues
}
