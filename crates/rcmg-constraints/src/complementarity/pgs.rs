use super::{BoundedLcpError, BoundedLcpProblem, BoundedLcpSolution, ProjectedGaussSeidelOptions};

/// 使用热启动投影 Gauss-Seidel 求解有界线性互补问题。
pub fn solve_bounded_lcp(
    problem: &BoundedLcpProblem,
    initial: Option<&[f64]>,
    options: ProjectedGaussSeidelOptions,
) -> Result<BoundedLcpSolution, BoundedLcpError> {
    validate_options(options)?;
    let dimension = problem.dimension();
    if initial.is_some_and(|values| values.len() != dimension) {
        return Err(BoundedLcpError::DimensionMismatch);
    }
    let mut variables = match initial {
        Some(values) if values.iter().all(|value| value.is_finite()) => values.to_vec(),
        Some(_) => return Err(BoundedLcpError::InvalidInput),
        None => vec![0.0; dimension],
    };
    for (index, variable) in variables.iter_mut().enumerate() {
        *variable = variable.clamp(problem.lower_bounds()[index], problem.upper_bounds()[index]);
        let diagonal = problem.matrix()[index * dimension + index];
        if diagonal <= options.diagonal_tolerance {
            return Err(BoundedLcpError::InvalidDiagonal { index });
        }
    }

    for iteration in 1..=options.maximum_iterations {
        for row in 0..dimension {
            let residual = problem.bias()[row]
                + (0..dimension)
                    .map(|column| problem.matrix()[row * dimension + column] * variables[column])
                    .sum::<f64>();
            let candidate = variables[row]
                - options.relaxation * residual / problem.matrix()[row * dimension + row];
            variables[row] =
                candidate.clamp(problem.lower_bounds()[row], problem.upper_bounds()[row]);
        }
        let residual = residual(problem, &variables);
        let violation = violation(problem, &variables, &residual, options.tolerance);
        if violation <= options.tolerance {
            return Ok(BoundedLcpSolution {
                variables,
                residual,
                iterations: iteration,
                converged: true,
                complementarity_violation: violation,
            });
        }
    }
    let residual = residual(problem, &variables);
    let violation = violation(problem, &variables, &residual, options.tolerance);
    Ok(BoundedLcpSolution {
        variables,
        residual,
        iterations: options.maximum_iterations,
        converged: false,
        complementarity_violation: violation,
    })
}

fn residual(problem: &BoundedLcpProblem, variables: &[f64]) -> Vec<f64> {
    (0..problem.dimension())
        .map(|row| {
            problem.bias()[row]
                + (0..problem.dimension())
                    .map(|column| {
                        problem.matrix()[row * problem.dimension() + column] * variables[column]
                    })
                    .sum::<f64>()
        })
        .collect()
}

fn violation(
    problem: &BoundedLcpProblem,
    variables: &[f64],
    residual: &[f64],
    tolerance: f64,
) -> f64 {
    (0..problem.dimension())
        .map(|index| {
            let value = variables[index];
            let lower = problem.lower_bounds()[index];
            let upper = problem.upper_bounds()[index];
            let complementarity = if value <= lower + tolerance {
                (-residual[index]).max(0.0)
            } else if value >= upper - tolerance {
                residual[index].max(0.0)
            } else {
                residual[index].abs()
            };
            complementarity
                .max((lower - value).max(0.0))
                .max((value - upper).max(0.0))
        })
        .fold(0.0, f64::max)
}

fn validate_options(options: ProjectedGaussSeidelOptions) -> Result<(), BoundedLcpError> {
    if options.maximum_iterations == 0
        || !options.tolerance.is_finite()
        || options.tolerance <= 0.0
        || !options.relaxation.is_finite()
        || !(0.0..2.0).contains(&options.relaxation)
        || !options.diagonal_tolerance.is_finite()
        || options.diagonal_tolerance <= 0.0
    {
        return Err(BoundedLcpError::InvalidOptions);
    }
    Ok(())
}
