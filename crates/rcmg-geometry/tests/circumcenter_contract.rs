//! 独立解析几何与二进制消减例；输入位模式/区间包围比调用同一核自证更重要。
use rcmg_geometry::{
    Point2, Triangle2,
    certified_predicates::{CircumcenterError, PredicateError},
};

#[test]
fn large_translation_does_not_square_world_origin_in_the_legacy_approximate_entry() {
    for origin in [0., 1e8, 1e12] {
        let triangle = Triangle2::new(
            Point2::new(origin, origin),
            Point2::new(origin + 1., origin),
            Point2::new(origin, origin + 1.),
        );
        let result = triangle.circumcenter();
        assert_eq!((result.x(), result.y()), (origin + 0.5, origin + 0.5));
        let checked = triangle.circumcenter_checked().unwrap();
        for b in checked.bounds_m {
            assert!(b.contains(origin + 0.5));
        }
    }
}
#[test]
fn analytic_centers_are_enclosed_at_small_large_and_reversed_scales() {
    for scale in [1e-30, 1e-5, 1., 1e30] {
        for reverse in [false, true] {
            let b = Point2::new(scale, 0.);
            let c = Point2::new(0., scale);
            let triangle = Triangle2::new(
                Point2::new(0., 0.),
                if reverse { c } else { b },
                if reverse { b } else { c },
            );
            let result = triangle.circumcenter_checked().unwrap();
            assert!(result.bounds_m.iter().all(|b| b.contains(scale * 0.5)));
            assert!(result.bounds_m.iter().all(|b| b.width() < scale * 1e-12));
        }
    }
}
#[test]
fn rounded_zero_determinant_is_not_a_degenerate_triangle() {
    // det((1+e,1),(1,1-e))=-e²，普通binary64乘积却舍入为1后相消成0。
    let e = 2f64.powi(-27);
    assert_eq!((1. + e) * (1. - e) - 1., 0.);
    let triangle = Triangle2::new(
        Point2::new(0., 0.),
        Point2::new(1. + e, 1.),
        Point2::new(1., 1. - e),
    );
    let result = triangle.circumcenter_checked().unwrap();
    assert!(result.used_exact_path);
    // 精确代数中心为(-1/e+1+e/2,1/e+1-e/2)，舍入中心在相应ULP包围内。
    assert!(result.bounds_m[0].contains(-1. / e + 1.));
    assert!(result.bounds_m[1].contains(1. / e + 1.));
    assert!(result.bounds_m.iter().all(|b| b.width() < 1e-4));
    assert!((result.point_m.x - (-1. / e + 1.)).abs() < 1e-5);
}
#[test]
fn nonfinite_collinear_and_unsupported_exponent_inputs_are_explicit() {
    let zero = Point2::new(0., 0.);
    let line = Triangle2::new(zero, Point2::new(1., 0.), Point2::new(2., 0.));
    assert_eq!(
        line.circumcenter_checked().unwrap_err(),
        CircumcenterError::Degenerate
    );
    let invalid = Triangle2::new(zero, Point2::new(f64::NAN, 1.), Point2::new(1., 2.));
    assert_eq!(
        invalid.circumcenter_checked().unwrap_err(),
        CircumcenterError::Predicate(PredicateError::NonFiniteInput)
    );
    let wide = Triangle2::new(zero, Point2::new(1e300, 1e-300), Point2::new(-1e300, 0.));
    assert_eq!(
        wide.circumcenter_checked().unwrap_err(),
        CircumcenterError::Predicate(PredicateError::UnsupportedDynamicRange)
    );
}
