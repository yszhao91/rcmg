//! 非线性最小二乘统一迭代引擎。

extern crate alloc;
use super::linear::{clamp_norm, dot, norm, regularize, solve};
use super::loss::{self, ResidualEvaluation};
use super::normal::{NormalEquationMatrix, NormalEquationWorkspace};
use super::strategy::{
    dog_leg, gauss_newton, gradient_step, levenberg_marquardt, predicted_reduction,
};
use super::{
    HessianEvaluationSource, IterationRecord, JacobianMatrix, LeastSquaresConfig,
    LeastSquaresMethod, LeastSquaresResult, RobustLoss, SparseJacobian, TerminationReason,
};
use crate::solver_policy::{
    AutomaticSolverPolicy, SolverDecision, SolverProblemProfile, SolverSelectionReason,
};
use alloc::vec::Vec;
use core::convert::Infallible;
use rcmg_calculus::{
    FiniteDifferenceEvaluationError, FiniteDifferenceOptions, FiniteDifferenceScheme,
    try_finite_difference_hessian,
};
use rcmg_linalg::CsrMatrix;

/// 可跨重复求解复用稀疏符号分析和实体块 Schur 计划的工作区。
#[derive(Default)]
pub struct LeastSquaresWorkspace {
    normal: NormalEquationWorkspace,
}

#[derive(Clone, Copy)]
struct WorkspaceCounters {
    symbolic_analyses: usize,
    symbolic_reuses: usize,
    block_plan_analyses: usize,
    block_plan_reuses: usize,
    block_schur_solves: usize,
    block_schur_fallbacks: usize,
}

impl WorkspaceCounters {
    fn capture(workspace: &NormalEquationWorkspace) -> Self {
        Self {
            symbolic_analyses: workspace.symbolic_analysis_count(),
            symbolic_reuses: workspace.symbolic_reuse_count(),
            block_plan_analyses: workspace.block_plan_analysis_count(),
            block_plan_reuses: workspace.block_plan_reuse_count(),
            block_schur_solves: workspace.block_schur_solve_count(),
            block_schur_fallbacks: workspace.block_schur_fallback_count(),
        }
    }
}

/// 求解使用二维向量 Jacobian 的非线性最小二乘问题。
pub fn solve_least_squares<F, J>(
    initial: &[f64],
    config: &LeastSquaresConfig,
    residual: F,
    jacobian: J,
) -> LeastSquaresResult
where
    F: Fn(&[f64]) -> Vec<f64>,
    J: Fn(&[f64]) -> Vec<Vec<f64>>,
{
    infallible(try_solve_least_squares(
        initial,
        config,
        |x| Ok::<_, Infallible>(residual(x)),
        |x| Ok::<_, Infallible>(jacobian(x)),
    ))
}
/// 求解使用兼容 CSR Jacobian 的非线性最小二乘问题。
pub fn solve_least_squares_sparse<F, J>(
    initial: &[f64],
    config: &LeastSquaresConfig,
    residual: F,
    jacobian: J,
) -> LeastSquaresResult
where
    F: Fn(&[f64]) -> Vec<f64>,
    J: Fn(&[f64]) -> SparseJacobian,
{
    infallible(try_solve_least_squares(
        initial,
        config,
        |x| Ok::<_, Infallible>(residual(x)),
        |x| Ok::<_, Infallible>(jacobian(x)),
    ))
}

/// 求解可失败残差与 Jacobian 的非线性最小二乘问题。
pub fn try_solve_least_squares<F, J, M, E>(
    initial: &[f64],
    config: &LeastSquaresConfig,
    residual: F,
    jacobian: J,
) -> Result<LeastSquaresResult, E>
where
    F: Fn(&[f64]) -> Result<Vec<f64>, E>,
    J: Fn(&[f64]) -> Result<M, E>,
    M: JacobianMatrix,
{
    let mut workspace = LeastSquaresWorkspace::default();
    try_solve_least_squares_with_workspace(initial, config, residual, jacobian, &mut workspace)
}

