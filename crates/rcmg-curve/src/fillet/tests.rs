use super::*;
use crate::offset::{OffsetCurve, fillet_offset_checked};
use alloc::vec;
use rcmg_core::XYZ;

fn right_angle() -> ConstantFillet<f64> {
    constant_fillet(-XYZ::X, XYZ::ZERO, XYZ::Y, 0.2)
        .unwrap()
        .unwrap()
}

#[test]
fn arc_has_analytic_radius_and_tangent_endpoints() {
    let fillet = right_angle();
    let center = XYZ::new(-0.2, 0.2, 0.0);
    assert!((fillet.arc.center - center).length() < 1e-14);
    assert!((fillet.start - XYZ::new(-0.2, 0.0, 0.0)).length() < 1e-14);
    assert!((fillet.end - XYZ::new(0.0, 0.2, 0.0)).length() < 1e-14);
    assert!((fillet.arc.tangent(0.0) - XYZ::X).length() < 1e-14);
    assert!((fillet.arc.tangent(1.0) - XYZ::Y).length() < 1e-14);
    for point in fillet.sample(32).unwrap() {
        assert!(((point - center).length() - 0.2).abs() < 1e-14);
    }
}

#[test]
fn acute_obtuse_and_rotated_corners_preserve_edge_tangency() {
    for angle in [0.2_f64, 0.8, 2.0, 3.0] {
        let a = XYZ::new(0.0, 1.0, 0.0);
        let b = XYZ::new(angle.sin(), angle.cos(), 0.0);
        let corner = XYZ::new(7.0, -2.0, 3.0);
        let fillet = constant_fillet(corner + a * 10.0, corner, corner + b * 10.0, 0.1)
            .unwrap()
            .unwrap();
        assert!((fillet.arc.tangent(0.0) + a).length() < 1e-12);
        assert!((fillet.arc.tangent(1.0) - b).length() < 1e-12);
        for point in fillet.sample(16).unwrap() {
            assert!(((point - fillet.arc.center).length() - 0.1).abs() < 1e-13);
        }
    }
}

#[test]
fn invalid_geometry_and_budget_have_explicit_errors() {
    assert_eq!(
        constant_fillet(-XYZ::X, XYZ::<f64>::ZERO, XYZ::Y, 0.0),
        Err(FilletError::InvalidRadius)
    );
    assert_eq!(
        constant_fillet(-XYZ::X, XYZ::<f64>::ZERO, XYZ::Y, f64::NAN),
        Err(FilletError::InvalidRadius)
    );
    assert_eq!(
        constant_fillet(XYZ::ZERO, XYZ::<f64>::ZERO, XYZ::Y, 0.2),
        Err(FilletError::InvalidGeometry)
    );
    assert_eq!(
        constant_fillet(XYZ::X, XYZ::<f64>::ZERO, XYZ::X, 0.2),
        Err(FilletError::InvalidGeometry)
    );
    assert_eq!(
        constant_fillet(-XYZ::X, XYZ::<f64>::ZERO, XYZ::X, 0.2),
        Ok(None)
    );
    assert_eq!(
        constant_fillet(-XYZ::X, XYZ::<f64>::ZERO, XYZ::Y, 2.0),
        Err(FilletError::RadiusTooLarge)
    );
    let fitted = constant_fillet(-XYZ::X, XYZ::<f64>::ZERO, XYZ::Y, 1.0)
        .unwrap()
        .unwrap();
    assert_eq!(fitted.start, -XYZ::X);
    assert_eq!(fitted.end, XYZ::Y);
    let fillet = right_angle();
    assert_eq!(fillet.sample(0), Err(FilletError::InvalidSampling));
    assert_eq!(fillet.sample(usize::MAX), Err(FilletError::SampleBudget));
    assert_eq!(
        fillet.sample_with_tolerance(1e-12, 1),
        Err(FilletError::SampleBudget)
    );
}

