//! 公共凸包界的独立结构/端点/权重负控，不依赖CAD作者。
use super::*;
use crate::NurbsCurve;
use alloc::vec;

fn point(x: f64) -> XYZ<f64> {
    XYZ::new(x, x * 2.0, 0.0)
}

#[test]
fn local_controls_bound_only_requested_span_in_either_direction_without_cloning_source() {
    let controls = [
        point(3.0),
        point(3.0),
        point(3.0),
        point(100.0),
        point(200.0),
        point(300.0),
        point(400.0),
    ];
    let weights = [1.0, 2.0, 4.0, 1.0, 1.0, 1.0, 1.0];
    let knots = [0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 3.0];
    for range in [(0.25, 0.75), (0.75, 0.25)] {
        assert_eq!(
            interval_control_bounds(&controls, &weights, &knots, 2, range),
            Some((point(3.0), point(3.0)))
        );
    }
    let bounds = interval_control_bounds(&controls, &weights, &knots, 2, (0.5, 1.5)).unwrap();
    assert_eq!(bounds, (point(3.0), point(200.0)));
    assert_eq!(controls[3], point(100.0));
}

#[test]
fn closed_interval_endpoint_at_discontinuous_knot_includes_right_span() {
    let controls = [point(0.0), point(0.0), point(100.0), point(100.0)];
    let knots = [0.0, 0.0, 1.0, 1.0, 2.0, 2.0];
    let bounds = interval_control_bounds(&controls, &[1.0; 4], &knots, 1, (0.5, 1.0)).unwrap();
    assert_eq!(bounds, (point(0.0), point(100.0)));
    let actual = NurbsCurve::new(controls.to_vec(), vec![1.0; 4], knots.to_vec(), 1);
    assert_eq!(actual.evaluate(1.0), point(100.0));
}

#[test]
fn positive_weights_full_domain_bound_contains_actual_curve_but_is_not_a_tightness_claim() {
    let controls = [point(0.0), point(4.0), point(1.0), point(3.0)];
    let knots = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let weights = [1.0, 0.25, 8.0, 2.0];
    let (minimum, maximum) =
        interval_control_bounds(&controls, &weights, &knots, 3, (0.0, 1.0)).unwrap();
    assert_eq!((minimum, maximum), (point(0.0), point(4.0)));
    let curve = NurbsCurve::new(controls.to_vec(), weights.to_vec(), knots.to_vec(), 3);
    for i in 0..=256 {
        let value = curve.evaluate(f64::from(i) / 256.0);
        assert!(value.x >= minimum.x && value.x <= maximum.x);
        assert!(value.y >= minimum.y && value.y <= maximum.y);
    }
}

#[test]
fn zero_negative_nonfinite_weights_and_nonfinite_controls_have_no_certificate() {
    let mut controls = [point(0.0), point(1.0)];
    let knots = [0.0, 0.0, 1.0, 1.0];
    for invalid in [0.0, -1.0, f64::INFINITY, f64::NAN] {
        assert!(
            interval_control_bounds(&controls, &[1.0, invalid], &knots, 1, (0.0, 1.0)).is_none()
        );
    }
    controls[1].x = f64::INFINITY;
    assert!(interval_control_bounds(&controls, &[1.0; 2], &knots, 1, (0.0, 1.0)).is_none());
}

#[test]
fn malformed_knots_degree_sizes_and_outside_ranges_return_none_without_panicking() {
    let controls = [point(0.0), point(1.0)];
    for knots in [
        [0.0, 1.0, 0.0, 1.0],
        [0.0, 0.0, 0.0, 1.0],
        [0.0, 0.0, 1.0, f64::INFINITY],
    ] {
        assert!(interval_control_bounds(&controls, &[1.0; 2], &knots, 1, (0.0, 1.0)).is_none());
    }
    let knots = [0.0, 0.0, 1.0, 1.0];
    for range in [(-1.0, 1.0), (0.0, 2.0), (0.5, 0.5), (0.0, f64::NAN)] {
        assert!(interval_control_bounds(&controls, &[1.0; 2], &knots, 1, range).is_none());
    }
    assert!(interval_control_bounds(&controls, &[1.0], &knots, 1, (0.0, 1.0)).is_none());
    assert!(interval_control_bounds(&controls, &[1.0; 2], &knots, 0, (0.0, 1.0)).is_none());
}

#[test]
fn f32_uses_same_borrowed_contract_without_widening_or_reparameterization() {
    let controls = [XYZ::new(2.0_f32, 3.0, 0.0); 2];
    assert_eq!(
        interval_control_bounds(&controls, &[1.0; 2], &[0.0, 0.0, 1.0, 1.0], 1, (0.0, 1.0)),
        Some((controls[0], controls[0]))
    );
}
