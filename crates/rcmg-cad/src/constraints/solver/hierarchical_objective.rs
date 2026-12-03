//! CAD 约束问题到通用分层最小二乘的薄适配。

use alloc::{vec, vec::Vec};
use rcmg_linalg::DenseMatrix;
use rcmg_optim::hierarchical::{
    HierarchicalConfig, HierarchicalEvaluation, HierarchicalLeastSquaresProblem,
    HierarchicalSolveError, HierarchicalTermination, solve_hierarchical,
};
use rcmg_optim::least_squares::{
    HessianEvaluationSource, IterationRecord, LeastSquaresConfig, LeastSquaresMethod,
    LeastSquaresResult, TerminationReason,
};
use rcmg_optim::solver_policy::SolverSelectionReason::HierarchicalPriority;

use super::ConstraintError;
use super::objective::TransientParameterGoal;
use super::problem::ConstraintProblem;

pub(super) struct ConstraintHierarchy<'a> {
    problem: &'a ConstraintProblem,
    goals: &'a [TransientParameterGoal],
    hard_scales: &'a [f64],
    parameter_scales: &'a [f64],
    finite_difference_step: f64,
    preference_weight: f64,
    initial: Vec<f64>,
}

impl<'a> ConstraintHierarchy<'a> {
    pub(super) fn new(
        problem: &'a ConstraintProblem,
        goals: &'a [TransientParameterGoal],
        hard_scales: &'a [f64],
        parameter_scales: &'a [f64],
        finite_difference_step: f64,
        preference_weight: f64,
    ) -> Self {
        Self {
            problem,
            goals,
            hard_scales,
            parameter_scales,
            finite_difference_step,
            preference_weight,
            initial: problem.initial(),
        }
    }

    fn hard_level(&self, parameters: &[f64]) -> Result<HierarchicalEvaluation, ConstraintError> {
        let residuals = self
            .problem
            .residual(parameters)
            .into_iter()
            .zip(self.hard_scales)
            .map(|(value, scale)| value * scale)
            .collect::<Vec<_>>();
        let mut rows = self
            .problem
            .jacobian(parameters, self.finite_difference_step);
        for (row, scale) in rows.iter_mut().zip(self.hard_scales) {
            row.iter_mut().for_each(|value| *value *= scale);
        }
        evaluation(residuals, rows, parameters.len())
    }

    fn target_level(&self, parameters: &[f64]) -> Result<HierarchicalEvaluation, ConstraintError> {
        let residuals = self
            .goals
            .iter()
            .map(|goal| {
                let scale = self.parameter_scales[goal.parameter_index];
                goal.weight.max(0.0).sqrt() * (parameters[goal.parameter_index] - goal.target)
                    / scale
            })
            .collect::<Vec<_>>();
        let rows = self
            .goals
            .iter()
            .map(|goal| {
                let mut row = vec![0.0; parameters.len()];
                row[goal.parameter_index] =
                    goal.weight.max(0.0).sqrt() / self.parameter_scales[goal.parameter_index];
                row
            })
            .collect();
        evaluation(residuals, rows, parameters.len())
    }

    fn preference_level(
        &self,
        parameters: &[f64],
    ) -> Result<HierarchicalEvaluation, ConstraintError> {
        let weight = self.preference_weight.max(0.0).sqrt();
        let retained = (0..parameters.len())
            .filter(|index| !self.goals.iter().any(|goal| goal.parameter_index == *index))
            .collect::<Vec<_>>();
        let residuals = retained
            .iter()
            .map(|index| {
                weight * (parameters[*index] - self.initial[*index]) / self.parameter_scales[*index]
            })
            .collect::<Vec<_>>();
        let rows = retained
            .iter()
            .map(|index| {
                let mut row = vec![0.0; parameters.len()];
                row[*index] = weight / self.parameter_scales[*index];
                row
            })
            .collect();
        evaluation(residuals, rows, parameters.len())
    }
}

