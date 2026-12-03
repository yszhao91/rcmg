//! 无状态、确定性的结构后端选择引擎。

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use super::super::workload_entries::structure_workload_profile;
use super::super::workload_profile::{
    StructureBackendCandidate, StructureMutationPattern, StructureWorkloadProfile,
};
use super::{
    StructureBackendAssessment, StructureBackendDelivery, StructureBackendState,
    StructurePlanStage, StructurePolicyDecision, StructureSelectionContext,
    StructureSelectionError, StructureSelectionPlan, StructureSelectionPolicy,
    StructureSelectionResult,
};

/// 为工作负载的每个必需结构族选择独立后端并形成组合计划。
pub fn select_structure_plan(
    workload_id: &str,
    context: &StructureSelectionContext,
    backend_states: &[StructureBackendState],
    policies: &[&dyn StructureSelectionPolicy],
) -> Result<StructureSelectionPlan, StructureSelectionError> {
    let profile = structure_workload_profile(workload_id)
        .ok_or_else(|| StructureSelectionError::UnknownWorkload(workload_id.to_owned()))?;
    let states = backend_states
        .iter()
        .map(|state| (state.backend_id, state))
        .collect::<BTreeMap<_, _>>();
    let preferred_ids = profile
        .preferred_backends
        .iter()
        .map(|candidate| candidate.backend_id)
        .collect::<BTreeSet<_>>();
    let mut complete = true;
    let mut stages = Vec::with_capacity(profile.required_family_ids.len());

    for &family_id in profile.required_family_ids {
        let mut assessments = profile
            .backend_candidates()
            .filter(|candidate| candidate.family_id == family_id)
            .map(|candidate| {
                assess_backend(
                    profile,
                    candidate,
                    states.get(candidate.backend_id).copied(),
                    context,
                    policies,
                    preferred_ids.contains(candidate.backend_id),
                )
            })
            .collect::<Vec<_>>();
        assessments.sort_by(compare_assessments);
        let selected_backend_id = assessments
            .iter()
            .find(|assessment| assessment.score.is_some())
            .map(|assessment| assessment.backend_id);
        complete &= selected_backend_id.is_some();
        stages.push(StructurePlanStage {
            family_id,
            selected_backend_id,
            assessments,
        });
    }
    Ok(StructureSelectionPlan {
        workload_id: profile.id,
        complete,
        stages,
    })
}

/// 根据画像、后端事实和可插拔策略选择数据结构。
pub fn select_structure_backend(
    workload_id: &str,
    context: &StructureSelectionContext,
    backend_states: &[StructureBackendState],
    policies: &[&dyn StructureSelectionPolicy],
) -> Result<StructureSelectionResult, StructureSelectionError> {
    let profile = structure_workload_profile(workload_id)
        .ok_or_else(|| StructureSelectionError::UnknownWorkload(workload_id.to_owned()))?;
    let states = backend_states
        .iter()
        .map(|state| (state.backend_id, state))
        .collect::<BTreeMap<_, _>>();
    let preferred_ids = profile
        .preferred_backends
        .iter()
        .map(|candidate| candidate.backend_id)
        .collect::<BTreeSet<_>>();
    let mut seen = BTreeSet::new();
    let mut assessments = Vec::new();

    for candidate in profile.backend_candidates() {
        if !seen.insert(candidate.backend_id) {
            continue;
        }
        assessments.push(assess_backend(
            profile,
            candidate,
            states.get(candidate.backend_id).copied(),
            context,
            policies,
            preferred_ids.contains(candidate.backend_id),
        ));
    }
    assessments.sort_by(compare_assessments);

    let Some(selected_backend_id) = assessments
        .iter()
        .find(|assessment| assessment.score.is_some())
        .map(|assessment| assessment.backend_id)
    else {
        return Err(StructureSelectionError::NoCompatibleBackend {
            workload_id: workload_id.to_owned(),
            assessments,
        });
    };

    Ok(StructureSelectionResult {
        workload_id: profile.id,
        selected_backend_id,
        assessments,
    })
}

