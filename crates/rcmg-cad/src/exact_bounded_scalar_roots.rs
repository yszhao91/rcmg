//! 有界曲线标量函数的共享采样分区、实根隔离与局部极小化。

extern crate alloc;

use alloc::vec::Vec;
use core::f32::consts::PI;
use rcmg_topo::CurveGeometry;

#[derive(Clone, Copy)]
struct RootSearchLimits {
    value_tolerance: f32,
    parameter_tolerance: f32,
    max_iterations: u16,
}

pub(crate) fn curve_parameters(
    profile: &CurveGeometry,
    maximum_intervals: usize,
) -> Result<Vec<f32>, ()> {
    let breakpoints = curve_breakpoints(profile)?;
    let per_span = match profile {
        CurveGeometry::Nurbs(curve) => (curve.degree() * 32).clamp(64, 256),
        CurveGeometry::Arc { start_angle, end_angle, .. }
        | CurveGeometry::CircularArc { start_angle, end_angle, .. } => {
            (((end_angle - start_angle).abs() / (PI / 24.0)).ceil() as usize).clamp(8, 256)
        }
        CurveGeometry::Line { .. } => 1,
        CurveGeometry::SweepRail { .. } => 64,
        CurveGeometry::LoftRail { section_points, closed, .. } => {
            let spans = if *closed {
                section_points.len()
            } else {
                section_points.len().saturating_sub(1)
            };
            (spans * 12).clamp(12, 512)
        }
    };
    let interval_count = (breakpoints.len() - 1).saturating_mul(per_span);
    if interval_count == 0 || interval_count > maximum_intervals {
        return Err(());
    }
    let mut parameters = Vec::with_capacity(interval_count + 1);
    parameters.push(breakpoints[0]);
    for pair in breakpoints.windows(2) {
        for step in 1..=per_span {
            parameters.push(pair[0] + (pair[1] - pair[0]) * step as f32 / per_span as f32);
        }
    }
    Ok(parameters)
}

