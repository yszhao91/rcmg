use super::analytic::{points, tolerance};
use rcmg_geometry::segment_pair::{closest_segment_pair, closest_segment_pair_checked};

#[test]
fn checked_exchange_reversal_translation_and_scale_preserve_metric_not_nonunique_parameters() {
    let original = points([[0., 0., 0.], [1., 0., 0.], [0.5, 1., 0.], [2., 2., 0.]]);
    for scale in [1e-100, 1e-12, 1e-3, 1., 1e6, 1e100] {
        let [a, b, c, d] = original.map(|p| p * scale);
        for [e, f, g, h] in [
            [a, b, c, d],
            [c, d, a, b],
            [b, a, c, d],
            [a, b, d, c],
            [b, a, d, c],
        ] {
            let result = closest_segment_pair_checked(e, f, g, h, tolerance(scale)).unwrap();
            let expected = scale * scale;
            assert!(
                result.minimum_squared_distance.contains(expected),
                "scale={scale}: {result:?}"
            );
            assert!((result.pair.squared_distance / expected - 1.).abs() < 1e-12);
        }
    }
    let offset = rcmg_core::XYZ::new(123., -456., 789.);
    let [a, b, c, d] = original.map(|p| p + offset);
    let translated = closest_segment_pair_checked(a, b, c, d, tolerance(1.)).unwrap();
    assert!(translated.minimum_squared_distance.contains(1.));
    assert_eq!(translated.pair.parameters, [0.5, 0.]);
}

#[test]
fn exact_rational_critical_point_oracle_covers_independent_endpoint_and_interior_regions() {
    for (raw, numerator, denominator) in super::golden::CASES {
        let [a, b, c, d] = points(*raw);
        let expected = *numerator as f64 / *denominator as f64;
        let checked = closest_segment_pair_checked(a, b, c, d, tolerance(10.)).unwrap();
        // 有理数转f64可能落在真实值一侧；只将独立oracle本身的舍入界加入比较。
        let oracle_ulp = f64::EPSILON * expected.abs().max(1.);
        assert!(checked.minimum_squared_distance.lower() <= expected + oracle_ulp);
        assert!(checked.minimum_squared_distance.upper() >= expected - oracle_ulp);
        let native = closest_segment_pair(a, b, c, d);
        assert!(
            (native.squared_distance - expected).abs() <= oracle_ulp * 64.,
            "{raw:?}"
        );
    }
}

#[test]
fn large_common_offsets_adjacent_f32_and_subnormal_inputs_keep_explicit_qualification() {
    let base = 1e16;
    let [a, b, c, d] = points([
        [base, 0., 0.],
        [base + 4., 0., 0.],
        [base + 2., 1., 0.],
        [base + 8., 3., 0.],
    ]);
    let native = closest_segment_pair(a, b, c, d);
    assert_eq!(native.points[0], rcmg_core::XYZ::new(base + 2., 0., 0.));
    // 该绝对偏移下，保守区间不能签发微米证书；拒绝而不冒充全f64支持。
    assert!(matches!(
        closest_segment_pair_checked(a, b, c, d, tolerance(1.)),
        Err(rcmg_geometry::segment_pair::SegmentPairError::PrecisionNotMet)
    ));
    let x = 1e8_f32;
    let next = f32::from_bits(x.to_bits() + 1);
    let v = |x, y| rcmg_core::XYZ::new(x, y, 0_f32);
    let adjacent = closest_segment_pair(v(x, 0.), v(next, 0.), v(next, 1.), v(next, 2.));
    assert_eq!(adjacent.parameters, [1., 0.]);
    assert_eq!(adjacent.squared_distance, 1.);
    let tiny = f64::from_bits(1);
    let z = rcmg_core::XYZ::new(0., 0., 0.);
    let end = rcmg_core::XYZ::new(tiny, 0., 0.);
    assert_eq!(closest_segment_pair(z, end, end, end).parameters, [1., 0.]);
    let subnormal_tolerance = rcmg_scalar::Tolerance::new(tiny, 0., 1e-8, 1e-10).unwrap();
    assert!(matches!(
        closest_segment_pair_checked(z, end, end, end, subnormal_tolerance),
        Err(rcmg_geometry::segment_pair::SegmentPairError::NumericRange)
    ));
    assert!(matches!(
        closest_segment_pair_checked(
            rcmg_core::XYZ::new(-1e308, 0., 0.),
            rcmg_core::XYZ::new(1e308, 0., 0.),
            z,
            z,
            tolerance(1.)
        ),
        Err(rcmg_geometry::segment_pair::SegmentPairError::NumericRange)
    ));
}
