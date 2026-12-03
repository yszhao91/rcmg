use alloc::vec::Vec;

use super::{
    BdfOrder, DaeLinearSolver, DaeOptions, DaeSample, DaeSolution, DaeSolveError, DaeSystem,
};

/// 求解残差形式的隐式 DAE。
///
/// 一阶模式采用后向欧拉；二阶模式首步采用后向欧拉，随后在等步长区间使用
/// BDF2。末尾缩短步长时自动回退到一阶，避免错误套用等步长系数。
pub fn solve_bdf<S, L>(
    system: &mut S,
    linear_solver: &mut L,
    start_time: f64,
    initial_state: &[f64],
    initial_derivative: &[f64],
    end_time: f64,
    options: DaeOptions,
) -> Result<DaeSolution, DaeSolveError<S::Error, L::Error>>
where
    S: DaeSystem,
    L: DaeLinearSolver,
{
    validate(
        start_time,
        initial_state,
        initial_derivative,
        end_time,
        options,
    )?;
    let initial_residual = system
        .residual(start_time, initial_state, initial_derivative)
        .map_err(DaeSolveError::System)?;
    check_vector(&initial_residual, initial_state.len())?;
    let initial_norm = scaled_norm(&initial_residual, initial_state, options);
    if options.require_consistent_initial_state && initial_norm > 1.0 {
        return Err(DaeSolveError::InconsistentInitialState {
            residual_norm: initial_norm,
        });
    }

    let mut solution = DaeSolution {
        samples: alloc::vec![DaeSample {
            time: start_time,
            state: initial_state.to_vec(),
            derivative: initial_derivative.to_vec(),
            newton_iterations: 0,
            residual_norm: initial_norm,
        }],
        total_newton_iterations: 0,
        damped_steps: 0,
    };
    if start_time == end_time {
        return Ok(solution);
    }

    let direction = (end_time - start_time).signum();
    let mut time = start_time;
    let mut state = initial_state.to_vec();
    let mut derivative = initial_derivative.to_vec();
    let mut previous_state: Option<Vec<f64>> = None;
    let mut previous_step: Option<f64> = None;

    for _ in 0..options.maximum_steps {
        if direction * (end_time - time) <= 0.0 {
            return Ok(solution);
        }
        let mut step = direction * options.step_size;
        if direction * (time + step - end_time) > 0.0 {
            step = end_time - time;
        }
        let next_time = time + step;
        let use_second_order = options.order == BdfOrder::Two
            && previous_state.is_some()
            && previous_step.is_some_and(|value| nearly_equal(value, step));
        let (factor, constant) =
            derivative_formula(&state, previous_state.as_deref(), step, use_second_order);
        let mut candidate = state
            .iter()
            .zip(&derivative)
            .map(|(value, rate)| value + step * rate)
            .collect::<Vec<_>>();
        let correction = correct_step(
            system,
            linear_solver,
            next_time,
            &mut candidate,
            &constant,
            factor,
            options,
        )?;
        let next_derivative = affine_derivative(&candidate, &constant, factor);
        check_vector(&next_derivative, state.len())?;

        previous_state = Some(state);
        previous_step = Some(step);
        state = candidate;
        derivative = next_derivative;
        time = next_time;
        solution.total_newton_iterations += correction.iterations;
        if correction.damped {
            solution.damped_steps += 1;
        }
        solution.samples.push(DaeSample {
            time,
            state: state.clone(),
            derivative: derivative.clone(),
            newton_iterations: correction.iterations,
            residual_norm: correction.residual_norm,
        });
    }
    Err(DaeSolveError::MaximumSteps)
}

/// 单个隐式时间步的牛顿校正结果。
struct StepCorrection {
    iterations: usize,
    residual_norm: f64,
    damped: bool,
}

