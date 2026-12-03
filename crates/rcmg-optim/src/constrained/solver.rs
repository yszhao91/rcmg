//! SQP 与增广拉格朗日统一求解引擎。

use alloc::{vec, vec::Vec};
use rcmg_linalg::DenseMatrix;

use super::linear::{
    LinearizedConstraint, bfgs_update, identity, infinity_norm, norm, solve_hessian, solve_kkt,
};
use super::{
    ConstrainedConfig, ConstrainedEvaluation, ConstrainedIteration, ConstrainedMethod,
    ConstrainedProblem, ConstrainedResult, ConstrainedSolveError, ConstrainedTermination,
    VariableBounds,
};

/// 求解一般非线性等式、不等式与边界约束问题。
pub fn solve_constrained<P: ConstrainedProblem>(
    problem: &P,
    initial_variables: &[f64],
    bounds: &VariableBounds,
    config: &ConstrainedConfig,
) -> Result<ConstrainedResult, ConstrainedSolveError> {
    let count = problem.variable_count();
    if count == 0
        || initial_variables.len() != count
        || initial_variables.iter().any(|value| !value.is_finite())
        || !bounds.validate(count)
        || !config.valid()
    {
        return Err(ConstrainedSolveError::InvalidProblem);
    }
    let mut variables = initial_variables.to_vec();
    bounds.project(&mut variables);
    match config.method {
        ConstrainedMethod::SequentialQuadraticProgramming => {
            solve_sqp(problem, variables, bounds, config)
        }
        ConstrainedMethod::AugmentedLagrangian => {
            solve_augmented(problem, variables, bounds, config)
        }
    }
}

fn solve_sqp<P: ConstrainedProblem>(
    problem: &P,
    mut variables: Vec<f64>,
    bounds: &VariableBounds,
    config: &ConstrainedConfig,
) -> Result<ConstrainedResult, ConstrainedSolveError> {
    let mut evaluation = evaluate(problem, &variables)?;
    let mut equality_multipliers = vec![0.0; evaluation.equality_values().len()];
    let mut inequality_multipliers = vec![0.0; evaluation.inequality_values().len()];
    let mut hessian = identity(variables.len());
    let mut history = Vec::new();
    for iteration in 0..config.max_iterations {
        let lagrangian =
            lagrangian_gradient(&evaluation, &equality_multipliers, &inequality_multipliers);
        let current_feasibility = measure_feasibility(&evaluation, &variables, bounds);
        let gradient_norm = infinity_norm(&lagrangian);
        if current_feasibility <= config.feasibility_tolerance
            && gradient_norm <= config.gradient_tolerance
        {
            return Ok(result(
                variables,
                evaluation,
                equality_multipliers,
                inequality_multipliers,
                history,
                ConstrainedTermination::Converged,
                bounds,
            ));
        }
        let (rows, kinds) = active_constraints(
            &evaluation,
            &variables,
            bounds,
            &inequality_multipliers,
            config.active_set_tolerance,
        );
        let linear = solve_kkt(
            &hessian,
            evaluation.objective_gradient(),
            &rows,
            config.regularization,
        )
        .map_err(|_| ConstrainedSolveError::LinearSolveFailed)?;
        let values = linear.solution.as_slice();
        let step = values[..variables.len()].to_vec();
        let step_norm = norm(&step);
        if step_norm <= config.step_tolerance {
            return Ok(result(
                variables,
                evaluation,
                equality_multipliers,
                inequality_multipliers,
                history,
                ConstrainedTermination::StepConverged,
                bounds,
            ));
        }
        let (next_variables, next_evaluation, scale) = line_search(
            problem,
            &variables,
            &step,
            bounds,
            merit(&evaluation, &variables, bounds, config.merit_penalty),
            config,
            |value, point| merit(value, point, bounds, config.merit_penalty),
        )?;
        equality_multipliers.fill(0.0);
        inequality_multipliers.fill(0.0);
        for (offset, kind) in kinds.iter().enumerate() {
            let multiplier = values[variables.len() + offset];
            match *kind {
                RowKind::Equality(index) => equality_multipliers[index] = multiplier,
                RowKind::Inequality(index) => inequality_multipliers[index] = multiplier.max(0.0),
                RowKind::Bound => {}
            }
        }
        // BFGS 割线向量必须比较同一组新乘子下的两端梯度；混用旧乘子会把
        // 乘子更新误判为曲率，进而使 Hessian 在数轮内病态。
        let old_lagrangian =
            lagrangian_gradient(&evaluation, &equality_multipliers, &inequality_multipliers);
        let next_lagrangian = lagrangian_gradient(
            &next_evaluation,
            &equality_multipliers,
            &inequality_multipliers,
        );
        let accepted_step = subtract(&next_variables, &variables);
        bfgs_update(
            &mut hessian,
            &accepted_step,
            &subtract(&next_lagrangian, &old_lagrangian),
            config.regularization,
        );
        history.push(ConstrainedIteration {
            iteration,
            objective: evaluation.objective(),
            feasibility: current_feasibility,
            gradient_norm,
            step_norm,
            step_scale: scale,
            penalty: config.merit_penalty,
            active_inequalities: kinds
                .iter()
                .filter(|kind| matches!(kind, RowKind::Inequality(_)))
                .count(),
            linear_rank: linear.rank,
            linear_condition_estimate: linear.pivot_condition_estimate,
        });
        variables = next_variables;
        evaluation = next_evaluation;
    }
    Ok(result(
        variables,
        evaluation,
        equality_multipliers,
        inequality_multipliers,
        history,
        ConstrainedTermination::MaxIterations,
        bounds,
    ))
}