impl HierarchicalLeastSquaresProblem for ConstraintHierarchy<'_> {
    type Error = ConstraintError;

    fn initial_parameters(&self) -> Result<Vec<f64>, Self::Error> {
        Ok(self.initial.clone())
    }

    fn variable_count(&self) -> usize {
        self.initial.len()
    }

    fn level_count(&self) -> usize {
        3
    }

    fn evaluate_level(
        &self,
        level: usize,
        parameters: &[f64],
    ) -> Result<HierarchicalEvaluation, Self::Error> {
        match level {
            0 => self.hard_level(parameters),
            1 => self.target_level(parameters),
            2 => self.preference_level(parameters),
            _ => Err(ConstraintError::InvalidInput("分层约束级别越界")),
        }
    }
}

pub(super) fn solve_constraint_hierarchy(
    hierarchy: &ConstraintHierarchy<'_>,
    config: &LeastSquaresConfig,
) -> Result<LeastSquaresResult, ConstraintError> {
    let minimum_radius = config
        .step_tolerance
        .max(1.0e-12)
        .min(config.initial_trust_radius);
    let result = solve_hierarchical(
        hierarchy,
        &HierarchicalConfig {
            max_iterations: config.max_iterations,
            primary_tolerance: config.residual_tolerance,
            step_tolerance: config.step_tolerance,
            initial_trust_radius: config.initial_trust_radius,
            minimum_trust_radius: minimum_radius,
            maximum_trust_radius: config.max_step.max(config.initial_trust_radius),
            parameter_scales: Some(hierarchy.parameter_scales.to_vec()),
            ..HierarchicalConfig::default()
        },
    )
    .map_err(map_error)?;
    let primary_norm = result.level_residual_norms.first().copied().unwrap_or(0.0);
    let termination = match result.termination {
        HierarchicalTermination::ResidualConverged => TerminationReason::ResidualConverged,
        HierarchicalTermination::StepConverged => TerminationReason::StepConverged,
        HierarchicalTermination::TrustRegionExhausted => TerminationReason::NumericalFailure,
        HierarchicalTermination::MaxIterations => TerminationReason::MaxIterations,
    };
    let history = result
        .history
        .iter()
        .map(|record| IterationRecord {
            iteration: record.iteration,
            cost: 0.5 * record.level_residual_norms[0].powi(2),
            residual_norm: record.level_residual_norms[0],
            gradient_norm: 0.0,
            step_norm: record.step_norm,
            accepted: record.accepted,
            method: LeastSquaresMethod::Hierarchical,
            hessian_source: HessianEvaluationSource::NotRequested,
            selection_reason: HierarchicalPriority,
            linear_rank: record.level_ranks.first().copied().unwrap_or(0),
            linear_condition_estimate: result.condition_estimate,
        })
        .collect::<Vec<_>>();
    Ok(LeastSquaresResult {
        parameters: result.parameters,
        residual_norm: primary_norm,
        cost: 0.5 * primary_norm.powi(2),
        iterations: history.len(),
        accepted_steps: result.accepted_steps,
        rejected_steps: result.rejected_steps,
        termination,
        history,
        final_linear_rank: result.level_ranks.first().copied().unwrap_or(0),
        final_condition_estimate: result.condition_estimate,
        sparse_symbolic_analyses: 0,
        sparse_symbolic_reuses: 0,
        block_plan_analyses: 0,
        block_plan_reuses: 0,
        block_schur_solves: 0,
        block_schur_fallbacks: 0,
        exact_hessian_evaluations: 0,
        finite_difference_hessian_evaluations: 0,
    })
}

fn evaluation(
    residuals: Vec<f64>,
    rows: Vec<Vec<f64>>,
    variables: usize,
) -> Result<HierarchicalEvaluation, ConstraintError> {
    let jacobian = if rows.is_empty() {
        DenseMatrix::zeros(0, variables)
    } else {
        DenseMatrix::from_rows(&rows).map_err(|_| ConstraintError::NumericalFailure)?
    };
    HierarchicalEvaluation::new(residuals, jacobian).map_err(|_| ConstraintError::NumericalFailure)
}

fn map_error(error: HierarchicalSolveError<ConstraintError>) -> ConstraintError {
    match error {
        HierarchicalSolveError::Evaluation(error) => error,
        HierarchicalSolveError::InvalidProblem | HierarchicalSolveError::LinearAlgebra(_) => {
            ConstraintError::NumericalFailure
        }
    }
}
