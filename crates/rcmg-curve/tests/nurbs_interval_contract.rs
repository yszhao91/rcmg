//! 有理Bezier等价的原表示条件、非根叶区和宽原生域独立回归。
use rcmg_core::XYZ;
use rcmg_curve::{Curve, NurbsCurve};

#[test]
fn clamped_bounds_exclude_the_actual_f32_nonroot_leaves() {
    let curve = NurbsCurve::new(
        vec![XYZ::ZERO, XYZ::new(0.5_f32, 2., 0.), XYZ::X],
        vec![1.; 3],
        vec![2., 2., 2., 6., 6., 6.],
        2,
    );
    // 独立有理运算：左叶真y-height在[2.08613e-7,2.38415e-7]，右叶严格负。
    let left = (1081343_f32 / 262144., 8650745_f32 / 2097152.);
    let right = (8.25 - left.1, 8.25 - left.0);
    let height = 255. / 256.;
    let before = curve.conservative_bounds(left).unwrap();
    let after = curve.conservative_bounds(right).unwrap();
    assert!(before.0.y > height, "{before:?}");
    assert!(after.1.y < height, "{after:?}");
}

#[test]
fn positive_rational_weights_keep_their_shape_on_a_wide_native_domain() {
    let curve = NurbsCurve::new(
        vec![XYZ::ZERO, XYZ::new(0.5_f64, 2., 0.), XYZ::X],
        vec![1., 2., 4.],
        vec![-1e9, -1e9, -1e9, 3e9, 3e9, 3e9],
        2,
    );
    let bounds = curve
        .conservative_bounds((1e9 - 4000., 1e9 + 4000.))
        .unwrap();
    // 中心参数的有理Bernstein加权点：(2/3,8/9,0)，独立于被测分割。
    let exact = XYZ::new(2. / 3., 8. / 9., 0.);
    assert!(bounds.0.x <= exact.x && exact.x <= bounds.1.x, "{bounds:?}");
    assert!(bounds.0.y <= exact.y && exact.y <= bounds.1.y, "{bounds:?}");
    assert!(bounds.1.x - bounds.0.x < 1e-4);
    assert!(bounds.1.y - bounds.0.y < 1e-4);
    assert_eq!(
        bounds,
        curve
            .conservative_bounds((1e9 + 4000., 1e9 - 4000.))
            .unwrap()
    );
}

#[test]
fn a_multispan_curve_keeps_both_sides_of_a_discontinuous_knot() {
    let curve = NurbsCurve::new(
        vec![
            XYZ::ZERO,
            XYZ::ZERO,
            XYZ::new(100_f64, 0., 0.),
            XYZ::new(100., 0., 0.),
        ],
        vec![1.; 4],
        vec![0., 0., 1., 1., 2., 2.],
        1,
    );
    let bounds = curve.conservative_bounds((0.5, 1.)).unwrap();
    assert!(bounds.0.x <= 0. && bounds.1.x >= 100., "{bounds:?}");
}
