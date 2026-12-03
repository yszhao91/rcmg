use rcmg_core::XYZ;
use rcmg_geometry::segment_pair::{
    SegmentPairError, closest_segment_pair, closest_segment_pair_checked,
};
use rcmg_scalar::Tolerance;

pub(super) fn tolerance(scale: f64) -> Tolerance {
    Tolerance::new(scale * 1.0e-6, 1.0e-12, 1.0e-8, 1.0e-10).unwrap()
}

pub(super) fn points(raw: [[f64; 3]; 4]) -> [XYZ<f64>; 4] {
    raw.map(|p| XYZ::new(p[0], p[1], p[2]))
}

#[test]
fn checked_analytic_endpoint_parallel_intersection_skew_and_exact_degeneracy() {
    for (raw, squared) in [
        (
            [[0., 0., 0.], [1., 0., 0.], [0.5, 1., 0.], [2., 2., 0.]],
            1.0,
        ),
        (
            [[0., 0., 0.], [4., 0., 0.], [2., 3., 0.], [5., 3., 0.]],
            9.0,
        ),
        (
            [[0., 0., 0.], [1., 0., 0.], [2., 0., 0.], [3., 0., 0.]],
            1.0,
        ),
        (
            [[0., 0., 0.], [2., 0., 0.], [1., -1., 0.], [1., 1., 0.]],
            0.0,
        ),
        (
            [[0., 0., 0.], [2., 0., 0.], [1., -1., 3.], [1., 1., 3.]],
            9.0,
        ),
        (
            [[1., 0., 0.], [1., 0., 0.], [0., 2., 0.], [2., 2., 0.]],
            4.0,
        ),
        (
            [[1., 0., 0.], [1., 0., 0.], [1., 2., 0.], [1., 2., 0.]],
            4.0,
        ),
        (
            [[1., 0., 0.], [1., 0., 0.], [1., 0., 0.], [1., 0., 0.]],
            0.0,
        ),
    ] {
        let [a, b, c, d] = points(raw);
        let result = closest_segment_pair_checked(a, b, c, d, tolerance(10.0)).unwrap();
        assert!(
            result.minimum_squared_distance.contains(squared),
            "{raw:?}: {result:?}"
        );
        assert!((result.pair.squared_distance - squared).abs() <= 1.0e-12);
    }
}

#[test]
fn checked_near_parallel_crossing_and_unequal_long_finite_ray_do_not_use_absolute_epsilon() {
    let [a, b, c, d] = points([[0., 0., 0.], [1., 0., 0.], [0., 1e-9, 0.], [1., -1e-9, 0.]]);
    let crossing = closest_segment_pair_checked(a, b, c, d, tolerance(1.0)).unwrap();
    assert!(crossing.minimum_squared_distance.contains(0.0));
    assert!((crossing.pair.parameters[0] - 0.5).abs() < 1.0e-12);
    let [a, b, c, d] = points([
        [0., 0., 0.],
        [1e6, 0., 0.],
        [5e5, 1., 0.],
        [5e5 + 1e-3, 2., 0.],
    ]);
    let unequal = closest_segment_pair_checked(a, b, c, d, tolerance(1e6)).unwrap();
    assert!(unequal.minimum_squared_distance.contains(1.0));
    assert!((unequal.pair.points[0].x - 5e5).abs() < 1e-8);
}

#[test]
fn checked_rejects_nonfinite_unrepresentable_and_insufficient_precision_without_fallback() {
    let zero = XYZ::new(0.0, 0.0, 0.0);
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            closest_segment_pair_checked(zero, zero, zero, XYZ::new(value, 0., 0.), tolerance(1.)),
            Err(SegmentPairError::NonFiniteInput)
        );
    }
    let result = closest_segment_pair_checked(
        zero,
        XYZ::new(1e200, 0., 0.),
        XYZ::new(0., 1e200, 0.),
        XYZ::new(1e200, 1e200, 0.),
        tolerance(1.),
    );
    assert_eq!(result, Err(SegmentPairError::NumericRange));
    let [a, b, c, d] = points([[0., 0., 0.], [1., 0., 0.], [0.5, 1., 0.], [2., 2., 0.]]);
    let tiny = Tolerance::new(1e-30, 0., 1e-8, 1e-10).unwrap();
    assert_eq!(
        closest_segment_pair_checked(a, b, c, d, tiny),
        Err(SegmentPairError::PrecisionNotMet)
    );
    let native = closest_segment_pair(a, b, c, d);
    assert_eq!(native.parameters, [0.5, 0.0]);
}
