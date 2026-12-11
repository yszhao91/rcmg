//! 真三维斜平面与非法外部提供者，不能只用XY示例证明全部平面合同。
use rcmg_core::XYZ;
use rcmg_curve::{Curve, CurveIntersectionError, ParametricCurve, curve_plane_intersection};
use rcmg_geometry::Plane;
#[test]
fn spatial_curve_oblique_plane_and_normal_rescaling_keep_the_same_roots() {
    let origin = XYZ::new(1024.0, -512.0, 256.0);
    let curve = ParametricCurve::<f64>::Bezier {
        control_points: vec![
            XYZ::new(0., -1., 0.) + origin,
            XYZ::new(1., 1., 1.) + origin,
            XYZ::new(2., 1., 2.) + origin,
            XYZ::new(3., -1., 3.) + origin,
        ],
    };
    // dot((2,-6,-1),P(u)-origin)=6-33u+36u²，两个独立解析根1/4与2/3。
    for factor in [-5e-100, 1., 1e100] {
        let plane = Plane {
            origin,
            normal: XYZ::new(2., -6., -1.) * factor,
        };
        let report = curve_plane_intersection(&curve, &plane, 1e-8).unwrap();
        assert!(report.is_complete_within_tolerance(), "{report:?}");
        let mut hits = report.intersections;
        hits.sort_by(|a, b| a.t1.total_cmp(&b.t1));
        assert_eq!(hits.len(), 2);
        for (hit, expected) in hits.iter().zip([0.25, 2. / 3.]) {
            assert!((hit.t1 - expected).abs() < 1e-7);
            let residual = (hit.point - origin).dot(plane.normal.try_normalize().unwrap());
            assert!(residual.abs() <= 1e-8);
            assert!(hit.point.z != origin.z);
        }
    }
}
#[test]
fn malformed_bounds_and_nonfinite_provider_values_are_explicit_errors() {
    struct External(bool);
    impl Curve<f64> for External {
        fn evaluate(&self, _: f64) -> XYZ<f64> {
            XYZ::new(f64::NAN, 0., 0.)
        }
        fn tangent(&self, _: f64) -> XYZ<f64> {
            XYZ::X
        }
        fn derivative(&self, _: f64) -> XYZ<f64> {
            XYZ::X
        }
        fn parameter_range(&self) -> (f64, f64) {
            (0., 1.)
        }
        fn conservative_bounds(&self, _: (f64, f64)) -> Option<(XYZ<f64>, XYZ<f64>)> {
            self.0.then_some((XYZ::X, XYZ::ZERO))
        }
    }
    assert_eq!(
        curve_plane_intersection(&External(true), &Plane::xz(), 1e-6),
        Err(CurveIntersectionError::InvalidBounds)
    );
    assert_eq!(
        curve_plane_intersection(&External(false), &Plane::xz(), 1e-6),
        Err(CurveIntersectionError::NonFiniteEvaluation)
    );
}
