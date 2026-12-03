use super::*;

#[test]
fn reversed_line_range_uses_evaluated_parameter_endpoints() {
    let curve = CurveGeometry::Line {
        start: XYZ::new(0.0, 0.0, 0.0),
        end: XYZ::new(10.0, 0.0, 0.0),
    };
    let pcurve = project_curve(
        &curve,
        (1.0, 0.0),
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
        1.0e-6,
    )
    .unwrap();
    assert_eq!(pcurve.evaluate(1.0).unwrap(), [10.0, 0.0]);
    assert_eq!(pcurve.evaluate(0.0).unwrap(), [0.0, 0.0]);
}

#[test]
fn high_coordinate_circle_accepts_one_ulp_plane_roundoff() {
    let curve = CurveGeometry::CircularArc {
        center: XYZ::new(0.0, 0.0, 12.0_f32.next_up()),
        normal: XYZ::new(0.0, 0.0, 1.0),
        reference_direction: XYZ::new(1.0, 0.0, 0.0),
        radius: 20.0,
        start_angle: -core::f32::consts::FRAC_PI_2,
        end_angle: core::f32::consts::PI * 1.5,
    };
    let pcurve = project_planar_curve(
        &curve,
        (-core::f32::consts::FRAC_PI_2, core::f32::consts::PI * 1.5),
        rcmg_surface::PlaneSurface::new(
            XYZ::new(0.0, 0.0, 12.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ),
        1.0e-7,
    )
    .expect("一个坐标 ULP 的共面尾差必须落在认证预算内");

    assert!(matches!(pcurve, ParametricCurve2D::EllipseArc { .. }));
}