/// 使用调用方持有的工作区求解可失败残差与 Jacobian 问题。
pub fn try_solve_least_squares_with_workspace<F, J, M, E>(
    initial: &[f64],
    config: &LeastSquaresConfig,
    residual: F,
    jacobian: J,
    workspace: &mut LeastSquaresWorkspace,
) -> Result<LeastSquaresResult, E>
where
    F: Fn(&[f64]) -> Result<Vec<f64>, E>,
    J: Fn(&[f64]) -> Result<M, E>,
    M: JacobianMatrix,
{
    try_solve_least_squares_with_workspace_and_hessians(
        initial,
        config,
        residual,
        jacobian,
        |_| Ok::<Option<Vec<CsrMatrix>>, E>(None),
        workspace,
    )
}

/// 使用可选逐残差 Hessian 和持久工作区求解统一问题。
pub(crate) fn try_solve_least_squares_with_workspace_and_hessians<F, J, H, M, E>(
    initial: &[f64],
    config: &LeastSquaresConfig,
    residual: F,
    jacobian: J,
    residual_hessians: H,
    workspace: &mut LeastSquaresWorkspace,
) -> Result<LeastSquaresResult, E>
where
    F: Fn(&[f64]) -> Result<Vec<f64>, E>,
    J: Fn(&[f64]) -> Result<M, E>,
    H: Fn(&[f64]) -> Result<Option<Vec<CsrMatrix>>, E>,
    M: JacobianMatrix,
{
    let counters_start = WorkspaceCounters::capture(&workspace.normal);
    let mut parameters = initial.to_vec();
    let mut residual_value = residual(&parameters)?;
    let mut jacobian_value = jacobian(&parameters)?;
    let Some(mut residual_evaluation) = loss::evaluate(
        &residual_value,
        config.residual_scales.as_deref(),
        config.robust_loss,
    ) else {
        return Ok(invalid(parameters, &residual_value));
    };
    if !valid_problem(&parameters, &residual_value, &jacobian_value)
        || !valid_config(config, parameters.len(), residual_value.len())
    {
        return Ok(invalid(parameters, &residual_value));
    }
    let mut cost = residual_evaluation.cost;
    let mut damping = config.initial_damping.max(1.0e-12);
    let mut radius = config
        .initial_trust_radius
        .max(config.step_tolerance * 10.0);
    let mut history = Vec::new();
    let (mut accepted_steps, mut rejected_steps) = (0, 0);
    let (mut exact_hessian_evaluations, mut finite_difference_hessian_evaluations) = (0, 0);
    let mut termination = TerminationReason::MaxIterations;
    let (mut final_rank, mut final_condition) = (0, f64::INFINITY);
    let mut fixed_scales = config.parameter_scales.clone();
    if residual_evaluation.norm <= config.residual_tolerance {
        return Ok(result(
            parameters,
            history,
            ResultState {
                iterations: 0,
                accepted_steps: 0,
                rejected_steps: 0,
                termination: TerminationReason::ResidualConverged,
                rank: 0,
                condition: 1.0,
            },
            &residual_evaluation,
        ));
    }
    for iteration in 0..config.max_iterations {
        let weighted_residual = residual_value
            .iter()
            .zip(&residual_evaluation.metric)
            .map(|(value, metric)| value * metric)
            .collect::<Vec<_>>();
        let physical_gradient = jacobian_value.gradient(&weighted_residual);
        let raw_normal = jacobian_value
            .variable_block_weighted_normal_matrix(&residual_evaluation.metric)
            .map(NormalEquationMatrix::VariableBlock)
            .or_else(|| {
                jacobian_value
                    .sparse_weighted_normal_matrix(&residual_evaluation.metric)
                    .map(NormalEquationMatrix::Sparse)
            })
            .unwrap_or_else(|| {
                NormalEquationMatrix::Dense(
                    jacobian_value.weighted_normal_matrix(&residual_evaluation.metric),
                )
            });
        if fixed_scales.is_none() && config.automatic_parameter_scaling {
            fixed_scales = Some(raw_normal.parameter_scales(config.regularization));
        }
        let scales = fixed_scales
            .clone()
            .unwrap_or_else(|| alloc::vec![1.0;parameters.len()]);
        let gradient = scale_gradient(&physical_gradient, &scales);
        let Some(normal) = raw_normal.scaled(&scales) else {
            termination = TerminationReason::InvalidProblem;
            break;
        };
        (final_rank, final_condition) = normal.diagnostic(config.regularization);
        let gradient_norm = gradient
            .iter()
            .fold(0.0_f64, |value, item| value.max(item.abs()));
        if gradient_norm <= config.gradient_tolerance {
            termination = TerminationReason::GradientConverged;
            break;
        }
        let physical_direction = gradient
            .iter()
            .zip(&scales)
            .map(|(value, scale)| value * scale)
            .collect::<Vec<_>>();
        let mut transformed = jacobian_value.multiply(&physical_direction);
        for (value, metric) in transformed.iter_mut().zip(&residual_evaluation.metric) {
            *value *= metric.sqrt();
        }
        let mut decision = if config.method == LeastSquaresMethod::Auto {
            AutomaticSolverPolicy::default().select(
                config.intent,
                SolverProblemProfile {
                    variable_count: parameters.len(),
                    residual_count: residual_value.len(),
                    numerical_rank: final_rank,
                    condition_estimate: final_condition,
                    rejected_steps,
                },
            )
        } else {
            SolverDecision::explicit(config.method)
        };
        let requested = decision.method;
        let newton_hessian = if requested == LeastSquaresMethod::Newton
            && matches!(config.robust_loss, RobustLoss::None)
        {
            residual_hessians(&parameters)?.and_then(|hessians| {
                normal.with_residual_hessians(&hessians, &weighted_residual, &scales)
            })
        } else {
            None
        };
        let hessian_source = if requested != LeastSquaresMethod::Newton {
            HessianEvaluationSource::NotRequested
        } else if newton_hessian.is_some() {
            exact_hessian_evaluations += 1;
            HessianEvaluationSource::SparseAutomaticDifferentiation
        } else {
            finite_difference_hessian_evaluations += 1;
            HessianEvaluationSource::CentralFiniteDifference
        };
        let context = StepContext {
            x: &parameters,
            jacobian_times_gradient: transformed,
            gradient: &gradient,
            normal: &normal,
            newton_hessian,
            damping,
            radius,
            config,
            scales: &scales,
            workspace: &mut workspace.normal,
        };
        let (mut scaled_step, mut used) = compute_step(requested, context, &residual, &jacobian)?;
        if scaled_step.is_none() && config.method == LeastSquaresMethod::Auto {
            scaled_step = levenberg_marquardt(
                &normal,
                &gradient,
                damping,
                config.regularization,
                &mut workspace.normal,
            );
            used = LeastSquaresMethod::LevenbergMarquardt;
            decision = SolverDecision {
                method: used,
                reason: SolverSelectionReason::NumericalFailureFallback,
            };
        }
        let Some(mut scaled_step) = scaled_step else {
            rejected_steps += 1;
            damping *= 10.0;
            radius *= 0.25;
            if rejected_steps >= 8 {
                termination = TerminationReason::NumericalFailure;
                break;
            }
            continue;
        };
        if dot(&gradient, &scaled_step) >= 0.0 {
            scaled_step = gradient_step(&gradient);
            used = LeastSquaresMethod::GradientDescent;
            decision = SolverDecision {
                method: used,
                reason: SolverSelectionReason::NonDescentFallback,
            };
        }
        scaled_step = clamp_norm(scaled_step, config.max_step);
        let scaled_step_norm = norm(&scaled_step);
        let physical_step = scaled_step
            .iter()
            .zip(&scales)
            .map(|(value, scale)| value * scale)
            .collect::<Vec<_>>();
        let scaled_parameters = parameters
            .iter()
            .zip(&scales)
            .map(|(value, scale)| value / scale)
            .collect::<Vec<_>>();
        if scaled_step_norm
            <= config.step_tolerance * (norm(&scaled_parameters) + config.step_tolerance)
        {
            termination = TerminationReason::StepConverged;
            break;
        }
        let trust = matches!(
            used,
            LeastSquaresMethod::DogLeg | LeastSquaresMethod::LevenbergMarquardt
        );
        let (candidate, next_residual, next_evaluation, accepted) = if trust {
            evaluate_step(&parameters, &physical_step, cost, &residual, config)?
        } else {
            line_search(
                &parameters,
                &physical_step,
                &physical_gradient,
                cost,
                &residual,
                config,
            )?
        };
        let reduction = cost - next_evaluation.cost;
        if trust {
            let ratio = reduction / predicted_reduction(&gradient, &normal, &scaled_step);
            if used == LeastSquaresMethod::DogLeg {
                if ratio < 0.25 {
                    radius *= 0.25;
                } else if ratio > 0.75 && scaled_step_norm >= radius * 0.9 {
                    radius = (radius * 2.0).min(config.max_step.max(radius));
                }
            } else if ratio > 0.0 {
                damping = (damping * 0.4).max(1.0e-14);
            } else {
                damping = (damping * 4.0).min(1.0e14);
            }
        }
        history.push(IterationRecord {
            iteration,
            cost: next_evaluation.cost,
            residual_norm: next_evaluation.norm,
            gradient_norm,
            step_norm: scaled_step_norm,
            accepted,
            method: used,
            hessian_source,
            selection_reason: decision.reason,
            linear_rank: final_rank,
            linear_condition_estimate: final_condition,
        });
        if accepted {
            let previous_cost = cost;
            parameters = candidate;
            residual_value = next_residual;
            residual_evaluation = next_evaluation;
            cost = residual_evaluation.cost;
            jacobian_value = jacobian(&parameters)?;
            accepted_steps += 1;
            if !valid_problem(&parameters, &residual_value, &jacobian_value) {
                termination = TerminationReason::InvalidProblem;
                break;
            }
            if residual_evaluation.norm <= config.residual_tolerance {
                termination = TerminationReason::ResidualConverged;
                break;
            }
            if reduction.abs() <= config.cost_tolerance * previous_cost.abs().max(f64::MIN_POSITIVE)
            {
                termination = TerminationReason::CostConverged;
                break;
            }
        } else {
            rejected_steps += 1;
            damping = (damping * 4.0).min(1.0e14);
            radius *= 0.25;
        }
    }
    let iterations = history.len();
    let mut result = result(
        parameters,
        history,
        ResultState {
            iterations,
            accepted_steps,
            rejected_steps,
            termination,
            rank: final_rank,
            condition: final_condition,
        },
        &residual_evaluation,
    );
    result.sparse_symbolic_analyses = workspace
        .normal
        .symbolic_analysis_count()
        .saturating_sub(counters_start.symbolic_analyses);
    result.sparse_symbolic_reuses = workspace
        .normal
        .symbolic_reuse_count()
        .saturating_sub(counters_start.symbolic_reuses);
    result.block_plan_analyses = workspace
        .normal
        .block_plan_analysis_count()
        .saturating_sub(counters_start.block_plan_analyses);
    result.block_plan_reuses = workspace
        .normal
        .block_plan_reuse_count()
        .saturating_sub(counters_start.block_plan_reuses);
    result.block_schur_solves = workspace
        .normal
        .block_schur_solve_count()
        .saturating_sub(counters_start.block_schur_solves);
    result.block_schur_fallbacks = workspace
        .normal
        .block_schur_fallback_count()
        .saturating_sub(counters_start.block_schur_fallbacks);
    result.exact_hessian_evaluations = exact_hessian_evaluations;
    result.finite_difference_hessian_evaluations = finite_difference_hessian_evaluations;
    Ok(result)
}

