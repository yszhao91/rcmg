//! 解析三维秩与数值域反例；不以待测叉积或谓词生成期望值。
use rcmg_core::XYZ;
use rcmg_geometry::{PredicateError, collinear3d_checked};

#[test]
fn all_coordinate_projections_and_duplicate_points_have_explicit_meaning() {
    for last in [XYZ::new(0., 1., 0.), XYZ::new(0., 0., 1.)] {
        assert_eq!(
            collinear3d_checked([XYZ::ZERO, XYZ::new(1., 0., 0.), last]),
            Ok(false)
        );
    }
    assert_eq!(
        collinear3d_checked([XYZ::ZERO, XYZ::new(0., 1., 0.), XYZ::new(0., 0., 1.)]),
        Ok(false)
    );
    assert_eq!(
        collinear3d_checked([XYZ::new(-2., -4., -6.), XYZ::ZERO, XYZ::new(1., 2., 3.)]),
        Ok(true)
    );
    assert_eq!(collinear3d_checked([XYZ::ZERO; 3]), Ok(true));
}

#[test]
fn ordinary_f64_subtraction_does_not_decide_f32_source_topology() {
    let points = [
        XYZ::new(1e30_f32, 1e30, 0.),
        XYZ::ZERO,
        XYZ::new(0., 1e-30, 0.),
    ];
    let wide = points.map(|p| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z)));
    assert_eq!(collinear3d_checked(wide), Ok(false));
}

#[test]
fn nonfinite_and_uncertifiable_ranges_remain_distinct_from_collinearity() {
    assert_eq!(
        collinear3d_checked([XYZ::ZERO, XYZ::new(1., 0., 0.), XYZ::new(0., 1., f64::NAN)]),
        Err(PredicateError::NonFiniteInput)
    );
    assert_eq!(
        collinear3d_checked([XYZ::ZERO, XYZ::new(1e300, 0., 0.), XYZ::new(0., 1e-300, 0.)]),
        Err(PredicateError::UnsupportedDynamicRange)
    );
}