fn correct_step<S, L>(
    system: &mut S,
    linear_solver: &mut L,
    time: f64,
    state: &mut Vec<f64>,
    derivative_constant: &[f64],
    derivative_factor: f64,
    options: DaeOptions,
) -> Result<StepCorrection, DaeSolveError<S::Error, L::Error>>
where
    S: DaeSystem,
    L: DaeLinearSolver,
{
    let mut damped = false;
    for iteration in 1..=options.maximum_newton_iterations {
        let derivative = affine_derivative(state, derivative_constant, derivative_factor);
        let residual = system
            .residual(time, state, &derivative)
            .map_err(DaeSolveError::System)?;
        check_vector(&residual, state.len())?;
        let residual_norm = scaled_norm(&residual, state, options);
        if residual_norm <= 1.0 {
            return Ok(StepCorrection {
                iterations: iteration - 1,
                residual_norm,
                damped,
            });
        }
        let jacobian = system
            .effective_jacobian(time, state, &derivative, derivative_factor)
            .map_err(DaeSolveError::System)?;
        let right_hand_side = residual.iter().map(|value| -value).collect::<Vec<_>>();
        let correction = linear_solver
            .solve(jacobian, &right_hand_side)
            .map_err(DaeSolveError::Linear)?;
        check_vector(&correction, state.len())?;

        let correction_norm = scaled_norm(&correction, state, options);
        let mut scale = 1.0;
        let mut accepted = None;
        for _ in 0..=options.maximum_line_search_iterations {
            let trial = state
                .iter()
                .zip(&correction)
                .map(|(value, delta)| value + scale * delta)
                .collect::<Vec<_>>();
            let trial_derivative =
                affine_derivative(&trial, derivative_constant, derivative_factor);
            let trial_residual = system
                .residual(time, &trial, &trial_derivative)
                .map_err(DaeSolveError::System)?;
            check_vector(&trial_residual, state.len())?;
            let trial_norm = scaled_norm(&trial_residual, &trial, options);
            if trial_norm <= residual_norm * (1.0 - options.armijo_coefficient * scale) {
                accepted = Some((trial, trial_norm));
                break;
            }
            scale *= 0.5;
            damped = true;
        }
        let Some((trial, trial_norm)) = accepted else {
            return Err(DaeSolveError::LineSearchFailed {
                time,
                residual_norm,
            });
        };
        *state = trial;
        if trial_norm <= 1.0 || scale * correction_norm <= options.step_tolerance {
            return Ok(StepCorrection {
                iterations: iteration,
                residual_norm: trial_norm,
                damped,
            });
        }
    }
    let derivative = affine_derivative(state, derivative_constant, derivative_factor);
    let residual = system
        .residual(time, state, &derivative)
        .map_err(DaeSolveError::System)?;
    check_vector(&residual, state.len())?;
    Err(DaeSolveError::NewtonDidNotConverge {
        time,
        residual_norm: scaled_norm(&residual, state, options),
    })
}

fn derivative_formula(
    current: &[f64],
    previous: Option<&[f64]>,
    step: f64,
    second_order: bool,
) -> (f64, Vec<f64>) {
    if second_order {
        let previous = previous.expect("二阶 BDF 已验证历史状态存在");
        (
            3.0 / (2.0 * step),
            current
                .iter()
                .zip(previous)
                .map(|(current, previous)| (-4.0 * current + previous) / (2.0 * step))
                .collect(),
        )
    } else {
        (
            1.0 / step,
            current.iter().map(|value| -value / step).collect(),
        )
    }
}

fn affine_derivative(state: &[f64], constant: &[f64], factor: f64) -> Vec<f64> {
    state
        .iter()
        .zip(constant)
        .map(|(value, constant)| factor * value + constant)
        .collect()
}

fn scaled_norm(values: &[f64], state: &[f64], options: DaeOptions) -> f64 {
    let square_sum = values
        .iter()
        .zip(state)
        .map(|(value, state)| {
            let scale = options.absolute_tolerance + options.relative_tolerance * state.abs();
            (value / scale).powi(2)
        })
        .sum::<f64>();
    libm::sqrt(square_sum / values.len().max(1) as f64)
}

fn check_vector<S, L>(values: &[f64], dimension: usize) -> Result<(), DaeSolveError<S, L>> {
    if values.len() != dimension {
        return Err(DaeSolveError::DimensionChanged);
    }
    if values.iter().any(|value| !value.is_finite()) {
        return Err(DaeSolveError::NonFiniteValue);
    }
    Ok(())
}

fn nearly_equal(left: f64, right: f64) -> bool {
    (left - right).abs() <= libm::sqrt(f64::EPSILON) * left.abs().max(right.abs()).max(1.0)
}

fn validate<S, L>(
    start_time: f64,
    state: &[f64],
    derivative: &[f64],
    end_time: f64,
    options: DaeOptions,
) -> Result<(), DaeSolveError<S, L>> {
    let positive = [
        options.step_size,
        options.absolute_tolerance,
        options.relative_tolerance,
        options.step_tolerance,
    ]
    .into_iter()
    .all(|value| value.is_finite() && value > 0.0);
    if !start_time.is_finite()
        || !end_time.is_finite()
        || state.is_empty()
        || state.len() != derivative.len()
        || state
            .iter()
            .chain(derivative)
            .any(|value| !value.is_finite())
        || !positive
        || options.maximum_steps == 0
        || options.maximum_newton_iterations == 0
        || options.maximum_line_search_iterations == 0
        || !options.armijo_coefficient.is_finite()
        || !(0.0..1.0).contains(&options.armijo_coefficient)
    {
        return Err(DaeSolveError::InvalidInput);
    }
    Ok(())
}
