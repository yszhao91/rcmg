//! CAD 约束子集到 RCMG 冲突隔离算法的领域适配。

use alloc::vec::Vec;

use rcmg_constraints::{
    ConflictIsolationError, ConflictIsolationOptions, ConflictIsolationStatus,
    ConstraintSubsetFeasibility, MinimumConflictIsolationStatus,
    isolate_minimum_cardinality_conflict, isolate_subset_minimal_conflict,
};

use super::{ConstraintError, ConstraintGraph, ConstraintSolver};
use super::diagnostics::{
    ConflictAnalysisObjective, ConflictAnalysisOptions, ConstraintConflictAnalysis,
    ConstraintConflictStatus, RegionConflictDiagnostic,
};

struct Isolation {
    status: ConstraintConflictStatus,
    conflict: Vec<usize>,
    removed: Vec<usize>,
    indeterminate: Vec<usize>,
    evaluations: usize,
    minimality_proven: bool,
    cardinality_proven: bool,
}

pub(super) fn analyze(
    solver: &ConstraintSolver,
    options: ConflictAnalysisOptions,
) -> Result<ConstraintConflictAnalysis, ConstraintError> {
    validate(options)?;
    let limits = ConflictIsolationOptions {
        maximum_constraints: options.maximum_constraints_per_region,
        maximum_evaluations: options.maximum_evaluations_per_region,
    };
    let graph = ConstraintGraph::build(solver.entities.len(), &solver.constraints);
    let mut regions = Vec::new();
    for region in graph.regions() {
        if region.constraint_indices.is_empty() { continue }
        let isolated = isolate_region(
            solver, &region.constraint_indices, options, limits,
        )?;
        regions.push(RegionConflictDiagnostic {
            region_id: region.id,
            objective: options.objective,
            status: isolated.status,
            conflict_indices: global(&isolated.conflict, &region.constraint_indices),
            removed_indices: global(&isolated.removed, &region.constraint_indices),
            indeterminate_indices: global(&isolated.indeterminate, &region.constraint_indices),
            evaluations: isolated.evaluations,
            minimality_proven: isolated.minimality_proven,
            cardinality_proven: isolated.cardinality_proven,
        });
    }
    let evaluations = regions.iter().map(|region| region.evaluations).sum();
    let complete = regions.iter().all(|region| region.minimality_proven
        && (options.objective != ConflictAnalysisObjective::MinimumCardinality
            || region.cardinality_proven));
    Ok(ConstraintConflictAnalysis {
        objective: options.objective, regions, evaluations, complete,
    })
}

fn isolate_region(
    solver: &ConstraintSolver,
    global_indices: &[usize],
    options: ConflictAnalysisOptions,
    limits: ConflictIsolationOptions,
) -> Result<Isolation, ConstraintError> {
    let mut evaluation_error = None;
    let mut evaluate = |local: &[usize]| {
        if evaluation_error.is_some() {
            return ConstraintSubsetFeasibility::Indeterminate;
        }
        let indices = global(local, global_indices);
        match consistent(solver, &indices, options.tolerance) {
            Ok(true) => ConstraintSubsetFeasibility::Feasible,
            Ok(false) => ConstraintSubsetFeasibility::Infeasible,
            Err(error) => {
                evaluation_error = Some(error);
                ConstraintSubsetFeasibility::Indeterminate
            }
        }
    };
    let result = match options.objective {
        ConflictAnalysisObjective::SubsetMinimal => {
            let report = isolate_subset_minimal_conflict(
                global_indices.len(), limits, &mut evaluate,
            ).map_err(conflict_error)?;
            Isolation {
                status: subset_status(report.status),
                conflict: report.conflict_indices,
                removed: report.removed_indices,
                indeterminate: report.indeterminate_indices,
                evaluations: report.evaluations,
                minimality_proven: report.minimality_proven,
                cardinality_proven: false,
            }
        }
        ConflictAnalysisObjective::MinimumCardinality => {
            let report = isolate_minimum_cardinality_conflict(
                global_indices.len(), limits, &mut evaluate,
            ).map_err(conflict_error)?;
            let removed = (0..global_indices.len())
                .filter(|index| !report.conflict_indices.contains(index)).collect();
            Isolation {
                status: minimum_status(report.status),
                conflict: report.conflict_indices,
                removed,
                indeterminate: Vec::new(),
                evaluations: report.evaluations,
                minimality_proven: report.subset_minimality_proven,
                cardinality_proven: report.cardinality_proven,
            }
        }
    };
    if let Some(error) = evaluation_error { return Err(error) }
    Ok(result)
}

