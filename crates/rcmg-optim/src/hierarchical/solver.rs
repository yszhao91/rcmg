//! 零空间分层步长、可行流形回缩与信赖域控制。

use alloc::{vec, vec::Vec};
use rcmg_linalg::{DenseMatrix, DenseSvd, DenseSvdOptions, DenseVector};

use super::{
    HierarchicalConfig, HierarchicalEvaluation, HierarchicalIteration,
    HierarchicalLeastSquaresProblem, HierarchicalResult, HierarchicalSolveError,
    HierarchicalTermination,
};

struct StepModel {
    step: Vec<f64>,
    ranks: Vec<usize>,
    condition: f64,
    predicted_norms: Vec<f64>,
}

/// 在严格优先级下求解非线性最小二乘问题。
pub fn solve_hierarchical<P: HierarchicalLeastSquaresProblem>(
    problem: &P,
    config: &HierarchicalConfig,
) -> Result<HierarchicalResult, HierarchicalSolveError<P::Error>> {
    let count = problem.variable_count();
    let levels = problem.level_count();
    let mut parameters = problem
        .initial_parameters()
        .map_err(HierarchicalSolveError::Evaluation)?;
    if count == 0
        || levels == 0
        || parameters.len() != count
        || parameters.iter().any(|value| !value.is_finite())
        || !config.validate(count)
    {
        return Err(HierarchicalSolveError::InvalidProblem);
    }
    let scales = config
        .parameter_scales
        .clone()
        .unwrap_or_else(|| vec![1.0; count]);
    let mut evaluations = evaluate_all(problem, &parameters, levels, count)?;
    let mut trust_radius = config.initial_trust_radius;
    let mut history = Vec::new();
    let mut accepted_steps = 0;
    let mut rejected_steps = 0;
    let mut last_ranks = vec![0; levels];
    let mut last_condition = f64::INFINITY;
    let mut termination = HierarchicalTermination::MaxIterations;

    for iteration in 0..config.max_iterations {
        let current_norms = residual_norms(&evaluations);
        if current_norms
            .iter()
            .all(|norm| *norm <= config.primary_tolerance)
        {
            termination = HierarchicalTermination::ResidualConverged;
            break;
        }
        let mut model = build_step(&evaluations, &scales, config.rank_tolerance)?;
        last_ranks.clone_from(&model.ranks);
        last_condition = model.condition;
        let raw_norm = norm(&model.step);
        if raw_norm <= config.step_tolerance {
            termination = HierarchicalTermination::StepConverged;
            break;
        }
        if raw_norm > trust_radius {
            scale_in_place(&mut model.step, trust_radius / raw_norm);
            model.predicted_norms = predicted_norms(&evaluations, &scales, &model.step);
        }
        let step_norm = norm(&model.step);
        let trial = add_scaled_step(&parameters, &scales, &model.step);
        let retracted = retract_primary(problem, trial, &scales, trust_radius, config)?;
        let mut accepted = false;
        let mut ratio = 0.0;
        if let Some(candidate) = retracted.as_ref() {
            let candidate_evaluations = evaluate_all(problem, candidate, levels, count)?;
            let candidate_norms = residual_norms(&candidate_evaluations);
            accepted = accepts(&current_norms, &candidate_norms, config.primary_tolerance);
            ratio = reduction_ratio(
                &current_norms,
                &candidate_norms,
                &model.predicted_norms,
                config,
            );
            if accepted {
                parameters.clone_from(candidate);
                evaluations = candidate_evaluations;
                accepted_steps += 1;
            }
        }
        if accepted {
            if ratio > 0.75 && step_norm >= trust_radius * 0.8 {
                trust_radius = (trust_radius * config.trust_grow).min(config.maximum_trust_radius);
            } else if ratio < config.acceptance_ratio {
                trust_radius =
                    (trust_radius * config.trust_shrink).max(config.minimum_trust_radius);
            }
        } else {
            rejected_steps += 1;
            trust_radius *= config.trust_shrink;
        }
        history.push(HierarchicalIteration {
            iteration,
            level_residual_norms: current_norms,
            level_ranks: model.ranks,
            step_norm,
            trust_radius,
            reduction_ratio: ratio,
            accepted,
            retracted: retracted.is_some(),
        });
        if trust_radius < config.minimum_trust_radius {
            termination = HierarchicalTermination::TrustRegionExhausted;
            break;
        }
    }
    Ok(HierarchicalResult {
        level_residual_norms: residual_norms(&evaluations),
        parameters,
        level_ranks: last_ranks,
        condition_estimate: last_condition,
        accepted_steps,
        rejected_steps,
        termination,
        history,
    })
}

