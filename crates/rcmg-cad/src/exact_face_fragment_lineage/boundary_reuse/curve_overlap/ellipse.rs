//! 等价二维椭圆参数架之间的相位与方向映射。

use super::{ParameterCurveOverlap, angular_overlap};

#[allow(clippy::too_many_arguments)]
pub(super) fn certify_ellipse_overlap(
    first_center: [f32; 2],
    first_u: [f32; 2],
    first_v: [f32; 2],
    first_range: (f32, f32),
    second_center: [f32; 2],
    second_u: [f32; 2],
    second_v: [f32; 2],
    second_range: (f32, f32),
    period: f32,
    tolerance: f32,
) -> Option<ParameterCurveOverlap> {
    if aligned_distance(first_center, second_center, period) > tolerance {
        return None;
    }
    let map = parameter_frame_map(first_u, first_v, second_u, second_v, tolerance)?;
    let mapped_second_range = (
        map.orientation * (second_range.0 - map.phase),
        map.orientation * (second_range.1 - map.phase),
    );
    let overlap = angular_overlap(first_range, mapped_second_range)?;
    let mut second = (
        map.phase + map.orientation * overlap.first.0,
        map.phase + map.orientation * overlap.first.1,
    );
    let shift = ((midpoint(second_range) - midpoint(second)) / core::f32::consts::TAU).round()
        * core::f32::consts::TAU;
    second.0 += shift;
    second.1 += shift;
    Some(ParameterCurveOverlap {
        first: overlap.first,
        second,
        reversed: (overlap.first.1 - overlap.first.0).signum()
            != (second.1 - second.0).signum(),
    })
}

#[derive(Clone, Copy)]
struct ParameterFrameMap {
    phase: f32,
    orientation: f32,
}

/// 求 `q_second = B^-1 A q_first`，并认证结果为正交相位变换。
fn parameter_frame_map(
    first_u: [f32; 2],
    first_v: [f32; 2],
    second_u: [f32; 2],
    second_v: [f32; 2],
    tolerance: f32,
) -> Option<ParameterFrameMap> {
    let determinant = cross(second_u, second_v);
    let scale = length(first_u)
        .max(length(first_v))
        .max(length(second_u))
        .max(length(second_v));
    if determinant.abs() <= f32::EPSILON * scale * scale || scale <= tolerance {
        return None;
    }
    let map_first = solve_frame(second_u, second_v, first_u, determinant);
    let map_second = solve_frame(second_u, second_v, first_v, determinant);
    let normalized_tolerance = (tolerance / scale).max(f32::EPSILON * 32.0);
    if (length(map_first) - 1.0).abs() > normalized_tolerance
        || (length(map_second) - 1.0).abs() > normalized_tolerance
        || dot(map_first, map_second).abs() > normalized_tolerance
        || (cross(map_first, map_second).abs() - 1.0).abs() > normalized_tolerance
    {
        return None;
    }
    Some(ParameterFrameMap {
        phase: map_first[1].atan2(map_first[0]),
        orientation: cross(map_first, map_second).signum(),
    })
}

fn solve_frame(u: [f32; 2], v: [f32; 2], point: [f32; 2], determinant: f32) -> [f32; 2] {
    [
        (v[1] * point[0] - v[0] * point[1]) / determinant,
        (-u[1] * point[0] + u[0] * point[1]) / determinant,
    ]
}

fn aligned_distance(first: [f32; 2], mut second: [f32; 2], period: f32) -> f32 {
    if period.is_finite() && period > 0.0 {
        second[0] += ((first[0] - second[0]) / period).round() * period;
    }
    length([first[0] - second[0], first[1] - second[1]])
}

fn midpoint(range: (f32, f32)) -> f32 {
    (range.0 + range.1) * 0.5
}

fn dot(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[0] + first[1] * second[1]
}

fn cross(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[1] - first[1] * second[0]
}

fn length(value: [f32; 2]) -> f32 {
    value[0].hypot(value[1])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotated_circle_frame_maps_full_overlap_by_phase() {
        let overlap = certify_ellipse_overlap(
            [0.0, 0.0],
            [2.0, 0.0],
            [0.0, 2.0],
            (0.0, 0.4),
            [0.0, 0.0],
            [0.0, 2.0],
            [-2.0, 0.0],
            (-core::f32::consts::FRAC_PI_2, -core::f32::consts::FRAC_PI_2 + 0.4),
            0.0,
            1.0e-6,
        )
        .expect("旋转参数架必须识别为同一圆");

        assert!((overlap.first.0 - 0.0).abs() <= 1.0e-6);
        assert!((overlap.first.1 - 0.4).abs() <= 1.0e-6);
        assert!(!overlap.reversed);
    }

    #[test]
    fn reflected_ellipse_frame_preserves_geometric_support_and_reverses_parameters() {
        let overlap = certify_ellipse_overlap(
            [0.0, 0.0],
            [3.0, 0.0],
            [0.0, 2.0],
            (0.1, 0.5),
            [0.0, 0.0],
            [3.0, 0.0],
            [0.0, -2.0],
            (-0.5, -0.1),
            0.0,
            1.0e-6,
        )
        .expect("反射参数架必须识别为同一椭圆");

        assert!(overlap.reversed);
        assert!((overlap.first.0 - 0.1).abs() <= 1.0e-6);
        assert!((overlap.first.1 - 0.5).abs() <= 1.0e-6);
    }
}