fn consistent(
    source: &ConstraintSolver,
    indices: &[usize],
    tolerance: f32,
) -> Result<bool, ConstraintError> {
    if indices.is_empty() { return Ok(true) }
    let mut candidate = ConstraintSolver::new().with_params(source.params.clone());
    // 候选问题必须走统一装配接口，使实体存储与增量约束图保持同一身份空间。
    // 直接复制 `entities` 会留下空图，约束子集引用非零实体时将被误报为越界。
    for entity in &source.entities {
        candidate.add_entity(entity.clone());
    }
    for entity in &source.fixed_entity_ids {
        candidate.fix_entity(*entity);
    }
    for index in indices {
        let constraint = source.constraints.get(*index)
            .ok_or(ConstraintError::InvalidInput("冲突诊断约束索引越界"))?;
        candidate.add_constraint(constraint.clone())?;
    }
    let solved = candidate.solve()?;
    Ok(solved.converged && solved.residual <= tolerance)
}

fn global(local: &[usize], source: &[usize]) -> Vec<usize> {
    local.iter().map(|index| source[*index]).collect()
}

fn validate(options: ConflictAnalysisOptions) -> Result<(), ConstraintError> {
    if !options.tolerance.is_finite() || options.tolerance <= 0.0 {
        return Err(ConstraintError::InvalidInput("冲突分析容差必须是有限正数"));
    }
    Ok(())
}

const fn subset_status(value: ConflictIsolationStatus) -> ConstraintConflictStatus {
    match value {
        ConflictIsolationStatus::Feasible => ConstraintConflictStatus::Feasible,
        ConflictIsolationStatus::Isolated => ConstraintConflictStatus::Isolated,
        ConflictIsolationStatus::PartiallyIsolated => ConstraintConflictStatus::PartiallyIsolated,
        ConflictIsolationStatus::IntrinsicInfeasibility => ConstraintConflictStatus::IntrinsicInfeasibility,
        ConflictIsolationStatus::Indeterminate => ConstraintConflictStatus::Indeterminate,
        ConflictIsolationStatus::EvaluationBudgetExhausted => ConstraintConflictStatus::EvaluationBudgetExhausted,
    }
}

const fn minimum_status(value: MinimumConflictIsolationStatus) -> ConstraintConflictStatus {
    match value {
        MinimumConflictIsolationStatus::Feasible => ConstraintConflictStatus::Feasible,
        MinimumConflictIsolationStatus::Isolated => ConstraintConflictStatus::Isolated,
        MinimumConflictIsolationStatus::PartiallyIsolated => ConstraintConflictStatus::PartiallyIsolated,
        MinimumConflictIsolationStatus::IntrinsicInfeasibility => ConstraintConflictStatus::IntrinsicInfeasibility,
        MinimumConflictIsolationStatus::Indeterminate => ConstraintConflictStatus::Indeterminate,
        MinimumConflictIsolationStatus::EvaluationBudgetExhausted => ConstraintConflictStatus::EvaluationBudgetExhausted,
    }
}

const fn conflict_error(error: ConflictIsolationError) -> ConstraintError {
    match error {
        ConflictIsolationError::InvalidOptions => ConstraintError::InvalidInput("冲突隔离资源选项无效"),
        ConflictIsolationError::ConstraintLimitExceeded { .. } => {
            ConstraintError::InvalidInput("区域约束数量超过冲突隔离资源上限")
        }
    }
}
