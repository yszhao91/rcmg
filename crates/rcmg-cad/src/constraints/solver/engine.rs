//! 连通区域约束求解流水线与整体结果归并。

use alloc::{vec, vec::Vec};
use rcmg_linalg::{DenseRankOptions, estimate_dense_rank};
use rcmg_optim::least_squares::{
    LeastSquaresConfig, SparseJacobian, TerminationReason, try_solve_least_squares_problem,
};

use super::super::types::{Constraint, EntityId, GeometricEntity, remap_constraint};
use super::diagnostics::{ConstraintResidual, DOFAnalysis, HessianDiagnostic, RegionDiagnostic};
use super::guidance::TransientSolveGoal;
use super::hierarchical_objective::{ConstraintHierarchy, solve_constraint_hierarchy};
use super::model::{ConstraintError, ConstraintSolver, DOFStatus, RegionSolveResult, SolveResult};
use super::objective::ConstraintLeastSquaresProblem;
use super::problem::ConstraintProblem;
use super::residual;
use super::workspace::ConstraintSolveWorkspace;

impl ConstraintSolver {
    /// 使用雅可比秩分析自由度与冗余约束。
    pub fn analyze_dof(&self) -> DOFAnalysis {
        let total_dof = self
            .entities
            .iter()
            .map(GeometricEntity::dof_count)
            .sum::<usize>();
        let fixed_dof = self
            .fixed_entity_ids
            .iter()
            .filter_map(|id| self.entities.get(id.0))
            .map(GeometricEntity::dof_count)
            .sum::<usize>();
        let problem = ConstraintProblem::new(
            self.entities.clone(),
            self.constraints.clone(),
            &self.fixed_entity_ids,
        );
        let (equations, rank, available) = problem
            .map(|problem| {
                let state = problem.initial();
                let jacobian = problem.jacobian(&state, f64::from(self.params.finite_diff_step));
                let rank = estimate_dense_rank(
                    &jacobian,
                    DenseRankOptions {
                        relative_tolerance: 1.0e-8,
                    },
                )
                .map_or(0, |report| report.rank);
                (jacobian.len(), rank, problem.free_parameter_count())
            })
            .unwrap_or((0, 0, total_dof.saturating_sub(fixed_dof)));
        dof_analysis(total_dof, fixed_dof, equations, rank, available)
    }

    /// 按连通区域独立求解。
    pub fn solve_regions(&mut self) -> Result<Vec<RegionSolveResult>, ConstraintError> {
        let mut workspace = ConstraintSolveWorkspace::default();
        self.solve_regions_with_workspace(&mut workspace)
    }

    /// 返回当前约束图的确定性连通区域快照，供进度、取消和可视化诊断使用。
    pub fn constraint_regions(&mut self) -> Vec<super::graph::ConstraintRegion> {
        self.graph.synchronize_regions();
        self.graph.regions().to_vec()
    }

    /// 按连通区域求解并复用调用方持有的线性符号状态。
    pub fn solve_regions_with_workspace(
        &mut self,
        workspace: &mut ConstraintSolveWorkspace,
    ) -> Result<Vec<RegionSolveResult>, ConstraintError> {
        if self.entities.is_empty() {
            return Err(ConstraintError::InvalidInput("无实体可求解"));
        }
        self.graph.synchronize_regions();
        workspace.synchronize_revision(self.graph.revision());
        let regions = self.graph.regions().to_vec();
        self.solve_selected_regions(&regions, workspace, &[])
    }

    /// 只求解包含指定实体的连通区域，供拖拽和局部编辑使用。
    pub fn solve_affected_entities(
        &mut self,
        entity_ids: &[EntityId],
    ) -> Result<Vec<RegionSolveResult>, ConstraintError> {
        let mut workspace = ConstraintSolveWorkspace::default();
        self.solve_affected_entities_with_workspace(entity_ids, &mut workspace)
    }

    /// 只求解受影响区域并复用调用方持有的线性符号状态。
    pub fn solve_affected_entities_with_workspace(
        &mut self,
        entity_ids: &[EntityId],
        workspace: &mut ConstraintSolveWorkspace,
    ) -> Result<Vec<RegionSolveResult>, ConstraintError> {
        if entity_ids.is_empty() {
            return Err(ConstraintError::InvalidInput("局部求解缺少目标实体"));
        }
        for id in entity_ids {
            if id.0 >= self.entities.len() {
                return Err(ConstraintError::InvalidEntity(*id));
            }
        }
        self.graph.synchronize_regions();
        workspace.synchronize_revision(self.graph.revision());
        let regions = self
            .graph
            .regions()
            .iter()
            .filter(|region| entity_ids.iter().any(|id| region.entity_ids.contains(id)))
            .cloned()
            .collect::<Vec<_>>();
        self.solve_selected_regions(&regions, workspace, &[])
    }