fn evaluate_all<P: HierarchicalLeastSquaresProblem>(
    problem: &P,
    parameters: &[f64],
    levels: usize,
    variables: usize,
) -> Result<Vec<HierarchicalEvaluation>, HierarchicalSolveError<P::Error>> {
    let mut result = Vec::with_capacity(levels);
    for level in 0..levels {
        let evaluation = problem
            .evaluate_level(level, parameters)
            .map_err(HierarchicalSolveError::Evaluation)?;
        if evaluation.jacobian().columns() != variables {
            return Err(HierarchicalSolveError::InvalidProblem);
        }
        result.push(evaluation);
    }
    Ok(result)
}

fn build_step<E>(
    evaluations: &[HierarchicalEvaluation],
    scales: &[f64],
    rank_tolerance: f64,
) -> Result<StepModel, HierarchicalSolveError<E>> {
    let variables = scales.len();
    let mut basis = identity(variables);
    let mut step = vec![0.0; variables];
    let mut ranks = Vec::with_capacity(evaluations.len());
    let mut condition = 1.0_f64;
    for evaluation in evaluations {
        if evaluation.residuals().is_empty() || basis.columns() == 0 {
            ranks.push(0);
            continue;
        }
        let jacobian = scaled_jacobian(evaluation.jacobian(), scales);
        let projected = multiply(&jacobian, &basis);
        let decomposition = DenseSvd::decompose(
            &projected,
            DenseSvdOptions {
                relative_tolerance: rank_tolerance,
                maximum_sweeps: 96,
            },
        )
        .map_err(HierarchicalSolveError::LinearAlgebra)?;
        let shifted = multiply_values(&jacobian, &step);
        let rhs = DenseVector::new(
            evaluation
                .residuals()
                .iter()
                .zip(shifted)
                .map(|(residual, linear)| -residual - linear)
                .collect(),
        )
        .map_err(HierarchicalSolveError::LinearAlgebra)?;
        let coordinates = decomposition
            .solve_pseudoinverse(&rhs)
            .map_err(HierarchicalSolveError::LinearAlgebra)?;
        add_product(&mut step, &basis, coordinates.as_slice());
        ranks.push(decomposition.rank());
        condition = condition.max(decomposition.condition_number());
        basis = multiply(&basis, &decomposition.right_null_space());
    }
    Ok(StepModel {
        predicted_norms: predicted_norms(evaluations, scales, &step),
        step,
        ranks,
        condition,
    })
}

fn retract_primary<P: HierarchicalLeastSquaresProblem>(
    problem: &P,
    mut candidate: Vec<f64>,
    scales: &[f64],
    trust_radius: f64,
    config: &HierarchicalConfig,
) -> Result<Option<Vec<f64>>, HierarchicalSolveError<P::Error>> {
    for _ in 0..config.max_retraction_iterations {
        let primary = problem
            .evaluate_level(0, &candidate)
            .map_err(HierarchicalSolveError::Evaluation)?;
        if primary.jacobian().columns() != scales.len() {
            return Err(HierarchicalSolveError::InvalidProblem);
        }
        if infinity_norm(primary.residuals()) <= config.primary_tolerance {
            return Ok(Some(candidate));
        }
        if primary.residuals().is_empty() {
            return Ok(Some(candidate));
        }
        let jacobian = scaled_jacobian(primary.jacobian(), scales);
        let decomposition = DenseSvd::decompose(
            &jacobian,
            DenseSvdOptions {
                relative_tolerance: config.rank_tolerance,
                maximum_sweeps: 96,
            },
        )
        .map_err(HierarchicalSolveError::LinearAlgebra)?;
        let rhs = DenseVector::new(primary.residuals().iter().map(|value| -*value).collect())
            .map_err(HierarchicalSolveError::LinearAlgebra)?;
        let mut correction = decomposition
            .solve_pseudoinverse(&rhs)
            .map_err(HierarchicalSolveError::LinearAlgebra)?
            .into_values();
        let correction_norm = norm(&correction);
        if correction_norm <= config.step_tolerance || decomposition.rank() == 0 {
            return Ok(None);
        }
        let limit = trust_radius.max(config.minimum_trust_radius);
        if correction_norm > limit {
            scale_in_place(&mut correction, limit / correction_norm);
        }
        candidate = add_scaled_step(&candidate, scales, &correction);
    }
    Ok(None)
}

