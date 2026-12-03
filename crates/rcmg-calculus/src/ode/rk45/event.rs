//! 同一RK45步内的Hermite事件定位；预算失败不能发布为已定位事件。
use crate::ode::{EventDirection, OdeEvent, OdeOptions, OdeSolveError};
use alloc::vec::Vec;

pub(super) fn crossed(first: f64, second: f64, direction: EventDirection) -> bool {
    match direction {
        EventDirection::Any => (first < 0.0 && second >= 0.0) || (first > 0.0 && second <= 0.0),
        EventDirection::Rising => first < 0.0 && second >= 0.0,
        EventDirection::Falling => first > 0.0 && second <= 0.0,
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn locate_event<E>(
    event: &dyn OdeEvent,
    start_time: f64,
    start: &[f64],
    start_derivative: &[f64],
    end_time: f64,
    end: &[f64],
    end_derivative: &[f64],
    mut first_value: f64,
    second_value: f64,
    options: OdeOptions,
) -> Result<(f64, Vec<f64>), OdeSolveError<E>> {
    let step = end_time - start_time;
    if !step.is_finite() || !first_value.is_finite() || !second_value.is_finite() {
        return Err(OdeSolveError::NonFiniteValue);
    }
    if step == 0.0 {
        return Err(OdeSolveError::StepUnderflow);
    }
    // 端点值来自已核有限的同一步状态；真实零无需消耗二分预算。
    if first_value == 0.0 {
        return Ok((start_time, start.to_vec()));
    }
    if second_value == 0.0 {
        return Ok((end_time, end.to_vec()));
    }
    let sample = |parameter| {
        let time = start_time + step * parameter;
        let state = hermite(
            start,
            end,
            start_derivative,
            end_derivative,
            step,
            parameter,
        );
        if !time.is_finite() || state.iter().any(|value| !value.is_finite()) {
            return Err(OdeSolveError::NonFiniteValue);
        }
        let value = event.value(time, &state);
        if !value.is_finite() {
            return Err(OdeSolveError::NonFiniteValue);
        }
        Ok((time, state, value))
    };
    let (mut lower, mut upper) = (0.0_f64, 1.0_f64);
    for iteration in 0..=options.maximum_event_iterations {
        let middle = lower.midpoint(upper);
        if step.abs() * (upper - lower) <= options.event_time_tolerance {
            // 最后一轮细分刚达标也要成功；最终候选仍核事件值有限。
            let (time, state, _) = sample(middle)?;
            return Ok((time, state));
        }
        if iteration == options.maximum_event_iterations || middle == lower || middle == upper {
            return Err(OdeSolveError::EventIterationLimit);
        }
        let (time, state, value) = sample(middle)?;
        if value == 0.0 {
            return Ok((time, state));
        }
        if (first_value < 0.0 && value > 0.0) || (first_value > 0.0 && value < 0.0) {
            upper = middle;
        } else {
            lower = middle;
            first_value = value;
        }
    }
    Err(OdeSolveError::EventIterationLimit)
}

fn hermite(
    start: &[f64],
    end: &[f64],
    start_derivative: &[f64],
    end_derivative: &[f64],
    step: f64,
    parameter: f64,
) -> Vec<f64> {
    let square = parameter * parameter;
    let cube = square * parameter;
    let h00 = 2.0 * cube - 3.0 * square + 1.0;
    let h10 = cube - 2.0 * square + parameter;
    let h01 = -2.0 * cube + 3.0 * square;
    let h11 = cube - square;
    (0..start.len())
        .map(|index| {
            h00 * start[index]
                + h10 * step * start_derivative[index]
                + h01 * end[index]
                + h11 * step * end_derivative[index]
        })
        .collect()
}