    pub(super) fn solve_selected_regions(
        &mut self,
        regions: &[super::graph::ConstraintRegion],
        workspace: &mut ConstraintSolveWorkspace,
        goals: &[TransientSolveGoal],
    ) -> Result<Vec<RegionSolveResult>, ConstraintError> {
        let mut results = Vec::new();
        for region in regions {
            results.push(self.solve_region(region, workspace, goals)?);
        }
        Ok(results)
    }

    pub(super) fn solve_region(
        &mut self,
        region: &super::graph::ConstraintRegion,
        workspace: &mut ConstraintSolveWorkspace,
        goals: &[TransientSolveGoal],
    ) -> Result<RegionSolveResult, ConstraintError> {
        let mut global_to_local = vec![None; self.entities.len()];
        for (local, global) in region.entity_ids.iter().enumerate() {
            global_to_local[global.0] = Some(EntityId(local));
        }
        let mut local_entities = region
            .entity_ids
            .iter()
            .map(|id| self.entities[id.0].clone())
            .collect::<Vec<_>>();
        let local_constraints = region
            .constraint_indices
            .iter()
            .filter_map(|index| remap_constraint(&self.constraints[*index], &global_to_local))
            .collect::<Vec<_>>();
        let local_fixed = self
            .fixed_entity_ids
            .iter()
            .filter_map(|id| global_to_local.get(id.0).copied().flatten())
            .collect::<Vec<_>>();
        let local_goals = goals
            .iter()
            .filter_map(|goal| goal.remap(&global_to_local))
            .collect::<Vec<_>>();
        if local_constraints.is_empty() && local_goals.is_empty() {
            return Ok(unconstrained_region(region, &local_entities, &local_fixed));
        }
        let problem = ConstraintProblem::new(
            local_entities.clone(),
            local_constraints.clone(),
            &local_fixed,
        )?;
        let mut config = self.optim_config();
        let transient_parameter_goals = problem.transient_parameter_goals(
            &local_goals,
            f64::from(self.params.transient_goal_weight),
        )?;
        if local_constraints.is_empty() && transient_parameter_goals.is_empty() {
            return Ok(unconstrained_region(region, &local_entities, &local_fixed));
        }
        let linearization = problem.initial_linearization(config.finite_difference_step);
        let initial_parameters = linearization.parameters;
        let parameter_scales = linearization.parameter_scales;
        let hard_residual_scales = linearization.residual_scales;
        let initial_jacobian = linearization.jacobian;
        config.parameter_scales = Some(parameter_scales.clone());
        let dof_analysis = local_dof_analysis(&problem, &initial_jacobian);
        // 欠约束分支使用弱状态偏好防止圆弧和曲线自由参数退化；最终成功、
        // 冲突与冗余仍只依据下方单独计算的硬约束残差。
        let state_preference_weight =
            if matches!(dof_analysis.status, DOFStatus::UnderConstrained(_)) {
                f64::from(self.params.state_preference_weight)
            } else {
                0.0
            };
        let solved = if transient_parameter_goals.is_empty() {
            let nonlinear = ConstraintLeastSquaresProblem::new(
                &problem,
                config.finite_difference_step,
                &transient_parameter_goals,
                state_preference_weight,
            )
            .with_initial_linearization(initial_parameters, initial_jacobian);
            config.residual_scales =
                Some(nonlinear.objective_residual_scales(&hard_residual_scales, &parameter_scales));
            try_solve_least_squares_problem(&nonlinear, &config, workspace.for_region(region))?
        } else {
            let hierarchy = ConstraintHierarchy::new(
                &problem,
                &transient_parameter_goals,
                &hard_residual_scales,
                &parameter_scales,
                config.finite_difference_step,
                state_preference_weight,
            );
            solve_constraint_hierarchy(&hierarchy, &config)?
        };
        let constraint_residual = problem.residual(&solved.parameters);
        let constraint_residual_norm = constraint_residual
            .iter()
            .zip(&hard_residual_scales)
            .map(|(value, scale)| (value * scale).powi(2))
            .sum::<f64>()
            .sqrt();
        problem.apply(&solved.parameters, &mut local_entities)?;
        let mut jacobian_diagnostic = problem.jacobian_diagnostic(region.id);
        jacobian_diagnostic.sparse_symbolic_analyses = solved.sparse_symbolic_analyses;
        jacobian_diagnostic.sparse_symbolic_reuses = solved.sparse_symbolic_reuses;
        jacobian_diagnostic.block_plan_analyses = solved.block_plan_analyses;
        jacobian_diagnostic.block_plan_reuses = solved.block_plan_reuses;
        jacobian_diagnostic.block_schur_solves = solved.block_schur_solves;
        jacobian_diagnostic.block_schur_fallbacks = solved.block_schur_fallbacks;
        let hessian_diagnostic = HessianDiagnostic {
            region_id: region.id,
            sources: solved
                .history
                .iter()
                .map(|record| record.hessian_source)
                .collect(),
            exact_evaluations: solved.exact_hessian_evaluations,
            finite_difference_evaluations: solved.finite_difference_hessian_evaluations,
        };
        for (local, global) in region.entity_ids.iter().enumerate() {
            self.entities[global.0] = local_entities[local].clone();
        }
        let constraint_residuals = residual_summaries(
            &local_constraints,
            &local_entities,
            region.id,
            &region.constraint_indices,
        )?;
        Ok(RegionSolveResult {
            region_id: region.id,
            entity_ids: region.entity_ids.clone(),
            constraint_indices: region.constraint_indices.clone(),
            result: SolveResult {
                iterations: solved.iterations,
                residual: constraint_residual_norm as f32,
                residual_history: solved
                    .history
                    .iter()
                    .filter(|record| record.accepted)
                    .map(|record| record.residual_norm as f32)
                    .collect(),
                // 优化停止条件与 CAD 工程可行性是两个合同。恢复求解即使因梯度
                // 稳定停止，只要最终硬约束残差满足统一工程容差，几何即可提交。
                converged: self.params.accepts_residual(constraint_residual_norm),
                termination: solved.termination,
                method_history: solved.history.iter().map(|record| record.method).collect(),
                strategy_reasons: solved
                    .history
                    .iter()
                    .map(|record| record.selection_reason)
                    .collect(),
                dof_status: dof_analysis.status,
                dof_analysis,
                region_count: 1,
                constraint_residuals,
                region_diagnostics: Vec::new(),
                jacobian_diagnostics: vec![jacobian_diagnostic],
                hessian_diagnostics: vec![hessian_diagnostic],
                transient_goal_residuals: Vec::new(),
            },
        })
    }