fn accepts(current: &[f64], candidate: &[f64], primary_tolerance: f64) -> bool {
    if current[0] > primary_tolerance {
        return candidate[0] + primary_tolerance * 0.01 < current[0];
    }
    if candidate[0] > primary_tolerance {
        return false;
    }
    lexicographically_improves(&current[1..], &candidate[1..])
}

fn lexicographically_improves(current: &[f64], candidate: &[f64]) -> bool {
    for (before, after) in current.iter().zip(candidate) {
        let tolerance = (before.abs() * 1.0e-10).max(1.0e-13);
        if after < &(before - tolerance) {
            return true;
        }
        if after > &(before + tolerance) {
            return false;
        }
    }
    false
}

fn reduction_ratio(
    current: &[f64],
    candidate: &[f64],
    predicted: &[f64],
    config: &HierarchicalConfig,
) -> f64 {
    let start = usize::from(current[0] <= config.primary_tolerance);
    for level in start..current.len() {
        let predicted_reduction = current[level].powi(2) - predicted[level].powi(2);
        if predicted_reduction > 1.0e-18 {
            return (current[level].powi(2) - candidate[level].powi(2)) / predicted_reduction;
        }
    }
    0.0
}

fn residual_norms(evaluations: &[HierarchicalEvaluation]) -> Vec<f64> {
    evaluations
        .iter()
        .map(|evaluation| norm(evaluation.residuals()))
        .collect()
}

fn predicted_norms(
    evaluations: &[HierarchicalEvaluation],
    scales: &[f64],
    step: &[f64],
) -> Vec<f64> {
    evaluations
        .iter()
        .map(|evaluation| {
            let linear = multiply_values(&scaled_jacobian(evaluation.jacobian(), scales), step);
            norm(
                &evaluation
                    .residuals()
                    .iter()
                    .zip(linear)
                    .map(|(residual, delta)| residual + delta)
                    .collect::<Vec<_>>(),
            )
        })
        .collect()
}

fn scaled_jacobian(jacobian: &DenseMatrix, scales: &[f64]) -> DenseMatrix {
    let mut result = jacobian.clone();
    for row in 0..result.rows() {
        for column in 0..result.columns() {
            result[(row, column)] *= scales[column];
        }
    }
    result
}

fn multiply(left: &DenseMatrix, right: &DenseMatrix) -> DenseMatrix {
    let mut result = DenseMatrix::zeros(left.rows(), right.columns());
    for row in 0..left.rows() {
        for column in 0..right.columns() {
            result[(row, column)] = (0..left.columns())
                .map(|inner| left[(row, inner)] * right[(inner, column)])
                .sum();
        }
    }
    result
}

fn multiply_values(matrix: &DenseMatrix, values: &[f64]) -> Vec<f64> {
    (0..matrix.rows())
        .map(|row| {
            (0..matrix.columns())
                .map(|column| matrix[(row, column)] * values[column])
                .sum()
        })
        .collect()
}

fn add_product(target: &mut [f64], matrix: &DenseMatrix, values: &[f64]) {
    for row in 0..matrix.rows() {
        target[row] += (0..matrix.columns())
            .map(|column| matrix[(row, column)] * values[column])
            .sum::<f64>();
    }
}

fn identity(size: usize) -> DenseMatrix {
    let mut result = DenseMatrix::zeros(size, size);
    for index in 0..size {
        result[(index, index)] = 1.0;
    }
    result
}

fn add_scaled_step(parameters: &[f64], scales: &[f64], step: &[f64]) -> Vec<f64> {
    parameters
        .iter()
        .zip(scales)
        .zip(step)
        .map(|((parameter, scale), delta)| parameter + scale * delta)
        .collect()
}

fn scale_in_place(values: &mut [f64], scale: f64) {
    values.iter_mut().for_each(|value| *value *= scale);
}

fn norm(values: &[f64]) -> f64 {
    values.iter().map(|value| value * value).sum::<f64>().sqrt()
}

fn infinity_norm(values: &[f64]) -> f64 {
    values.iter().map(|value| value.abs()).fold(0.0, f64::max)
}
