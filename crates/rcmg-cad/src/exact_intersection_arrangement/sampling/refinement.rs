//! 参数折线交点到原始三维交线交点的有界精化。

use rcmg_core::XYZ;

use crate::{ExactIntersectionCurve3, ExactIntersectionEdge};

const MAX_NEWTON_ITERATIONS: usize = 16;

pub(super) fn refine_crossing(
    first: &ExactIntersectionEdge,
    first_range: (f32, f32),
    mut first_parameter: f32,
    second: &ExactIntersectionEdge,
    second_range: (f32, f32),
    mut second_parameter: f32,
    tolerance: f32,
) -> Option<(f32, f32)> {
    for _ in 0..MAX_NEWTON_ITERATIONS {
        let residual = first.curve.evaluate(first_parameter) - second.curve.evaluate(second_parameter);
        if residual.length() <= tolerance {
            return Some((first_parameter, second_parameter));
        }
        let first_tangent = tangent(&first.curve, first_parameter, first_range)?;
        let second_tangent = tangent(&second.curve, second_parameter, second_range)?;
        let aa = first_tangent.dot(first_tangent);
        let ab = -first_tangent.dot(second_tangent);
        let bb = second_tangent.dot(second_tangent);
        let determinant = aa * bb - ab * ab;
        if determinant.abs() <= f32::EPSILON * aa.max(bb).max(1.0) {
            return None;
        }
        let first_rhs = -first_tangent.dot(residual);
        let second_rhs = second_tangent.dot(residual);
        let next_first = clamp_range(
            first_parameter + (first_rhs * bb - second_rhs * ab) / determinant,
            first_range,
        );
        let next_second = clamp_range(
            second_parameter + (aa * second_rhs - ab * first_rhs) / determinant,
            second_range,
        );
        if next_first == first_parameter && next_second == second_parameter {
            return None;
        }
        first_parameter = next_first;
        second_parameter = next_second;
    }
    ((first.curve.evaluate(first_parameter) - second.curve.evaluate(second_parameter)).length()
        <= tolerance)
        .then_some((first_parameter, second_parameter))
}

fn tangent(
    curve: &ExactIntersectionCurve3,
    parameter: f32,
    range: (f32, f32),
) -> Option<XYZ<f32>> {
    let span = (range.1 - range.0).abs();
    let delta = (span * 1.0e-3)
        .max(parameter.abs().max(1.0) * f32::EPSILON.sqrt())
        .min(span * 0.25);
    let start = clamp_range(parameter - delta, range);
    let end = clamp_range(parameter + delta, range);
    (end != start).then(|| (curve.evaluate(end) - curve.evaluate(start)) / (end - start))
}

fn clamp_range(value: f32, range: (f32, f32)) -> f32 {
    value.clamp(range.0.min(range.1), range.0.max(range.1))
}
