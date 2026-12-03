//! 参数面候选在两条原始三维曲线上的稳定交点精化。

use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, evaluate_curve};

use crate::ExactIntersectionCurve3;

const MAX_ITERATIONS: usize = 20;

/// 以二维参数交点为种子，在原始三维曲线上做双参数高斯-牛顿精化。
///
/// 平行或重合区间不产生唯一交点，必须交给边界复用协议处理。
pub(super) fn refine_transverse_curve_parameters(
    first: &ExactIntersectionCurve3,
    first_range: (f32, f32),
    second: &CurveGeometry,
    second_range: (f32, f32),
    first_seed: f32,
    second_seed: f32,
    tolerance: f32,
) -> Option<(f32, f32)> {
    if !valid_range(first_range) || !valid_range(second_range) || !tolerance.is_finite() {
        return None;
    }
    let mut first_parameter = clamp(first_seed, first_range);
    let mut second_parameter = clamp(second_seed, second_range);
    for _ in 0..MAX_ITERATIONS {
        let first_point = first.evaluate(first_parameter);
        let second_point = evaluate_curve(second, second_parameter);
        let residual = first_point - second_point;
        let first_derivative = derivative(first_range, first_parameter, |parameter| {
            first.evaluate(parameter)
        })?;
        let second_derivative = derivative(second_range, second_parameter, |parameter| {
            evaluate_curve(second, parameter)
        })?;
        let a = dot(first_derivative, first_derivative);
        let b = -dot(first_derivative, second_derivative);
        let c = dot(second_derivative, second_derivative);
        let determinant = a * c - b * b;
        let scale = (a * c).max(1.0);
        if determinant <= f32::EPSILON as f64 * scale * 32.0 {
            return (residual.length() <= tolerance
                && !locally_shares_support(
                    first,
                    first_range,
                    first_parameter,
                    second,
                    second_range,
                    second_parameter,
                    first_derivative,
                    second_derivative,
                    tolerance,
                ))
            .then_some((first_parameter, second_parameter));
        }
        let first_rhs = -dot(first_derivative, residual);
        let second_rhs = dot(second_derivative, residual);
        let next_first = clamp(
            first_parameter + ((first_rhs * c - b * second_rhs) / determinant) as f32,
            first_range,
        );
        let next_second = clamp(
            second_parameter + ((a * second_rhs - b * first_rhs) / determinant) as f32,
            second_range,
        );
        if next_first == first_parameter && next_second == second_parameter {
            break;
        }
        first_parameter = next_first;
        second_parameter = next_second;
    }
    let residual =
        (first.evaluate(first_parameter) - evaluate_curve(second, second_parameter)).length();
    (residual <= tolerance).then_some((first_parameter, second_parameter))
}

#[allow(clippy::too_many_arguments)]
fn locally_shares_support(
    first: &ExactIntersectionCurve3,
    first_range: (f32, f32),
    first_parameter: f32,
    second: &CurveGeometry,
    second_range: (f32, f32),
    second_parameter: f32,
    first_derivative: XYZ<f32>,
    second_derivative: XYZ<f32>,
    tolerance: f32,
) -> bool {
    let first_speed = first_derivative.length();
    let second_speed = second_derivative.length();
    if first_speed <= f32::MIN_POSITIVE || second_speed <= f32::MIN_POSITIVE {
        return false;
    }
    let direction = first_derivative.dot(second_derivative).signum();
    let first_step = (first_range.1 - first_range.0).abs() * 0.05;
    let second_step = first_step * first_speed / second_speed * direction;
    [-1.0_f32, 1.0].into_iter().all(|side| {
        let first_sample = clamp(first_parameter + first_step * side, first_range);
        let second_sample = clamp(second_parameter + second_step * side, second_range);
        first_sample != first_parameter
            && second_sample != second_parameter
            && (first.evaluate(first_sample) - evaluate_curve(second, second_sample)).length()
                <= tolerance
    })
}

fn derivative(
    range: (f32, f32),
    parameter: f32,
    evaluate: impl Fn(f32) -> XYZ<f32>,
) -> Option<XYZ<f32>> {
    let span = (range.1 - range.0).abs();
    let delta = (span * 1.0e-4)
        .max(parameter.abs().max(1.0) * f32::EPSILON.sqrt())
        .min(span * 0.25);
    let start = clamp(parameter - delta, range);
    let end = clamp(parameter + delta, range);
    (end > start).then(|| (evaluate(end) - evaluate(start)) / (end - start))
}

fn dot(first: XYZ<f32>, second: XYZ<f32>) -> f64 {
    first.x as f64 * second.x as f64
        + first.y as f64 * second.y as f64
        + first.z as f64 * second.z as f64
}

fn valid_range(range: (f32, f32)) -> bool {
    range.0.is_finite() && range.1.is_finite() && range.0 != range.1
}

fn clamp(value: f32, range: (f32, f32)) -> f32 {
    value.clamp(range.0.min(range.1), range.0.max(range.1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ExactLine;

    #[test]
    fn transverse_line_parameters_converge_to_stable_three_dimensional_intersection() {
        let first = ExactIntersectionCurve3::Line(ExactLine {
            origin: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(1.0, 0.0, 0.0),
        });
        let second = CurveGeometry::Line {
            start: XYZ::new(0.5, -1.0, 0.0),
            end: XYZ::new(0.5, 1.0, 0.0),
        };

        let parameters = refine_transverse_curve_parameters(
            &first,
            (0.0, 1.0),
            &second,
            (0.0, 1.0),
            0.500_01,
            0.499_99,
            1.0e-6,
        )
        .expect("横截直线必须收敛");

        assert!((parameters.0 - 0.5).abs() <= f32::EPSILON);
        assert!((parameters.1 - 0.5).abs() <= f32::EPSILON);
    }

    #[test]
    fn coincident_lines_are_left_to_boundary_reuse() {
        let first = ExactIntersectionCurve3::Line(ExactLine {
            origin: XYZ::new(0.0, 0.0, 0.0),
            direction: XYZ::new(1.0, 0.0, 0.0),
        });
        let second = CurveGeometry::Line {
            start: XYZ::new(0.0, 0.0, 0.0),
            end: XYZ::new(1.0, 0.0, 0.0),
        };

        assert!(
            refine_transverse_curve_parameters(
                &first,
                (0.0, 1.0),
                &second,
                (0.0, 1.0),
                0.5,
                0.5,
                1.0e-6,
            )
            .is_none()
        );
    }

    #[test]
    fn tangent_contact_is_kept_as_a_unique_boundary_cut() {
        let first = ExactIntersectionCurve3::Line(ExactLine {
            origin: XYZ::new(-1.0, 0.0, 0.0),
            direction: XYZ::new(2.0, 0.0, 0.0),
        });
        let second = CurveGeometry::CircularArc {
            center: XYZ::new(0.0, 1.0, 0.0),
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius: 1.0,
            start_angle: -core::f32::consts::PI,
            end_angle: 0.0,
        };

        let parameters = refine_transverse_curve_parameters(
            &first,
            (0.0, 1.0),
            &second,
            (-core::f32::consts::PI, 0.0),
            0.5,
            -core::f32::consts::FRAC_PI_2,
            1.0e-6,
        )
        .expect("孤立切触应保留为边界切点");

        assert!((parameters.0 - 0.5).abs() <= f32::EPSILON);
    }
}
