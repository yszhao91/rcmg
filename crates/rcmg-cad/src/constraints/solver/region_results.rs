//! 局部与整图使用同一份区域分析。自由度、方程、秩及残差均以参与区域为范围。
use super::super::types::{Constraint, EntityId, GeometricEntity};
use super::diagnostics::{ConstraintResidual, DOFAnalysis, RegionDiagnostic};
use super::model::{ConstraintError, DOFStatus, RegionSolveResult, SolveResult};
use super::problem::ConstraintProblem;
use super::residual;
use alloc::vec::Vec;
use rcmg_linalg::{DenseRankOptions, estimate_dense_rank};
use rcmg_optim::least_squares::{SparseJacobian, TerminationReason};

pub(super) fn aggregate_regions(regions: Vec<RegionSolveResult>) -> SolveResult {
    let residual = regions
        .iter()
        .map(|region| region.result.residual.powi(2))
        .sum::<f32>()
        .sqrt();
    let converged = regions.iter().all(|region| region.result.converged);
    let termination = regions
        .iter()
        .find(|region| !region.result.converged)
        .map_or(TerminationReason::ResidualConverged, |region| {
            region.result.termination
        });
    let mut history = Vec::new();
    let mut methods = Vec::new();
    let mut reasons = Vec::new();
    let mut summaries = Vec::new();
    let mut jacobian_diagnostics = Vec::new();
    let mut hessian_diagnostics = Vec::new();
    for region in &regions {
        history.extend_from_slice(&region.result.residual_history);
        methods.extend_from_slice(&region.result.method_history);
        reasons.extend_from_slice(&region.result.strategy_reasons);
        summaries.extend(region.result.constraint_residuals.clone());
        jacobian_diagnostics.extend(region.result.jacobian_diagnostics.clone());
        hessian_diagnostics.extend(region.result.hessian_diagnostics.clone());
    }
    let region_diagnostics = regions
        .iter()
        .map(|region| RegionDiagnostic {
            region_id: region.region_id,
            entity_ids: region.entity_ids.clone(),
            constraint_indices: region.constraint_indices.clone(),
            dof_status: region.result.dof_status,
            residual: region.result.residual,
            iterations: region.result.iterations,
            converged: region.result.converged,
            termination: region.result.termination,
            jacobian: region.result.jacobian_diagnostics.first().cloned(),
            hessian: region.result.hessian_diagnostics.first().cloned(),
        })
        .collect();
    // 每个区域的参数互不相交。局部求解只能对参与本轮的实体和方程求和，
    // 否则未编辑的区域会被错误地当作没有方程的自由参数。
    let total_dof = regions
        .iter()
        .map(|r| r.result.dof_analysis.total_dof)
        .sum::<usize>();
    let fixed_dof = regions
        .iter()
        .map(|r| r.result.dof_analysis.fixed_dof)
        .sum::<usize>();
    let equation_count = regions
        .iter()
        .map(|region| region.result.dof_analysis.equation_count)
        .sum();
    let jacobian_rank = regions
        .iter()
        .map(|region| region.result.dof_analysis.jacobian_rank)
        .sum();
    let dof_analysis = dof_analysis(
        total_dof,
        fixed_dof,
        equation_count,
        jacobian_rank,
        total_dof.saturating_sub(fixed_dof),
    );
    SolveResult {
        iterations: regions.iter().map(|region| region.result.iterations).sum(),
        residual,
        residual_history: history,
        converged,
        termination,
        method_history: methods,
        strategy_reasons: reasons,
        dof_status: dof_analysis.status,
        dof_analysis,
        region_count: regions.len(),
        constraint_residuals: summaries,
        region_diagnostics,
        jacobian_diagnostics,
        hessian_diagnostics,
        transient_goal_residuals: Vec::new(),
    }
}

pub(super) fn unconstrained_region(
    region: &super::graph::ConstraintRegion,
    entities: &[GeometricEntity],
    fixed: &[EntityId],
) -> RegionSolveResult {
    let free_dof = entities
        .iter()
        .enumerate()
        .filter(|(index, _)| !fixed.contains(&EntityId(*index)))
        .map(|(_, entity)| entity.dof_count())
        .sum();
    let total_dof = entities.iter().map(GeometricEntity::dof_count).sum();
    let dof_analysis = dof_analysis(total_dof, total_dof - free_dof, 0, 0, free_dof);
    RegionSolveResult {
        region_id: region.id,
        entity_ids: region.entity_ids.clone(),
        constraint_indices: Vec::new(),
        result: SolveResult {
            iterations: 0,
            residual: 0.0,
            residual_history: Vec::new(),
            converged: true,
            termination: TerminationReason::ResidualConverged,
            method_history: Vec::new(),
            strategy_reasons: Vec::new(),
            dof_status: dof_analysis.status,
            dof_analysis,
            region_count: 1,
            constraint_residuals: Vec::new(),
            region_diagnostics: Vec::new(),
            jacobian_diagnostics: Vec::new(),
            hessian_diagnostics: Vec::new(),
            transient_goal_residuals: Vec::new(),
        },
    }
}

pub(super) fn residual_summaries(
    constraints: &[Constraint],
    entities: &[GeometricEntity],
    region_id: usize,
    constraint_indices: &[usize],
) -> Result<Vec<ConstraintResidual>, ConstraintError> {
    constraints
        .iter()
        .enumerate()
        .map(|(local_index, constraint)| {
            let values = residual::one(constraint, entities)?;
            Ok(ConstraintResidual {
                constraint_index: constraint_indices
                    .get(local_index)
                    .copied()
                    .unwrap_or(local_index),
                region_id,
                name: constraint.kind_name(),
                equations: values.len(),
                residual: values.iter().map(|value| value * value).sum::<f64>().sqrt() as f32,
            })
        })
        .collect()
}

pub(super) fn local_dof_analysis(
    total_dof: usize,
    problem: &ConstraintProblem,
    jacobian: &SparseJacobian,
) -> DOFAnalysis {
    let jacobian = jacobian
        .as_csr()
        .to_dense()
        .map(|matrix| matrix.to_rows())
        .unwrap_or_default();
    let rank = estimate_dense_rank(
        &jacobian,
        DenseRankOptions {
            relative_tolerance: 1.0e-8,
        },
    )
    .map_or(0, |report| report.rank);
    dof_analysis(
        total_dof,
        total_dof - problem.free_parameter_count(),
        jacobian.len(),
        rank,
        problem.free_parameter_count(),
    )
}

pub(super) fn dof_analysis(
    total: usize,
    fixed: usize,
    equations: usize,
    rank: usize,
    available: usize,
) -> DOFAnalysis {
    let remaining = available.saturating_sub(rank);
    let redundant = equations.saturating_sub(rank);
    let status = if remaining > 0 {
        DOFStatus::UnderConstrained(remaining)
    } else if redundant > 0 {
        DOFStatus::OverConstrained(redundant)
    } else {
        DOFStatus::FullyConstrained
    };
    DOFAnalysis {
        total_dof: total,
        fixed_dof: fixed,
        equation_count: equations,
        jacobian_rank: rank,
        remaining_dof: remaining,
        redundant_equations: redundant,
        status,
    }
}