fn solve_augmented<P: ConstrainedProblem>(
    problem: &P,
    mut variables: Vec<f64>,
    bounds: &VariableBounds,
    config: &ConstrainedConfig,
) -> Result<ConstrainedResult, ConstrainedSolveError> {
    let mut evaluation = evaluate(problem, &variables)?;
    let mut equality_multipliers = vec![0.0; evaluation.equality_values().len()];
    let mut inequality_multipliers = vec![0.0; evaluation.inequality_values().len()];
    let mut penalty = config.initial_penalty;
    let mut hessian = identity(variables.len());
    let mut history = Vec::new();
    let mut outer_feasibility = measure_feasibility(&evaluation, &variables, bounds);
    let mut inner_gradient_tolerance = penalty.sqrt().recip().max(config.gradient_tolerance);
    for iteration in 0..config.max_iterations {
        let gradient = augmented_gradient(
            &evaluation,
            &equality_multipliers,
            &inequality_multipliers,
            penalty,
        );
        let current_feasibility = measure_feasibility(&evaluation, &variables, bounds);
        let gradient_norm = infinity_norm(&projected_gradient(&gradient, &variables, bounds));
        if current_feasibility <= config.feasibility_tolerance
            && gradient_norm <= config.gradient_tolerance
        {
            return Ok(result(
                variables,
                evaluation,
                equality_multipliers,
                inequality_multipliers,
                history,
                ConstrainedTermination::Converged,
                bounds,
            ));
        }
        let linear = match solve_hessian(&hessian, &gradient, config.regularization) {
            Ok(report) => report,
            Err(()) => {
                // 拟牛顿模型病态时执行标准重置；只影响原本无法求解的路径，
                // 重置后仍失败则保留明确的线性求解错误。
                hessian = identity(variables.len());
                solve_hessian(&hessian, &gradient, config.regularization)
                    .map_err(|_| ConstrainedSolveError::LinearSolveFailed)?
            }
        };
        let step = linear.solution.as_slice().to_vec();
        let step_norm = norm(&step);
        if step_norm <= config.step_tolerance {
            return Ok(result(
                variables,
                evaluation,
                equality_multipliers,
                inequality_multipliers,
                history,
                ConstrainedTermination::StepConverged,
                bounds,
            ));
        }
        let current_value = augmented_value(
            &evaluation,
            &equality_multipliers,
            &inequality_multipliers,
            penalty,
        );
        let search = |direction: &[f64]| {
            line_search(
                problem,
                &variables,
                direction,
                bounds,
                current_value,
                config,
                |value, _| {
                    augmented_value(
                        value,
                        &equality_multipliers,
                        &inequality_multipliers,
                        penalty,
                    )
                },
            )
        };
        let (next_variables, next_evaluation, scale) = match search(&step) {
            Ok(accepted) => accepted,
            Err(ConstrainedSolveError::LineSearchFailed) => {
                // 病态拟牛顿方向不下降时，退回增广目标的最速下降方向。
                // 该回退只覆盖原本失败的路径，并同步重置曲率模型。
                hessian = identity(variables.len());
                let gradient_step = gradient.iter().map(|value| -*value).collect::<Vec<_>>();
                search(&gradient_step)?
            }
            Err(error) => return Err(error),
        };
        let next_gradient = augmented_gradient(
            &next_evaluation,
            &equality_multipliers,
            &inequality_multipliers,
            penalty,
        );
        let accepted_step = subtract(&next_variables, &variables);
        bfgs_update(
            &mut hessian,
            &accepted_step,
            &subtract(&next_gradient, &gradient),
            config.regularization,
        );
        let next_feasibility = measure_feasibility(&next_evaluation, &next_variables, bounds);
        let next_inner_gradient_norm =
            infinity_norm(&projected_gradient(&next_gradient, &next_variables, bounds));
        if next_inner_gradient_norm <= inner_gradient_tolerance {
            // 增广拉格朗日必须先在固定乘子和罚因子下完成内层极小化，才能
            // 更新外层乘子。逐准牛顿步更新会混合不同目标的曲率并放大乘子。
            for (multiplier, value) in equality_multipliers
                .iter_mut()
                .zip(next_evaluation.equality_values())
            {
                *multiplier += penalty * value;
            }
            for (multiplier, value) in inequality_multipliers
                .iter_mut()
                .zip(next_evaluation.inequality_values())
            {
                *multiplier = (*multiplier + penalty * value).max(0.0);
            }
            if next_feasibility > config.feasibility_tolerance
                && next_feasibility > outer_feasibility * 0.5
            {
                penalty *= config.penalty_growth;
            }
            outer_feasibility = next_feasibility;
            inner_gradient_tolerance = penalty.sqrt().recip().max(config.gradient_tolerance);
            // 乘子或罚因子改变后是新的增广目标，旧 BFGS 曲率不可复用。
            hessian = identity(variables.len());
        }
        history.push(ConstrainedIteration {
            iteration,
            objective: evaluation.objective(),
            feasibility: current_feasibility,
            gradient_norm,
            step_norm,
            step_scale: scale,
            penalty,
            active_inequalities: inequality_multipliers
                .iter()
                .filter(|value| **value > 0.0)
                .count(),
            linear_rank: linear.rank,
            linear_condition_estimate: linear.pivot_condition_estimate,
        });
        variables = next_variables;
        evaluation = next_evaluation;
    }
    Ok(result(
        variables,
        evaluation,
        equality_multipliers,
        inequality_multipliers,
        history,
        ConstrainedTermination::MaxIterations,
        bounds,
    ))
}

