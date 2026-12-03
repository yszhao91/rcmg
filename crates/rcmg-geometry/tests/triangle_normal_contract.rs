//! 有向单位法向的解析oracle；不调用另一份叉积实现作为期望值。
use rcmg_core::XYZ;
use rcmg_geometry::{TriangleNormalError, triangle_unit_normal_f32};

const ORDERS: [([usize; 3], f64); 6] = [
    ([0, 1, 2], 1.),
    ([0, 2, 1], -1.),
    ([1, 0, 2], -1.),
    ([1, 2, 0], 1.),
    ([2, 0, 1], 1.),
    ([2, 1, 0], -1.),
];

fn assert_normal(points: [XYZ<f32>; 3], expected: XYZ<f64>) {
    for (order, sign) in ORDERS {
        let actual = triangle_unit_normal_f32(order.map(|index| points[index]))
            .unwrap()
            .expect("解析三角形不共线");
        assert!(
            [actual.x, actual.y, actual.z]
                .into_iter()
                .all(f64::is_finite)
        );
        assert!((actual.length_squared() - 1.).abs() < 1e-14);
        assert!((actual - expected * sign).length() < 1e-14);
    }
}

#[test]
fn exact_input_extremes_do_not_require_an_absolute_area_cutoff() {
    for scale in [
        f32::from_bits(1),
        2_f32.powi(-80),
        1.,
        2_f32.powi(80),
        f32::MAX,
    ] {
        assert_normal(
            [XYZ::ZERO, XYZ::new(scale, 0., 0.), XYZ::new(0., scale, 0.)],
            XYZ::new(0., 0., 1.),
        );
    }
}

#[test]
fn translated_oblique_planes_preserve_component_ratios_and_winding() {
    let expected = XYZ::new(1., 2., 3.) / 14_f64.sqrt();
    for exponent in [-80, -24, 0, 24, 80] {
        let scale = 2_f32.powi(exponent);
        let a = XYZ::new(4., 5., 6.) * scale;
        assert_normal(
            [
                a,
                a + XYZ::new(2., -1., 0.) * scale,
                a + XYZ::new(3., 0., -1.) * scale,
            ],
            expected,
        );
    }
}

#[test]
fn expansion_retains_extreme_cancellation_lost_by_a_wide_difference() {
    let minimum = f32::from_bits(1);
    assert_normal(
        [
            XYZ::new(f32::MAX, f32::MAX, 0.),
            XYZ::ZERO,
            XYZ::new(minimum, minimum * 2., 0.),
        ],
        XYZ::new(0., 0., -1.),
    );
}

#[test]
fn strict_degeneracy_and_nonfinite_input_are_different_results() {
    for scale in [f32::from_bits(1), 1., 2_f32.powi(120)] {
        let point = XYZ::new(scale, scale, scale);
        for points in [[XYZ::ZERO, point, point * 2.], [point; 3]] {
            assert_eq!(triangle_unit_normal_f32(points), Ok(None));
        }
    }
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert_eq!(
            triangle_unit_normal_f32([XYZ::ZERO, XYZ::new(value, 0., 0.), XYZ::new(0., 1., 0.)]),
            Err(TriangleNormalError::NonFiniteInput)
        );
    }
}
