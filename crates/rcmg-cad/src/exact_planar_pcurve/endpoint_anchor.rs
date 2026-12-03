//! 平面 p-curve 的拓扑端点锚定与误差证书。

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use rcmg_topo::ParametricCurve2D;

use super::PlanarPCurveError;

const MAX_DEPTH: u8 = 20;

/// 在修复预算内把参数曲线端点锚定到拓扑顶点，并保留自适应误差证书。
pub(crate) fn anchor_parameter_endpoints(
    curve: ParametricCurve2D,
    range: (f32, f32),
    start_anchor: [f32; 2],
    end_anchor: [f32; 2],
    tolerance: f32,
) -> Result<ParametricCurve2D, PlanarPCurveError> {
    let start = curve
        .evaluate(range.0)
        .map_err(|_| PlanarPCurveError::InvalidTopology)?;
    let end = curve
        .evaluate(range.1)
        .map_err(|_| PlanarPCurveError::InvalidTopology)?;
    let start_gap = distance(start, start_anchor);
    let end_gap = distance(end, end_anchor);
    if start_gap > tolerance || end_gap > tolerance {
        return Err(PlanarPCurveError::EndpointMismatch);
    }
    let scale = [start, end, start_anchor, end_anchor]
        .into_iter()
        .flatten()
        .fold(1.0_f32, |value, coordinate| value.max(coordinate.abs()));
    if start_gap.max(end_gap) <= scale * f32::EPSILON * 2.0 {
        return Ok(curve);
    }

    let sampling_tolerance = (tolerance * 0.25).max(scale * f32::EPSILON * 8.0);
    let seeds = anchor_seed_parameters(&curve, range);
    let mut parameters = vec![seeds[0]];
    let mut points = vec![start];
    let mut maximum_deviation = 0.0_f32;
    for interval in seeds.windows(2) {
        let interval_start = curve
            .evaluate(interval[0])
            .map_err(|_| PlanarPCurveError::InvalidTopology)?;
        let interval_end = curve
            .evaluate(interval[1])
            .map_err(|_| PlanarPCurveError::InvalidTopology)?;
        subdivide(
            &curve,
            interval[0],
            interval[1],
            interval_start,
            interval_end,
            sampling_tolerance,
            0,
            &mut parameters,
            &mut points,
            &mut maximum_deviation,
        )?;
    }
    points[0] = start_anchor;
    *points.last_mut().expect("参数折线至少包含两个端点") = end_anchor;
    let inherited_deviation = match curve {
        ParametricCurve2D::AdaptivePolyline { max_deviation, .. } => max_deviation,
        _ => 0.0,
    };
    Ok(ParametricCurve2D::AdaptivePolyline {
        parameters,
        points,
        max_deviation: (inherited_deviation + maximum_deviation + start_gap.max(end_gap))
            .max(f32::EPSILON),
    })
}

/// 自适应折线的原有折点属于误差证书的一部分，重新采样时必须作为强制分段点保留。
fn anchor_seed_parameters(curve: &ParametricCurve2D, range: (f32, f32)) -> Vec<f32> {
    let mut seeds = vec![range.0];
    if let ParametricCurve2D::AdaptivePolyline { parameters, .. } = curve {
        let minimum = range.0.min(range.1);
        let maximum = range.0.max(range.1);
        seeds.extend(
            parameters
                .iter()
                .copied()
                .filter(|parameter| *parameter > minimum && *parameter < maximum),
        );
    }
    if range.1 > range.0 {
        seeds.sort_by(f32::total_cmp);
    } else {
        seeds.sort_by(|first, second| second.total_cmp(first));
    }
    seeds.dedup_by(|first, second| first.to_bits() == second.to_bits());
    seeds.push(range.1);
    seeds
}

#[allow(clippy::too_many_arguments)]
fn subdivide(
    curve: &ParametricCurve2D,
    start_parameter: f32,
    end_parameter: f32,
    start: [f32; 2],
    end: [f32; 2],
    tolerance: f32,
    depth: u8,
    parameters: &mut Vec<f32>,
    points: &mut Vec<[f32; 2]>,
    maximum_deviation: &mut f32,
) -> Result<(), PlanarPCurveError> {
    let span = end_parameter - start_parameter;
    let samples = [0.25_f32, 0.5, 0.75].map(|fraction| {
        let parameter = start_parameter + span * fraction;
        curve
            .evaluate(parameter)
            .map(|point| (parameter, point))
            .map_err(|_| PlanarPCurveError::InvalidTopology)
    });
    let samples = samples
        .into_iter()
        .collect::<Result<Vec<_>, PlanarPCurveError>>()?;
    let deviation = samples
        .iter()
        .map(|(_, point)| point_segment_distance(*point, start, end))
        .fold(0.0_f32, f32::max);
    if deviation <= tolerance {
        *maximum_deviation = maximum_deviation.max(deviation);
        parameters.push(end_parameter);
        points.push(end);
        return Ok(());
    }
    if depth >= MAX_DEPTH {
        return Err(PlanarPCurveError::SubdivisionLimit);
    }
    let (middle_parameter, middle) = samples[1];
    if middle_parameter == start_parameter || middle_parameter == end_parameter {
        return Err(PlanarPCurveError::SubdivisionLimit);
    }
    subdivide(
        curve,
        start_parameter,
        middle_parameter,
        start,
        middle,
        tolerance,
        depth + 1,
        parameters,
        points,
        maximum_deviation,
    )?;
    subdivide(
        curve,
        middle_parameter,
        end_parameter,
        middle,
        end,
        tolerance,
        depth + 1,
        parameters,
        points,
        maximum_deviation,
    )
}

fn point_segment_distance(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> f32 {
    let direction = [end[0] - start[0], end[1] - start[1]];
    let length_squared = direction[0] * direction[0] + direction[1] * direction[1];
    if length_squared <= f32::EPSILON {
        return distance(point, start);
    }
    let parameter = (((point[0] - start[0]) * direction[0] + (point[1] - start[1]) * direction[1])
        / length_squared)
        .clamp(0.0, 1.0);
    distance(
        point,
        [
            start[0] + direction[0] * parameter,
            start[1] + direction[1] * parameter,
        ],
    )
}

fn distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    (first[0] - second[0]).hypot(first[1] - second[1])
}

#[cfg(test)]
mod tests;