struct StepContext<'a> {
    x: &'a [f64],
    jacobian_times_gradient: Vec<f64>,
    gradient: &'a [f64],
    normal: &'a NormalEquationMatrix,
    newton_hessian: Option<NormalEquationMatrix>,
    damping: f64,
    radius: f64,
    config: &'a LeastSquaresConfig,
    scales: &'a [f64],
    workspace: &'a mut NormalEquationWorkspace,
}
fn compute_step<F, J, M, E>(
    method: LeastSquaresMethod,
    mut context: StepContext<'_>,
    residual: &F,
    jacobian: &J,
) -> Result<(Option<Vec<f64>>, LeastSquaresMethod), E>
where
    F: Fn(&[f64]) -> Result<Vec<f64>, E>,
    J: Fn(&[f64]) -> Result<M, E>,
    M: JacobianMatrix,
{
    let step = match method {
        LeastSquaresMethod::Newton => newton_step(&mut context, residual, jacobian)?,
        LeastSquaresMethod::GaussNewton => gauss_newton(
            context.normal,
            context.gradient,
            context.config.regularization,
            context.workspace,
        ),
        LeastSquaresMethod::LevenbergMarquardt => levenberg_marquardt(
            context.normal,
            context.gradient,
            context.damping,
            context.config.regularization,
            context.workspace,
        ),
        LeastSquaresMethod::DogLeg | LeastSquaresMethod::Auto => dog_leg(
            &context.jacobian_times_gradient,
            context.normal,
            context.gradient,
            context.radius,
            context.config.regularization,
            context.workspace,
        ),
        LeastSquaresMethod::GradientDescent => Some(gradient_step(context.gradient)),
        // 分层方法需要多级残差契约，不能通过普通最小二乘入口显式请求。
        LeastSquaresMethod::Hierarchical => None,
    };
    Ok((step, method))
}
fn newton_step<F, J, M, E>(
    context: &mut StepContext<'_>,
    residual: &F,
    jacobian: &J,
) -> Result<Option<Vec<f64>>, E>
where
    F: Fn(&[f64]) -> Result<Vec<f64>, E>,
    J: Fn(&[f64]) -> Result<M, E>,
    M: JacobianMatrix,
{
    if let Some(hessian) = context.newton_hessian.as_ref() {
        let right_hand_side = context
            .gradient
            .iter()
            .map(|value| -*value)
            .collect::<Vec<_>>();
        let diagonal_shift = alloc::vec![context.config.regularization; context.x.len()];
        return Ok(hessian.solve_shifted_indefinite(
            &right_hand_side,
            &diagonal_shift,
            context.workspace,
        ));
    }
    let origin = alloc::vec![0.0; context.x.len()];
    let report = try_finite_difference_hessian(
        &origin,
        |scaled_delta| {
            let shifted = context
                .x
                .iter()
                .zip(context.scales)
                .zip(scaled_delta)
                .map(|((value, scale), delta)| value + scale * delta)
                .collect::<Vec<_>>();
            let shifted_residual = residual(&shifted)?;
            let shifted_jacobian = jacobian(&shifted)?;
            if !valid_problem(&shifted, &shifted_residual, &shifted_jacobian) {
                return Ok(alloc::vec![f64::NAN; context.x.len()]);
            }
            let Some(evaluation) = loss::evaluate(
                &shifted_residual,
                context.config.residual_scales.as_deref(),
                context.config.robust_loss,
            ) else {
                return Ok(alloc::vec![f64::NAN; context.x.len()]);
            };
            let weighted = shifted_residual
                .iter()
                .zip(evaluation.metric)
                .map(|(value, metric)| value * metric)
                .collect::<Vec<_>>();
            Ok(scale_gradient(
                &shifted_jacobian.gradient(&weighted),
                context.scales,
            ))
        },
        FiniteDifferenceOptions {
            absolute_step: context.config.finite_difference_step.max(1.0e-12),
            relative_step: 0.0,
            scheme: FiniteDifferenceScheme::Central,
        },
    );
    let report = match report {
        Ok(report) => report,
        Err(FiniteDifferenceEvaluationError::Evaluation(error)) => return Err(error),
        Err(FiniteDifferenceEvaluationError::FiniteDifference(_)) => return Ok(None),
    };
    let mut hessian = report.hessian.to_rows();
    regularize(&mut hessian, context.config.regularization);
    Ok(solve(
        hessian,
        context.gradient.iter().map(|value| -*value).collect(),
    ))
}