#[derive(Clone, Copy)]
enum RowKind {
    Equality(usize),
    Inequality(usize),
    Bound,
}

fn active_constraints(
    evaluation: &ConstrainedEvaluation,
    variables: &[f64],
    bounds: &VariableBounds,
    inequality_multipliers: &[f64],
    tolerance: f64,
) -> (Vec<LinearizedConstraint>, Vec<RowKind>) {
    let mut rows = Vec::new();
    let mut kinds = Vec::new();
    for (index, value) in evaluation.equality_values().iter().copied().enumerate() {
        rows.push(LinearizedConstraint {
            value,
            gradient: matrix_row(evaluation.equality_jacobian(), index),
        });
        kinds.push(RowKind::Equality(index));
    }
    for (index, value) in evaluation.inequality_values().iter().copied().enumerate() {
        if value >= -tolerance || inequality_multipliers[index] > 0.0 {
            rows.push(LinearizedConstraint {
                value,
                gradient: matrix_row(evaluation.inequality_jacobian(), index),
            });
            kinds.push(RowKind::Inequality(index));
        }
    }
    for index in 0..variables.len() {
        if bounds.lower[index].is_finite() && variables[index] - bounds.lower[index] <= tolerance {
            let mut gradient = vec![0.0; variables.len()];
            gradient[index] = -1.0;
            rows.push(LinearizedConstraint {
                value: bounds.lower[index] - variables[index],
                gradient,
            });
            kinds.push(RowKind::Bound);
        }
        if bounds.upper[index].is_finite() && bounds.upper[index] - variables[index] <= tolerance {
            let mut gradient = vec![0.0; variables.len()];
            gradient[index] = 1.0;
            rows.push(LinearizedConstraint {
                value: variables[index] - bounds.upper[index],
                gradient,
            });
            kinds.push(RowKind::Bound);
        }
    }
    (rows, kinds)
}