    /// 求解全部区域并返回整体诊断。
    pub fn solve(&mut self) -> Result<SolveResult, ConstraintError> {
        let mut workspace = ConstraintSolveWorkspace::default();
        self.solve_with_workspace(&mut workspace)
    }

    /// 求解全部区域并复用调用方持有的数值工作区。
    pub fn solve_with_workspace(
        &mut self,
        workspace: &mut ConstraintSolveWorkspace,
    ) -> Result<SolveResult, ConstraintError> {
        let regions = self.solve_regions_with_workspace(workspace)?;
        Ok(self.aggregate_regions(regions))
    }

    /// 求解受指定实体影响的区域并返回标准聚合诊断。
    pub fn solve_affected(
        &mut self,
        entity_ids: &[EntityId],
    ) -> Result<SolveResult, ConstraintError> {
        let mut workspace = ConstraintSolveWorkspace::default();
        self.solve_affected_with_workspace(entity_ids, &mut workspace)
    }

    /// 求解受影响区域并复用调用方持有的数值工作区。
    pub fn solve_affected_with_workspace(
        &mut self,
        entity_ids: &[EntityId],
        workspace: &mut ConstraintSolveWorkspace,
    ) -> Result<SolveResult, ConstraintError> {
        let regions = self.solve_affected_entities_with_workspace(entity_ids, workspace)?;
        Ok(self.aggregate_regions(regions))
    }

    pub(super) fn aggregate_regions(&self, regions: Vec<RegionSolveResult>) -> SolveResult {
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
        let total_dof = self
            .entities
            .iter()
            .map(GeometricEntity::dof_count)
            .sum::<usize>();
        let fixed_dof = self
            .fixed_entity_ids
            .iter()
            .filter_map(|id| self.entities.get(id.0))
            .map(GeometricEntity::dof_count)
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

    fn optim_config(&self) -> LeastSquaresConfig {
        LeastSquaresConfig {
            method: self.params.method,
            intent: self.params.intent,
            max_iterations: self.params.max_iterations,
            residual_tolerance: f64::from(self.params.tolerance),
            gradient_tolerance: f64::from(self.params.gradient_tolerance),
            step_tolerance: f64::from(self.params.step_tolerance),
            max_step: f64::from(self.params.max_step),
            initial_damping: f64::from(self.params.damping),
            initial_trust_radius: f64::from(self.params.trust_radius),
            regularization: f64::from(self.params.linear_damping),
            finite_difference_step: f64::from(self.params.finite_diff_step),
            ..LeastSquaresConfig::default()
        }
    }
}

fn unconstrained_region(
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
    let dof_analysis = dof_analysis(
        total_dof,
        total_dof - free_dof,
        0,
        0,
        free_dof,
    );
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

fn residual_summaries(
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

fn local_dof_analysis(problem: &ConstraintProblem, jacobian: &SparseJacobian) -> DOFAnalysis {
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
        problem.free_parameter_count(),
        0,
        jacobian.len(),
        rank,
        problem.free_parameter_count(),
    )
}

fn dof_analysis(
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
