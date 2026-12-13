//! 原约束与独立解析位置/整数符号校验，不用舍入交点自证。
use rcmg_core::XY;
use rcmg_geometry::certified_predicates::{HalfPlane2 as H, HalfPlaneError, PredicateSign as S};
fn p(x: f64, y: f64) -> XY<f64> {
    XY::new(x, y)
}

#[test]
fn directed_line_and_original_site_bisector_keep_inside_orientation() {
    let upper = H::left_of_line(p(-2., 0.), p(2., 0.)).unwrap();
    assert_eq!(upper.classify(p(0., 1.)).unwrap(), S::Negative);
    assert_eq!(upper.classify(p(0., 0.)).unwrap(), S::Zero);
    assert_eq!(upper.classify(p(0., -1.)).unwrap(), S::Positive);
    let closer = H::nearer_point(p(0., 0.), p(2., 0.)).unwrap();
    for (x, s) in [(0., S::Negative), (1., S::Zero), (2., S::Positive)] {
        assert_eq!(closer.classify(p(x, 77.)).unwrap(), s)
    }
    let parallel = H::left_of_line(p(1., 0.), p(3., 0.)).unwrap();
    assert!(upper.boundary_intersection(&parallel).unwrap().is_none());
}
#[test]
fn large_translation_and_tiny_scales_preserve_original_constraints() {
    for (origin, scale) in [(0., 1e-30), (0., 1.), (0., 1e30), (1e12, 1.)] {
        let a = p(origin, origin);
        let b = p(origin + 2. * scale, origin);
        let c = p(origin, origin + 2. * scale);
        let x = H::nearer_point(a, b).unwrap();
        let y = H::nearer_point(a, c).unwrap();
        let intersection = x.boundary_intersection(&y).unwrap().unwrap();
        assert!(
            intersection
                .construction()
                .bounds_m
                .iter()
                .all(|i| i.contains(origin + scale))
        );
        assert_eq!(intersection.classify_against(&x).unwrap(), S::Zero);
        let third = H::nearer_point(a, p(origin + 2. * scale, origin + 2. * scale)).unwrap();
        assert_eq!(intersection.classify_against(&third).unwrap(), S::Zero);
        assert_eq!(
            intersection
                .classify_against(&H::nearer_point(a, p(origin + 4. * scale, origin)).unwrap())
                .unwrap(),
            S::Negative
        );
    }
}
#[test]
fn rational_point_classification_does_not_round_one_fifth_to_a_false_boundary() {
    // 有理交点不依赖f64估计值求方向。
    let first = H::left_of_line(p(0., 1.), p(1., -2.)).unwrap();
    let second = H::left_of_line(p(0., 0.), p(1., 2.)).unwrap();
    let q = first.boundary_intersection(&second).unwrap().unwrap();
    // 两线解为(1/5,2/5)，用整数支持线2x-y=0与3x+y=1复核。
    assert!(q.construction().bounds_m[0].contains(0.2));
    assert!(q.construction().bounds_m[1].contains(0.4));
    let same = H::left_of_line(p(0., 1.), p(2., -5.)).unwrap();
    assert_eq!(q.classify_against(&same).unwrap(), S::Zero);
    for y in [1. - f64::EPSILON, 1. + f64::EPSILON] {
        let shifted = H::left_of_line(p(0., y), p(1., y - 3.)).unwrap();
        assert_ne!(q.classify_against(&shifted).unwrap(), S::Zero);
    }
}
#[test]
fn exact_integer_oracle_checks_many_constraint_intersections() {
    for a in -5..=5 {
        for b in -5..=5 {
            let horizontal = H::left_of_line(p(-20., a as f64), p(20., a as f64)).unwrap();
            let vertical = H::left_of_line(p(b as f64, -20.), p(b as f64, 20.)).unwrap();
            let q = horizontal
                .boundary_intersection(&vertical)
                .unwrap()
                .unwrap();
            for c in -2..=2 {
                let line = H::left_of_line(p(c as f64, 0.), p(c as f64 + 1., 1.)).unwrap();
                let integer = b - c - a;
                let expected = if integer < 0 {
                    S::Negative
                } else if integer > 0 {
                    S::Positive
                } else {
                    S::Zero
                };
                assert_eq!(q.classify_against(&line).unwrap(), expected);
            }
        }
    }
}
#[test]
fn invalid_support_and_nonfinite_inputs_are_explicit() {
    assert_eq!(
        H::nearer_point(p(0., 0.), p(-0., 0.)).unwrap_err(),
        HalfPlaneError::DegenerateSupport
    );
    assert!(H::left_of_line(p(0., 0.), p(f64::NAN, 1.)).is_err());
    let line = H::left_of_line(p(0., 0.), p(1., 0.)).unwrap();
    assert!(line.classify(p(f64::INFINITY, 1.)).is_err());
}
