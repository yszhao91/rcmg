use alloc::vec;
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_topo::CurveGeometry;

use super::{BoundedSpatialCertificate, certify_nurbs_circular_arc};

#[test]
fn cubic_arc_approximation_is_certified_over_the_entire_interval() {
    let sweep = 0.08_f32;
    let radius = 13.125_f32;
    let factor = 4.0 / 3.0 * (sweep * 0.25).tan();
    let start = XYZ::new(radius, 0.0, 0.0);
    let end = XYZ::new(radius * sweep.cos(), radius * sweep.sin(), 0.0);
    let controls = vec![
        start,
        start + XYZ::new(0.0, radius * factor, 0.0),
        end + XYZ::new(radius * sweep.sin(), -radius * sweep.cos(), 0.0) * factor,
        end,
    ];
    let nurbs = NurbsCurve::new(
        controls,
        vec![1.0; 4],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        3,
    );
    let arc = circle(radius, sweep);

    let result = certify_nurbs_circular_arc(
        &nurbs,
        (0.0, 1.0),
        &arc,
        (0.0, sweep),
        false,
        1.0e-6,
    );

    assert!(
        matches!(result, BoundedSpatialCertificate::Certified(_)),
        "完整区间证书结果: {result:?}"
    );
}

#[test]
fn hidden_control_net_excursion_is_rejected() {
    let radius = 4.0_f32;
    let sweep = 0.2_f32;
    let start = XYZ::new(radius, 0.0, 0.0);
    let end = XYZ::new(radius * sweep.cos(), radius * sweep.sin(), 0.0);
    let nurbs = NurbsCurve::new(
        vec![
            start,
            start + XYZ::new(0.0, 0.5, 0.25),
            end + XYZ::new(0.0, -0.5, -0.25),
            end,
        ],
        vec![1.0; 4],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        3,
    );

    let result = certify_nurbs_circular_arc(
        &nurbs,
        (0.0, 1.0),
        &circle(radius, sweep),
        (0.0, sweep),
        false,
        1.0e-5,
    );

    assert!(matches!(result, BoundedSpatialCertificate::Rejected(_)));
}

#[test]
fn parameter_direction_contract_is_enforced() {
    let nurbs = NurbsCurve::new(
        vec![XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 1.0, 0.0)],
        vec![1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        1,
    );

    let result = certify_nurbs_circular_arc(
        &nurbs,
        (0.0, 1.0),
        &circle(1.0, core::f32::consts::FRAC_PI_2),
        (core::f32::consts::FRAC_PI_2, 0.0),
        false,
        1.0,
    );

    assert!(matches!(result, BoundedSpatialCertificate::Rejected(_)));
}

fn circle(radius: f32, end_angle: f32) -> CurveGeometry {
    CurveGeometry::CircularArc {
        center: XYZ::ZERO,
        normal: XYZ::new(0.0, 0.0, 1.0),
        reference_direction: XYZ::new(1.0, 0.0, 0.0),
        radius,
        start_angle: 0.0,
        end_angle,
    }
}
