//! Dormand-Prince 5(4) 自适应积分器。

use alloc::{string::ToString, vec::Vec};

use super::{
    OdeEvent, OdeEventOccurrence, OdeOptions, OdeSample, OdeSolution, OdeSolveError, OdeTermination,
};
mod event;
use event::{crossed, locate_event};

/// 使用 Dormand-Prince RK45 积分，可同时定位多个方向事件。
pub fn solve_rk45<F, E>(
    start_time: f64,
    initial_state: &[f64],
    end_time: f64,
    mut derivative: F,
    events: &[&dyn OdeEvent],
    options: OdeOptions,
) -> Result<OdeSolution, OdeSolveError<E>>
where
    F: FnMut(f64, &[f64]) -> Result<Vec<f64>, E>,
{
    validate(start_time, initial_state, end_time, options)?;
    let direction = if end_time >= start_time { 1.0 } else { -1.0 };
    let mut time = start_time;
    let mut state = initial_state.to_vec();
    let mut step = direction * options.initial_step.min(options.maximum_step);
    let mut samples = alloc::vec![OdeSample {
        time,
        state: state.clone()
    }];
    let mut occurrences = Vec::new();
    let (mut accepted, mut rejected) = (0, 0);
    let mut event_values = events
        .iter()
        .map(|event| event.value(time, &state))
        .collect::<Vec<_>>();
    if event_values.iter().any(|value| !value.is_finite()) {
        return Err(OdeSolveError::NonFiniteValue);
    }
    for (index, value) in event_values.iter().enumerate() {
        if *value == 0.0 {
            let occurrence = OdeEventOccurrence {
                event_index: index,
                name: events[index].name().to_string(),
                time,
                state: state.clone(),
                terminal: events[index].terminal(),
            };
            let terminal = occurrence.terminal;
            occurrences.push(occurrence);
            if terminal {
                return Ok(OdeSolution {
                    samples,
                    events: occurrences,
                    accepted_steps: 0,
                    rejected_steps: 0,
                    termination: OdeTermination::TerminalEvent,
                });
            }
        }
    }
    for _ in 0..options.maximum_steps {
        if direction * (end_time - time) <= 0.0 {
            return Ok(OdeSolution {
                samples,
                events: occurrences,
                accepted_steps: accepted,
                rejected_steps: rejected,
                termination: OdeTermination::EndTime,
            });
        }
        if direction * (time + step - end_time) > 0.0 {
            step = end_time - time;
        }
        let attempt = attempt_step(time, &state, step, &mut derivative, options)?;
        if attempt.error_norm <= 1.0 {
            let next_time = time + step;
            let next_state = attempt.state;
            let next_event_values = events
                .iter()
                .map(|event| event.value(next_time, &next_state))
                .collect::<Vec<_>>();
            if next_event_values.iter().any(|value| !value.is_finite()) {
                return Err(OdeSolveError::NonFiniteValue);
            }
            let mut located = Vec::new();
            for index in 0..events.len() {
                if crossed(
                    event_values[index],
                    next_event_values[index],
                    events[index].direction(),
                ) {
                    let (time_at, state_at) = locate_event(
                        events[index],
                        time,
                        &state,
                        &attempt.start_derivative,
                        next_time,
                        &next_state,
                        &attempt.end_derivative,
                        event_values[index],
                        next_event_values[index],
                        options,
                    )?;
                    located.push(OdeEventOccurrence {
                        event_index: index,
                        name: events[index].name().to_string(),
                        time: time_at,
                        state: state_at,
                        terminal: events[index].terminal(),
                    });
                }
            }
            located.sort_by(|left, right| {
                if direction > 0.0 {
                    left.time.total_cmp(&right.time)
                } else {
                    right.time.total_cmp(&left.time)
                }
            });
            if let Some(position) = located.iter().position(|event| event.terminal) {
                let terminal = located.remove(position);
                for event in located.into_iter().filter(|event| {
                    !event.terminal && direction * (event.time - terminal.time) <= 0.0
                }) {
                    occurrences.push(event);
                }
                samples.push(OdeSample {
                    time: terminal.time,
                    state: terminal.state.clone(),
                });
                occurrences.push(terminal);
                accepted += 1;
                return Ok(OdeSolution {
                    samples,
                    events: occurrences,
                    accepted_steps: accepted,
                    rejected_steps: rejected,
                    termination: OdeTermination::TerminalEvent,
                });
            }
            occurrences.extend(located);
            time = next_time;
            state = next_state;
            event_values = next_event_values;
            samples.push(OdeSample {
                time,
                state: state.clone(),
            });
            accepted += 1;
            step = adapt(step, attempt.error_norm, 0.2, 5.0, options);
        } else {
            rejected += 1;
            if step.abs() <= options.minimum_step * (1.0 + f64::EPSILON) {
                return Err(OdeSolveError::StepUnderflow);
            }
            step = adapt(step, attempt.error_norm, 0.1, 0.5, options);
        }
    }
    Err(OdeSolveError::MaximumSteps)
}

struct StepAttempt {
    state: Vec<f64>,
    start_derivative: Vec<f64>,
    end_derivative: Vec<f64>,
    error_norm: f64,
}