#[test]
fn tolerance_sampling_bounds_true_circle_sagitta() {
    let fillet = right_angle();
    let tolerance = 1e-5;
    let points = fillet.sample_with_tolerance(tolerance, 4096).unwrap();
    for chord in points.windows(2) {
        let midpoint = (chord[0] + chord[1]) * 0.5;
        assert!(0.2 - (midpoint - fillet.arc.center).length() <= tolerance);
    }
    assert!(points.len() > fillet.sample_with_tolerance(0.01, 4096).unwrap().len());
}

#[test]
fn offset_rounding_uses_circle_and_rejects_overlapping_neighbors() {
    let mut curve = OffsetCurve {
        points: vec![-XYZ::X, XYZ::<f64>::ZERO, XYZ::Y],
        parameters: vec![0.0, 0.5, 1.0],
        has_self_intersection: false,
    };
    let points = fillet_offset_checked(&curve, 0.2, 1e-4).unwrap();
    assert_eq!(points[0], -XYZ::X);
    assert_eq!(points[points.len() - 1], XYZ::Y);
    for point in &points[1..points.len() - 1] {
        assert!(((*point - XYZ::new(-0.2, 0.2, 0.0)).length() - 0.2).abs() < 1e-13);
    }
    curve.points = vec![
        XYZ::new(-1.0, 0.0, 0.0),
        XYZ::ZERO,
        XYZ::new(0.0, 0.3, 0.0),
        XYZ::new(1.0, 0.3, 0.0),
    ];
    assert_eq!(
        fillet_offset_checked(&curve, 0.2, 1e-4),
        Err(FilletError::RadiusTooLarge)
    );
}

#[test]
fn endpoint_roundoff_is_scale_aware_and_does_not_accept_real_overrun() {
    for degrees in [20.0_f64, 30.0, 60.0, 100.0, 135.0, 170.0] {
        let angle = degrees.to_radians();
        for scale in [1e-100, 1.0, 1e100] {
            let first = XYZ::X * scale;
            let last = XYZ::new(angle.cos(), angle.sin(), 0.0) * scale;
            let radius = (angle * 0.5).tan() * scale;
            let fillet = constant_fillet(first, XYZ::ZERO, last, radius)
                .unwrap()
                .unwrap();
            assert!((fillet.start - first).length() / scale < 2e-14);
            assert!((fillet.end - last).length() / scale < 2e-14);
            assert_eq!(
                constant_fillet(first, XYZ::ZERO, last, radius * (1.0 + 1e-10)),
                Err(FilletError::RadiusTooLarge)
            );
        }
        let angle = (degrees as f32).to_radians();
        for scale in [1e-10_f32, 1.0, 1e10] {
            let first = XYZ::X * scale;
            let last = XYZ::new(angle.cos(), angle.sin(), 0.0) * scale;
            let radius = (angle * 0.5).tan() * scale;
            let fillet = constant_fillet(first, XYZ::ZERO, last, radius)
                .unwrap()
                .unwrap();
            assert!((fillet.start - first).length() / scale < 4e-6);
            assert!((fillet.end - last).length() / scale < 4e-6);
            assert_eq!(
                constant_fillet(first, XYZ::ZERO, last, radius * (1.0 + 1e-4)),
                Err(FilletError::RadiusTooLarge)
            );
        }
    }
}

#[test]
fn touching_neighbor_fillets_share_the_same_roundoff_rule() {
    for angle in [20.0_f64.to_radians(), 30.0_f64.to_radians()] {
        let end = XYZ::X;
        let curve = OffsetCurve {
            points: vec![
                XYZ::new(angle.cos(), angle.sin(), 0.0),
                XYZ::ZERO,
                end,
                end + XYZ::new(-angle.cos(), angle.sin(), 0.0),
            ],
            parameters: vec![],
            has_self_intersection: false,
        };
        let radius = 0.5 * (angle * 0.5).tan();
        assert!(fillet_offset_checked(&curve, radius, 1e-4).is_ok());
        assert_eq!(
            fillet_offset_checked(&curve, radius * (1.0 + 1e-10), 1e-4),
            Err(FilletError::RadiusTooLarge)
        );
    }
}