fn line_search<P: ConstrainedProblem, F: Fn(&ConstrainedEvaluation, &[f64]) -> f64>(
    problem: &P,
    variables: &[f64],
    step: &[f64],
    bounds: &VariableBounds,
    current_value: f64,
    config: &ConstrainedConfig,
    value: F,
) -> Result<(Vec<f64>, ConstrainedEvaluation, f64), ConstrainedSolveError> {
    let mut scale = 1.0;
    while scale >= config.minimum_step_scale {
        let mut trial = variables
            .iter()
            .zip(step)
            .map(|(x, p)| x + scale * p)
            .collect::<Vec<_>>();
        bounds.project(&mut trial);
        if let Ok(evaluation) = problem.evaluate(&trial) {
            let candidate = value(&evaluation, &trial);
            // 边界投影可能截断甚至改变候选位移，Armijo 条件必须基于实际
            // 投影方向，而不是投影前的完整步长，否则会要求无法达到的下降量。
            let projected_direction_norm_squared = trial
                .iter()
                .zip(variables)
                .map(|(candidate, current)| ((candidate - current) / scale).powi(2))
                .sum::<f64>();
            let directional = -projected_direction_norm_squared;
            if candidate.is_finite()
                && candidate <= current_value + config.armijo * scale * directional
            {
                return Ok((trial, evaluation, scale));
            }
        }
        scale *= config.line_search_contraction;
    }
    Err(ConstrainedSolveError::LineSearchFailed)
}

