use super::*;

fn curve(points: &[[f32; 2]]) -> ParametricCurve {
    ParametricCurve::Bezier {
        control_points: points.iter().map(|p| xyz(p[0], p[1])).collect(),
    }
}

#[test]
fn actual_twenty_tooth_micro_spans_use_complete_checked_subcurve_hulls() {
    // 真实Writer源f32值与真实DCEL参数，独立Fraction oracle由根另存。
    let first = curve(&[
        [14.033895, -1.3152164],
        [14.033895, -1.3152164],
        [14.255431, -1.3351634],
        [14.680756, -1.2441465],
    ]);
    let last = curve(&[
        [14.680756, 1.2441465],
        [14.255431, 1.3351634],
        [14.033895, 1.3152164],
        [14.033895, 1.3152164],
    ]);
    for (curve, range) in [(first, (0.0, 0.010388132)), (last, (0.9895833, 1.0))] {
        assert_eq!(curve.interval_is_degenerate(range, 1e-4), Some(true));
        assert_eq!(
            curve.interval_is_degenerate((range.1, range.0), 1e-4),
            Some(true)
        );
        assert_eq!(curve.interval_is_degenerate((0.0, 1.0), 1e-4), None);
    }
}

#[test]
fn bezier_certificate_keeps_real_closed_leaf_and_next_down_distance_boundary() {
    let leaf = curve(&[
        [0.0, 0.0],
        [-4.0 / 3.0, 4.0 / 3.0],
        [-4.0 / 3.0, -4.0 / 3.0],
        [0.0, 0.0],
    ]);
    assert_eq!(leaf.interval_is_degenerate((0.0, 1.0), 1e-4), None);
    let diagonal = curve(&[[0.0, 0.0], [1.5, 2.0], [3.0, 4.0]]);
    let below = f32::from_bits(5.0_f32.to_bits() - 1);
    let above = f32::from_bits(5.0_f32.to_bits() + 1);
    assert_eq!(diagonal.interval_is_degenerate((0.0, 1.0), below), None);
    assert_eq!(
        diagonal.interval_is_degenerate((0.0, 1.0), above),
        Some(true)
    );
    // 相等阈值被向外舍入夹住可保持None；禁止把不确定预算向下取整变成true。
}

#[test]
fn xy_constant_fast_path_and_finite_z_do_not_acquire_a_three_dimensional_size_policy() {
    let mut spatial = curve(&[[3.0, 4.0], [3.0, 4.0], [3.0, 4.0], [3.0, 4.0]]);
    if let ParametricCurve::Bezier { control_points } = &mut spatial {
        control_points[1].z = f32::MAX;
        control_points[2].z = -f32::MAX;
    }
    assert_eq!(
        spatial.interval_is_degenerate((0.0, 1.0), f32::from_bits(1)),
        Some(true)
    );
    let mut nonfinite = spatial;
    if let ParametricCurve::Bezier { control_points } = &mut nonfinite {
        control_points[1].z = f32::NAN;
    }
    assert_eq!(nonfinite.interval_is_degenerate((0.0, 1.0), 1e-4), None);
}