fn assess_backend(
    profile: &StructureWorkloadProfile,
    candidate: &StructureBackendCandidate,
    state: Option<&StructureBackendState>,
    context: &StructureSelectionContext,
    policies: &[&dyn StructureSelectionPolicy],
    preferred: bool,
) -> StructureBackendAssessment {
    let mut reasons = Vec::new();
    let Some(state) = state else {
        reasons.push("后端没有提交运行时能力事实".to_owned());
        return rejected(candidate, preferred, reasons);
    };
    if matches!(
        state.delivery,
        StructureBackendDelivery::Planned | StructureBackendDelivery::Unavailable
    ) {
        reasons.push(format!("后端交付状态为 {:?}", state.delivery));
        return rejected(candidate, preferred, reasons);
    }
    if !supports_mutation(state.mutation_models, profile.mutation) {
        reasons.push("更新模型不满足工作负载要求".to_owned());
        return rejected(candidate, preferred, reasons);
    }
    if !state.correctness_classes.contains(&profile.correctness) {
        reasons.push("正确性等级不满足工作负载要求".to_owned());
        return rejected(candidate, preferred, reasons);
    }
    if context.out_of_core_required && !state.supports_out_of_core {
        reasons.push("工作负载要求外存分页能力".to_owned());
        return rejected(candidate, preferred, reasons);
    }
    if context.deterministic_required && !state.deterministic {
        reasons.push("工作负载要求确定性执行".to_owned());
        return rejected(candidate, preferred, reasons);
    }
    if let (Some(required), Some(maximum)) = (context.dimensionality, state.maximum_dimension)
        && required > maximum
    {
        reasons.push(format!("问题维数 {required} 超过后端上限 {maximum}"));
        return rejected(candidate, preferred, reasons);
    }

    let mut score = state.baseline_score + if preferred { 1_000 } else { 500 };
    if state.delivery == StructureBackendDelivery::Experimental {
        score -= 200;
        reasons.push("实验后端成熟度扣分 -200".to_owned());
    }
    if context.parallelism > 1 && state.parallel {
        score += 25;
        reasons.push("可利用并行资源加分 +25".to_owned());
    }
    for policy in policies {
        match policy.evaluate(profile, candidate, state, context) {
            StructurePolicyDecision::Accept {
                score_delta,
                reason,
            } => {
                score += score_delta;
                reasons.push(reason);
            }
            StructurePolicyDecision::Reject { reason } => {
                reasons.push(reason);
                return rejected(candidate, preferred, reasons);
            }
        }
    }
    reasons.push(candidate.strength.to_owned());
    StructureBackendAssessment {
        backend_id: candidate.backend_id,
        preferred,
        score: Some(score),
        reasons,
    }
}

fn supports_mutation(
    supported: &[StructureMutationPattern],
    required: StructureMutationPattern,
) -> bool {
    supported.iter().copied().any(|model| match required {
        StructureMutationPattern::Static => !matches!(model, StructureMutationPattern::OutOfCore),
        StructureMutationPattern::RefitOrRebuild => matches!(
            model,
            StructureMutationPattern::RefitOrRebuild | StructureMutationPattern::FullyDynamic
        ),
        _ => model == required,
    })
}

fn rejected(
    candidate: &StructureBackendCandidate,
    preferred: bool,
    reasons: Vec<String>,
) -> StructureBackendAssessment {
    StructureBackendAssessment {
        backend_id: candidate.backend_id,
        preferred,
        score: None,
        reasons,
    }
}

fn compare_assessments(
    left: &StructureBackendAssessment,
    right: &StructureBackendAssessment,
) -> Ordering {
    right
        .score
        .cmp(&left.score)
        .then_with(|| left.backend_id.cmp(right.backend_id))
}