fn evaluate<P: ConstrainedProblem>(
    problem: &P,
    variables: &[f64],
) -> Result<ConstrainedEvaluation, ConstrainedSolveError> {
    let evaluation = problem
        .evaluate(variables)
        .map_err(|_| ConstrainedSolveError::EvaluationFailed)?;
    if evaluation.objective_gradient().len() != variables.len() {
        Err(ConstrainedSolveError::InvalidProblem)
    } else {
        Ok(evaluation)
    }
}
fn matrix_row(matrix: &DenseMatrix, row: usize) -> Vec<f64> {
    (0..matrix.columns())
        .map(|column| matrix[(row, column)])
        .collect()
}
fn lagrangian_gradient(e: &ConstrainedEvaluation, eq: &[f64], ineq: &[f64]) -> Vec<f64> {
    let mut g = e.objective_gradient().to_vec();
    for (row, m) in eq.iter().enumerate() {
        for (column, component) in g.iter_mut().enumerate() {
            *component += m * e.equality_jacobian()[(row, column)];
        }
    }
    for (row, m) in ineq.iter().enumerate() {
        for (column, component) in g.iter_mut().enumerate() {
            *component += m * e.inequality_jacobian()[(row, column)];
        }
    }
    g
}
fn augmented_gradient(
    e: &ConstrainedEvaluation,
    eq: &[f64],
    ineq: &[f64],
    penalty: f64,
) -> Vec<f64> {
    let mut g = e.objective_gradient().to_vec();
    for (row, (m, c)) in eq.iter().zip(e.equality_values()).enumerate() {
        let w = m + penalty * c;
        for (column, component) in g.iter_mut().enumerate() {
            *component += w * e.equality_jacobian()[(row, column)];
        }
    }
    for (row, (m, c)) in ineq.iter().zip(e.inequality_values()).enumerate() {
        let w = (m + penalty * c).max(0.0);
        for (column, component) in g.iter_mut().enumerate() {
            *component += w * e.inequality_jacobian()[(row, column)];
        }
    }
    g
}
fn augmented_value(e: &ConstrainedEvaluation, eq: &[f64], ineq: &[f64], penalty: f64) -> f64 {
    e.objective()
        + eq.iter()
            .zip(e.equality_values())
            .map(|(m, c)| m * c + 0.5 * penalty * c * c)
            .sum::<f64>()
        + ineq
            .iter()
            .zip(e.inequality_values())
            .map(|(m, c)| ((m + penalty * c).max(0.0).powi(2) - m * m) / (2.0 * penalty))
            .sum::<f64>()
}
fn measure_feasibility(
    e: &ConstrainedEvaluation,
    variables: &[f64],
    bounds: &VariableBounds,
) -> f64 {
    let equality = e
        .equality_values()
        .iter()
        .map(|v| v.abs())
        .fold(0.0, f64::max);
    let inequality = e
        .inequality_values()
        .iter()
        .map(|v| v.max(0.0))
        .fold(0.0, f64::max);
    let bound = variables
        .iter()
        .enumerate()
        .map(|(i, v)| {
            (bounds.lower[i] - v)
                .max(0.0)
                .max((v - bounds.upper[i]).max(0.0))
        })
        .fold(0.0, f64::max);
    equality.max(inequality).max(bound)
}
fn merit(
    e: &ConstrainedEvaluation,
    variables: &[f64],
    bounds: &VariableBounds,
    penalty: f64,
) -> f64 {
    e.objective()
        + penalty
            * (e.equality_values().iter().map(|v| v.abs()).sum::<f64>()
                + e.inequality_values()
                    .iter()
                    .map(|v| v.max(0.0))
                    .sum::<f64>()
                + variables
                    .iter()
                    .enumerate()
                    .map(|(i, v)| (bounds.lower[i] - v).max(0.0) + (v - bounds.upper[i]).max(0.0))
                    .sum::<f64>())
}
fn subtract(first: &[f64], second: &[f64]) -> Vec<f64> {
    first.iter().zip(second).map(|(a, b)| a - b).collect()
}
fn projected_gradient(gradient: &[f64], variables: &[f64], bounds: &VariableBounds) -> Vec<f64> {
    gradient
        .iter()
        .zip(variables)
        .enumerate()
        .map(|(index, (component, variable))| {
            let blocked_by_lower = *variable <= bounds.lower[index] && *component > 0.0;
            let blocked_by_upper = *variable >= bounds.upper[index] && *component < 0.0;
            if blocked_by_lower || blocked_by_upper {
                0.0
            } else {
                *component
            }
        })
        .collect()
}
fn result(
    variables: Vec<f64>,
    evaluation: ConstrainedEvaluation,
    equality_multipliers: Vec<f64>,
    inequality_multipliers: Vec<f64>,
    history: Vec<ConstrainedIteration>,
    termination: ConstrainedTermination,
    bounds: &VariableBounds,
) -> ConstrainedResult {
    let gradient = infinity_norm(&lagrangian_gradient(
        &evaluation,
        &equality_multipliers,
        &inequality_multipliers,
    ));
    let complementarity = inequality_multipliers
        .iter()
        .zip(evaluation.inequality_values())
        .map(|(m, c)| (m * c).abs())
        .fold(0.0, f64::max);
    ConstrainedResult {
        objective: evaluation.objective(),
        feasibility: measure_feasibility(&evaluation, &variables, bounds),
        gradient_norm: gradient,
        variables,
        equality_multipliers,
        inequality_multipliers,
        complementarity,
        termination,
        history,
    }
}
