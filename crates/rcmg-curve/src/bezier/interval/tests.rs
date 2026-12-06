use super::*;

fn xyz(x: f32, y: f32) -> XYZ<f32> {
    XYZ::new(x, y, 0.0)
}

#[test]
fn quadratic_subinterval_contains_independent_exact_square_range_both_directions() {
    // B(t)=(t²,2t²)，[1/4,1/2]的解析范围不是由被测split生成。
    let points = [xyz(0.0, 0.0), xyz(0.0, 0.0), xyz(1.0, 2.0)];
    let before = points;
    let (low, high) = interval_control_bounds(&points, (0.25, 0.5)).unwrap();
    assert!(low.x <= 0.0625 && high.x >= 0.25);
    assert!(low.y <= 0.125 && high.y >= 0.5);
    assert!(high.x - low.x < 0.187500000001);
    assert_eq!(
        interval_control_bounds(&points, (0.5, 0.25)),
        Some((low, high))
    );
    assert_eq!(points, before);
}

#[test]
fn tiny_nonzero_range_and_translated_f32_control_values_remain_finite_conservative() {
    let points = [xyz(0.0, 0.0), xyz(0.0, 0.0), xyz(1.0, 0.0)];
    let a = f32::from_bits(1);
    let b = f32::from_bits(2);
    let (low, high) = interval_control_bounds(&points, (a, b)).unwrap();
    assert!(low.x <= f64::from(a).powi(2));
    assert!(high.x >= f64::from(b).powi(2));
    assert!(low.x.is_finite() && high.x.is_finite());
    let shifted = points.map(|p| xyz(p.x + 16.0, p.y - 32.0));
    let (low, high) = interval_control_bounds(&shifted, (0.25, 0.5)).unwrap();
    assert!(low.x <= 16.0625 && high.x >= 16.25);
    assert!(low.y <= -32.0 && high.y >= -32.0);
}

#[test]
fn full_closed_nonconstant_control_hull_is_not_collapsed_by_equal_endpoints() {
    let points = [
        xyz(0.0, 0.0),
        xyz(-2.0, 2.0),
        xyz(-2.0, -2.0),
        xyz(0.0, 0.0),
    ];
    let (low, high) = interval_control_bounds(&points, (0.0, 1.0)).unwrap();
    assert!(high.x - low.x >= 2.0 && high.y - low.y >= 4.0);
}

#[test]
fn finite_z_is_validated_as_representation_but_does_not_change_xy_bounds() {
    let flat = [xyz(0.0, 0.0), xyz(0.0, 0.0), xyz(1.0, 2.0)];
    let mut spatial = flat;
    spatial[0].z = -f32::MAX;
    spatial[1].z = f32::MAX;
    let a = interval_control_bounds(&flat, (0.25, 0.5)).unwrap();
    let b = interval_control_bounds(&spatial, (0.25, 0.5)).unwrap();
    assert_eq!((a.0.x, a.0.y, a.1.x, a.1.y), (b.0.x, b.0.y, b.1.x, b.1.y));
}

#[test]
fn invalid_or_over_budget_input_has_no_bounds_before_workspace_allocation() {
    let points = [xyz(0.0, 0.0), xyz(1.0, 0.0)];
    for range in [
        (0.0, 0.0),
        (-0.1, 0.5),
        (0.5, 1.1),
        (f32::NAN, 1.0),
        (0.0, f32::INFINITY),
    ] {
        assert!(interval_control_bounds(&points, range).is_none());
    }
    assert!(interval_control_bounds(&[], (0.0, 1.0)).is_none());
    assert!(interval_control_bounds(&points[..1], (0.0, 1.0)).is_none());
    let budget = alloc::vec![points[0]; MAX_INTERVAL_CONTROL_POINTS + 1];
    assert!(interval_control_bounds(&budget, (0.25, 0.75)).is_none());
    let mut invalid = points;
    invalid[1].z = f32::NAN;
    assert!(interval_control_bounds(&invalid, (0.0, 1.0)).is_none());
}

#[test]
fn full_span_finite_extremes_need_no_interval_arithmetic() {
    let points = [
        XYZ::new(-f64::MAX, f64::from_bits(1), 0.0),
        XYZ::new(f64::MAX, f64::MIN_POSITIVE, 0.0),
    ];
    let expected = Some((points[0], points[1]));
    assert_eq!(interval_control_bounds(&points, (0.0, 1.0)), expected);
    assert_eq!(interval_control_bounds(&points, (1.0, 0.0)), expected);
}

#[test]
fn full_hull_is_linear_and_does_not_inherit_subinterval_workspace_budget() {
    let points: Vec<_> = (0..=MAX_INTERVAL_CONTROL_POINTS)
        .map(|i| XYZ::new(i as f64, -(i as f64), 0.0))
        .collect();
    let (low, high) = interval_control_bounds(&points, (0.0, 1.0)).unwrap();
    assert_eq!(
        low,
        XYZ::new(0.0, -(MAX_INTERVAL_CONTROL_POINTS as f64), 0.0)
    );
    assert_eq!(high, XYZ::new(MAX_INTERVAL_CONTROL_POINTS as f64, 0.0, 0.0));
    assert!(interval_control_bounds(&points, (0.25, 0.75)).is_none());
}