fn scale_gradient(gradient: &[f64], scales: &[f64]) -> Vec<f64> {
    gradient
        .iter()
        .zip(scales)
        .map(|(value, scale)| value * scale)
        .collect()
}
fn line_search<F, E>(
    x: &[f64],
    step: &[f64],
    gradient: &[f64],
    cost: f64,
    residual: &F,
    config: &LeastSquaresConfig,
) -> Result<(Vec<f64>, Vec<f64>, ResidualEvaluation, bool), E>
where
    F: Fn(&[f64]) -> Result<Vec<f64>, E>,
{
    let slope = dot(gradient, step);
    let mut scale = 1.0;
    for _ in 0..20 {
        let scaled = step.iter().map(|value| value * scale).collect::<Vec<_>>();
        let evaluation = evaluate_step(x, &scaled, cost, residual, config)?;
        if evaluation.2.cost <= cost + 1.0e-4 * scale * slope {
            return Ok(evaluation);
        }
        scale *= 0.5;
    }
    evaluate_step(x, &[], cost, residual, config)
}
fn evaluate_step<F, E>(
    x: &[f64],
    step: &[f64],
    cost: f64,
    residual: &F,
    config: &LeastSquaresConfig,
) -> Result<(Vec<f64>, Vec<f64>, ResidualEvaluation, bool), E>
where
    F: Fn(&[f64]) -> Result<Vec<f64>, E>,
{
    let candidate = if step.is_empty() {
        x.to_vec()
    } else {
        x.iter()
            .zip(step)
            .map(|(value, delta)| value + delta)
            .collect()
    };
    let next = residual(&candidate)?;
    let evaluation = loss::evaluate(&next, config.residual_scales.as_deref(), config.robust_loss)
        .unwrap_or(ResidualEvaluation {
            cost: f64::INFINITY,
            norm: f64::INFINITY,
            metric: alloc::vec![f64::NAN;next.len()],
        });
    let accepted = evaluation.cost.is_finite() && evaluation.cost < cost;
    Ok((candidate, next, evaluation, accepted))
}
fn valid_problem<M: JacobianMatrix>(x: &[f64], residual: &[f64], jacobian: &M) -> bool {
    x.iter().all(|value| value.is_finite())
        && residual.iter().all(|value| value.is_finite())
        && jacobian.rows() == residual.len()
        && jacobian.columns() == x.len()
        && jacobian.is_finite()
}
fn valid_config(config: &LeastSquaresConfig, dimension: usize, residuals: usize) -> bool {
    config.robust_loss.is_valid()
        && config.parameter_scales.as_ref().is_none_or(|values| {
            values.len() == dimension
                && values.iter().all(|value| value.is_finite() && *value > 0.0)
        })
        && config.residual_scales.as_ref().is_none_or(|values| {
            values.len() == residuals
                && values.iter().all(|value| value.is_finite() && *value > 0.0)
        })
}
struct ResultState {
    iterations: usize,
    accepted_steps: usize,
    rejected_steps: usize,
    termination: TerminationReason,
    rank: usize,
    condition: f64,
}