/// 返回曲线必须独立处理的原生参数段边界。
pub(crate) fn curve_breakpoints(profile: &CurveGeometry) -> Result<Vec<f32>, ()> {
    let range = crate::exact_curve_extrusion_parameter::parameter_range(profile).ok_or(())?;
    let minimum = range.0.min(range.1);
    let maximum = range.0.max(range.1);
    let mut breakpoints = match profile {
        CurveGeometry::Nurbs(curve) => curve
            .knots()
            .iter()
            .copied()
            .filter(|value| *value > minimum && *value < maximum)
            .collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    breakpoints.push(minimum);
    breakpoints.push(maximum);
    breakpoints.sort_by(f32::total_cmp);
    breakpoints.dedup_by(|left, right| (*left - *right).abs() <= f32::EPSILON);
    (breakpoints.len() >= 2).then_some(breakpoints).ok_or(())
}

pub(crate) fn isolate_roots(
    parameters: &[f32],
    function: impl Fn(f32) -> f32,
    value_tolerance: f32,
    parameter_tolerance: f32,
    max_iterations: u16,
) -> Result<Vec<f32>, ()> {
    if parameters.len() < 2 {
        return Err(());
    }
    let values = evaluate_all(parameters, &function)?;
    let limits = RootSearchLimits {
        value_tolerance,
        parameter_tolerance,
        max_iterations,
    };
    let mut roots = Vec::new();
    for index in [0, values.len() - 1] {
        let neighbor = if index == 0 { 1 } else { values.len() - 2 };
        if values[index].abs() <= value_tolerance
            && (values[index] == 0.0 || !opposite_signs(values[index], values[neighbor]))
        {
            roots.push(parameters[index]);
        }
    }
    for index in 1..values.len() - 1 {
        // 非零近似值若位于变号区间，后续二分会生成同一个根；这里只接收恰好落在
        // 采样点上的零，避免一个几何穿越被“采样根 + 区间根”重复报告。
        if values[index] == 0.0
            && opposite_signs(values[index - 1], values[index + 1])
        {
            roots.push(parameters[index]);
        }
    }
    for (parameter_pair, value_pair) in parameters.windows(2).zip(values.windows(2)) {
        if opposite_signs(value_pair[0], value_pair[1]) {
            roots.push(refine_bracket(
                parameter_pair[0],
                parameter_pair[1],
                value_pair[0],
                value_pair[1],
                &function,
                limits,
            )?);
        }
    }
    for index in 1..values.len() - 1 {
        if values[index].abs() <= values[index - 1].abs()
            && values[index].abs() <= values[index + 1].abs()
            && !opposite_signs(values[index - 1], values[index + 1])
        {
            let (parameter, value) = minimize_abs(
                parameters[index - 1],
                parameters[index + 1],
                &function,
                max_iterations,
            )?;
            if value <= value_tolerance {
                roots.push(parameter);
            }
        }
    }
    roots.sort_by(f32::total_cmp);
    roots.dedup_by(|left, right| (*left - *right).abs() <= parameter_tolerance);
    Ok(roots)
}

pub(crate) fn sampled_minimum(
    parameters: &[f32],
    function: impl Fn(f32) -> f32,
    max_iterations: u16,
) -> Result<f32, ()> {
    sampled_arg_minimum(parameters, function, max_iterations).map(|value| value.1)
}

/// 从分段采样中隔离所有局部极小值，返回经过有界精化的全局最优参数与函数值。
pub(crate) fn sampled_arg_minimum(
    parameters: &[f32],
    function: impl Fn(f32) -> f32,
    max_iterations: u16,
) -> Result<(f32, f32), ()> {
    if parameters.len() < 2 {
        return Err(());
    }
    let values = evaluate_all(parameters, &function)?;
    let mut best = parameters
        .iter()
        .copied()
        .zip(values.iter().copied())
        .min_by(|left, right| left.1.total_cmp(&right.1))
        .ok_or(())?;
    for pair in [
        [parameters[0], parameters[1]],
        [parameters[parameters.len() - 2], parameters[parameters.len() - 1]],
    ] {
        let candidate = minimize_abs(pair[0], pair[1], &function, max_iterations)?;
        if candidate.1 < best.1 {
            best = candidate;
        }
    }
    for index in 1..values.len() - 1 {
        if values[index] <= values[index - 1] && values[index] <= values[index + 1] {
            let candidate = minimize_abs(
                parameters[index - 1],
                parameters[index + 1],
                &function,
                max_iterations,
            )?;
            if candidate.1 < best.1 {
                best = candidate;
            }
        }
    }
    Ok(best)
}

fn refine_bracket(
    mut left: f32,
    mut right: f32,
    mut left_value: f32,
    right_value: f32,
    function: &impl Fn(f32) -> f32,
    limits: RootSearchLimits,
) -> Result<f32, ()> {
    let mut best = if left_value.abs() <= right_value.abs() {
        (left, left_value.abs())
    } else {
        (right, right_value.abs())
    };
    for _ in 0..limits.max_iterations {
        let middle = (left + right) * 0.5;
        let value = finite_value(function(middle))?;
        if value.abs() < best.1 {
            best = (middle, value.abs());
        }
        if value.abs() <= limits.value_tolerance {
            return Ok(middle);
        }
        if opposite_signs(left_value, value) {
            right = middle;
        } else {
            left = middle;
            left_value = value;
        }
        if right - left <= limits.parameter_tolerance {
            break;
        }
    }
    (best.1 <= limits.value_tolerance * 4.0)
        .then_some(best.0)
        .ok_or(())
}

fn minimize_abs(
    mut left: f32,
    mut right: f32,
    function: &impl Fn(f32) -> f32,
    max_iterations: u16,
) -> Result<(f32, f32), ()> {
    const GOLDEN: f32 = 0.618_034;
    let mut first = right - (right - left) * GOLDEN;
    let mut second = left + (right - left) * GOLDEN;
    let mut first_value = finite_value(function(first))?.abs();
    let mut second_value = finite_value(function(second))?.abs();
    for _ in 0..max_iterations {
        if first_value <= second_value {
            right = second;
            second = first;
            second_value = first_value;
            first = right - (right - left) * GOLDEN;
            first_value = finite_value(function(first))?.abs();
        } else {
            left = first;
            first = second;
            first_value = second_value;
            second = left + (right - left) * GOLDEN;
            second_value = finite_value(function(second))?.abs();
        }
    }
    if first_value <= second_value {
        Ok((first, first_value))
    } else {
        Ok((second, second_value))
    }
}

fn evaluate_all(parameters: &[f32], function: &impl Fn(f32) -> f32) -> Result<Vec<f32>, ()> {
    parameters
        .iter()
        .map(|parameter| finite_value(function(*parameter)))
        .collect()
}

fn finite_value(value: f32) -> Result<f32, ()> {
    value.is_finite().then_some(value).ok_or(())
}

fn opposite_signs(first: f32, second: f32) -> bool {
    first != 0.0 && second != 0.0 && first.is_sign_negative() != second.is_sign_negative()
}

#[cfg(test)]
mod tests;
