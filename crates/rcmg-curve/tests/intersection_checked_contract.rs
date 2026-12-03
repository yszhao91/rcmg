//! 公共入口的未知/预算/叶域和NURBS收紧合同；不把采样结果当完整性oracle。
use rcmg_core::XYZ;
use rcmg_curve::{
    Curve, CurveIntersectionError, CurveIntersectionOptions, NurbsCurve, UnresolvedReason,
    curve_curve_intersection, curve_curve_intersection_with_options, intersect_curves,
};
use std::cell::Cell;

struct Arch {
    leaf: Cell<(f64, f64)>,
    has_bounds: bool,
}
impl Arch {
    fn new(has_bounds: bool) -> Self {
        Self {
            leaf: Cell::new((0., 1.)),
            has_bounds,
        }
    }
}
impl Curve<f64> for Arch {
    fn evaluate(&self, t: f64) -> XYZ<f64> {
        let leaf = self.leaf.get();
        assert!(t >= leaf.0 && t <= leaf.1, "精化越出当前叶区: {t} {leaf:?}");
        XYZ::new(t, 4. * t * (1. - t), 0.)
    }
    fn tangent(&self, t: f64) -> XYZ<f64> {
        self.derivative(t).normalize()
    }
    fn derivative(&self, t: f64) -> XYZ<f64> {
        XYZ::new(1., 4. - 8. * t, 0.)
    }
    fn parameter_range(&self) -> (f64, f64) {
        (0., 1.)
    }
    fn conservative_bounds(&self, range: (f64, f64)) -> Option<(XYZ<f64>, XYZ<f64>)> {
        self.leaf.set(range);
        self.has_bounds
            .then(|| {
                rcmg_curve::bezier::interval_control_bounds(
                    &[XYZ::ZERO, XYZ::new(0.5, 2., 0.), XYZ::X],
                    range,
                )
            })
            .flatten()
    }
}
fn line(y: f64) -> NurbsCurve<f64> {
    NurbsCurve::new(
        vec![XYZ::new(0., y, 0.), XYZ::new(1., y, 0.)],
        vec![1.; 2],
        vec![0., 0., 1., 1.],
        1,
    )
}

#[test]
fn refinement_never_leaves_current_leaf_and_both_public_names_share_the_report() {
    let first = Arch::new(true);
    let second = line(255. / 256.);
    let report = curve_curve_intersection(&first, &second, 1e-9).unwrap();
    assert!(report.is_complete_within_tolerance(), "{report:?}");
    assert_eq!(report.intersections.len(), 2);
    let alias = intersect_curves(&first, &second, 1e-9, 32).unwrap();
    assert_eq!(report, alias);
}

#[test]
fn absent_certificate_retains_unknown_instead_of_proving_disjoint() {
    let report = curve_curve_intersection(&Arch::new(false), &line(255. / 256.), 1e-9).unwrap();
    assert!(report.intersections.is_empty());
    assert!(!report.is_complete_within_tolerance());
    assert_eq!(report.unresolved.len(), 1);
    assert_eq!(
        report.unresolved[0].reason,
        UnresolvedReason::MissingConservativeBounds
    );
}

#[test]
fn node_and_depth_budgets_preserve_unresolved_parameter_rectangles() {
    for options in [
        CurveIntersectionOptions {
            maximum_regions: 1,
            ..CurveIntersectionOptions::new(1e-9)
        },
        CurveIntersectionOptions {
            maximum_depth: 1,
            ..CurveIntersectionOptions::new(1e-9)
        },
    ] {
        let report =
            curve_curve_intersection_with_options(&Arch::new(true), &line(255. / 256.), options)
                .unwrap();
        assert!(!report.is_complete_within_tolerance(), "{report:?}");
        assert!(report.visited_regions <= options.maximum_regions);
        assert!(report.unresolved.iter().all(|r| matches!(
            r.reason,
            UnresolvedReason::RegionBudget | UnresolvedReason::DepthBudget
        )));
    }
}

#[test]
fn invalid_tolerances_and_zero_budget_are_explicit_errors() {
    for tolerance in [0., -1., f64::NAN, f64::INFINITY] {
        assert_eq!(
            curve_curve_intersection(&Arch::new(true), &line(0.5), tolerance),
            Err(CurveIntersectionError::InvalidInput)
        );
    }
    let options = CurveIntersectionOptions {
        maximum_regions: 0,
        ..CurveIntersectionOptions::new(1e-9)
    };
    assert_eq!(
        curve_curve_intersection_with_options(&Arch::new(true), &line(0.5), options),
        Err(CurveIntersectionError::InvalidInput)
    );
}

struct InvalidCurve {
    bounds_invalid: bool,
}
impl Curve<f64> for InvalidCurve {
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
        if self.bounds_invalid {
            Some((XYZ::X, XYZ::ZERO))
        } else {
            Some((XYZ::ZERO, XYZ::new(1., 1., 0.)))
        }
    }
}
#[test]
fn nonfinite_evaluation_and_malformed_certificates_are_not_misses() {
    assert_eq!(
        curve_curve_intersection(
            &InvalidCurve {
                bounds_invalid: false
            },
            &line(0.5),
            1e-9
        ),
        Err(CurveIntersectionError::NonFiniteEvaluation)
    );
    assert_eq!(
        curve_curve_intersection(
            &InvalidCurve {
                bounds_invalid: true
            },
            &line(0.5),
            1e-9
        ),
        Err(CurveIntersectionError::InvalidBounds)
    );
}

#[test]
fn nurbs_bounds_really_shrink_inside_one_span_and_preserve_weighted_curve() {
    let curve = NurbsCurve::new(
        vec![XYZ::ZERO, XYZ::new(0.5, 2., 0.), XYZ::X],
        vec![1., 0.25, 2.],
        vec![2., 2., 2., 6., 6., 6.],
        2,
    );
    let broad = curve.conservative_bounds((2., 6.)).unwrap();
    let tight = curve.conservative_bounds((3.999999, 4.000001)).unwrap();
    assert!(tight.1.x - tight.0.x < (broad.1.x - broad.0.x) * 1e-3);
    assert!(tight.1.y - tight.0.y < (broad.1.y - broad.0.y) * 1e-3);
    // 正中t=4的基函数是[1/4,1/2,1/4]，用独立有理式给出点。
    let denominator = 0.25 + 0.5 * 0.25 + 0.25 * 2.;
    let expected = XYZ::new(
        (0.5 * 0.25 * 0.5 + 0.25 * 2.) / denominator,
        (0.5 * 0.25 * 2.) / denominator,
        0.,
    );
    assert!(tight.0.x <= expected.x && expected.x <= tight.1.x);
    assert!(tight.0.y <= expected.y && expected.y <= tight.1.y);
    assert_eq!(
        tight,
        curve.conservative_bounds((4.000001, 3.999999)).unwrap()
    );
}