fn attempt_step<F, E>(
    time: f64,
    state: &[f64],
    step: f64,
    derivative: &mut F,
    options: OdeOptions,
) -> Result<StepAttempt, OdeSolveError<E>>
where
    F: FnMut(f64, &[f64]) -> Result<Vec<f64>, E>,
{
    let k1 = evaluate(derivative, time, state, state.len())?;
    let k2 = evaluate(
        derivative,
        time + step * (1.0 / 5.0),
        &combine(state, step, &[(&k1, 1.0 / 5.0)]),
        state.len(),
    )?;
    let k3 = evaluate(
        derivative,
        time + step * (3.0 / 10.0),
        &combine(state, step, &[(&k1, 3.0 / 40.0), (&k2, 9.0 / 40.0)]),
        state.len(),
    )?;
    let k4 = evaluate(
        derivative,
        time + step * (4.0 / 5.0),
        &combine(
            state,
            step,
            &[(&k1, 44.0 / 45.0), (&k2, -56.0 / 15.0), (&k3, 32.0 / 9.0)],
        ),
        state.len(),
    )?;
    let k5 = evaluate(
        derivative,
        time + step * (8.0 / 9.0),
        &combine(
            state,
            step,
            &[
                (&k1, 19372.0 / 6561.0),
                (&k2, -25360.0 / 2187.0),
                (&k3, 64448.0 / 6561.0),
                (&k4, -212.0 / 729.0),
            ],
        ),
        state.len(),
    )?;
    let k6 = evaluate(
        derivative,
        time + step,
        &combine(
            state,
            step,
            &[
                (&k1, 9017.0 / 3168.0),
                (&k2, -355.0 / 33.0),
                (&k3, 46732.0 / 5247.0),
                (&k4, 49.0 / 176.0),
                (&k5, -5103.0 / 18656.0),
            ],
        ),
        state.len(),
    )?;
    let fifth = combine(
        state,
        step,
        &[
            (&k1, 35.0 / 384.0),
            (&k3, 500.0 / 1113.0),
            (&k4, 125.0 / 192.0),
            (&k5, -2187.0 / 6784.0),
            (&k6, 11.0 / 84.0),
        ],
    );
    let k7 = evaluate(derivative, time + step, &fifth, state.len())?;
    let fourth = combine(
        state,
        step,
        &[
            (&k1, 5179.0 / 57600.0),
            (&k3, 7571.0 / 16695.0),
            (&k4, 393.0 / 640.0),
            (&k5, -92097.0 / 339200.0),
            (&k6, 187.0 / 2100.0),
            (&k7, 1.0 / 40.0),
        ],
    );
    if fifth.iter().any(|value| !value.is_finite()) {
        return Err(OdeSolveError::NonFiniteValue);
    }
    let error_norm = (fifth
        .iter()
        .zip(fourth)
        .zip(state)
        .map(|((high, low), initial)| {
            let scale = options.absolute_tolerance
                + options.relative_tolerance * initial.abs().max(high.abs());
            ((high - low) / scale).powi(2)
        })
        .sum::<f64>()
        / state.len().max(1) as f64)
        .sqrt();
    Ok(StepAttempt {
        state: fifth,
        start_derivative: k1,
        end_derivative: k7,
        error_norm,
    })
}

fn evaluate<F, E>(
    derivative: &mut F,
    time: f64,
    state: &[f64],
    dimension: usize,
) -> Result<Vec<f64>, OdeSolveError<E>>
where
    F: FnMut(f64, &[f64]) -> Result<Vec<f64>, E>,
{
    let values = derivative(time, state).map_err(OdeSolveError::Evaluation)?;
    if values.len() != dimension {
        return Err(OdeSolveError::DerivativeDimensionChanged);
    }
    if values.iter().any(|value| !value.is_finite()) {
        return Err(OdeSolveError::NonFiniteValue);
    }
    Ok(values)
}
fn combine(state: &[f64], step: f64, terms: &[(&[f64], f64)]) -> Vec<f64> {
    (0..state.len())
        .map(|index| {
            state[index]
                + step
                    * terms
                        .iter()
                        .map(|(vector, coefficient)| coefficient * vector[index])
                        .sum::<f64>()
        })
        .collect()
}
fn adapt(
    step: f64,
    error: f64,
    minimum_factor: f64,
    maximum_factor: f64,
    options: OdeOptions,
) -> f64 {
    let factor = if error <= f64::EPSILON {
        maximum_factor
    } else {
        (0.9 * libm::pow(error, -0.2)).clamp(minimum_factor, maximum_factor)
    };
    let magnitude = (step.abs() * factor).clamp(options.minimum_step, options.maximum_step);
    step.signum() * magnitude
}
fn validate<E>(
    start: f64,
    state: &[f64],
    end: f64,
    options: OdeOptions,
) -> Result<(), OdeSolveError<E>> {
    if !start.is_finite()
        || !end.is_finite()
        || state.is_empty()
        || state.iter().any(|value| !value.is_finite())
        || ![
            options.absolute_tolerance,
            options.relative_tolerance,
            options.initial_step,
            options.minimum_step,
            options.maximum_step,
            options.event_time_tolerance,
        ]
        .into_iter()
        .all(|value| value.is_finite() && value > 0.0)
        || options.minimum_step > options.maximum_step
        || options.maximum_steps == 0
        || options.maximum_event_iterations == 0
    {
        return Err(OdeSolveError::InvalidInput);
    }
    Ok(())
}