fn result(
    parameters: Vec<f64>,
    history: Vec<IterationRecord>,
    state: ResultState,
    evaluation: &ResidualEvaluation,
) -> LeastSquaresResult {
    LeastSquaresResult {
        parameters,
        residual_norm: evaluation.norm,
        cost: evaluation.cost,
        iterations: state.iterations,
        accepted_steps: state.accepted_steps,
        rejected_steps: state.rejected_steps,
        termination: state.termination,
        history,
        final_linear_rank: state.rank,
        final_condition_estimate: state.condition,
        sparse_symbolic_analyses: 0,
        sparse_symbolic_reuses: 0,
        block_plan_analyses: 0,
        block_plan_reuses: 0,
        block_schur_solves: 0,
        block_schur_fallbacks: 0,
        exact_hessian_evaluations: 0,
        finite_difference_hessian_evaluations: 0,
    }
}
fn invalid(parameters: Vec<f64>, residual: &[f64]) -> LeastSquaresResult {
    let evaluation = ResidualEvaluation {
        cost: 0.5 * dot(residual, residual),
        norm: norm(residual),
        metric: Vec::new(),
    };
    result(
        parameters,
        Vec::new(),
        ResultState {
            iterations: 0,
            accepted_steps: 0,
            rejected_steps: 0,
            termination: TerminationReason::InvalidProblem,
            rank: 0,
            condition: f64::INFINITY,
        },
        &evaluation,
    )
}
fn infallible(result: Result<LeastSquaresResult, Infallible>) -> LeastSquaresResult {
    match result {
        Ok(value) => value,
        Err(error) => match error {},
    }
}
