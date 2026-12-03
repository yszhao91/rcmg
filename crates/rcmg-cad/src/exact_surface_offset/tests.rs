use super::*;

#[test]
fn planar_surface_offset_keeps_an_analytic_translation_vector() {
    let support = SurfaceGeometry::Offset {
        base: Box::new(SurfaceGeometry::Plane(rcmg_surface::PlaneSurface::xy())),
        distance: -2.5,
    };
    assert_eq!(
        planar_offset_vector(&support),
        Some(XYZ::new(0.0, 0.0, -2.5))
    );
}

#[test]
fn planar_curve_translation_preserves_circular_arc_geometry() {
    let source = CurveGeometry::CircularArc {
        center: XYZ::new(1.0, 2.0, 3.0),
        normal: XYZ::new(0.0, 0.0, 1.0),
        reference_direction: XYZ::new(1.0, 0.0, 0.0),
        radius: 2.0,
        start_angle: 0.25,
        end_angle: 1.5,
    };
    let translated = translate_planar_curve(&source, XYZ::new(0.0, 0.0, 4.0)).unwrap();
    let CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        radius,
        start_angle,
        end_angle,
    } = translated
    else {
        panic!("平移圆弧必须继续保持解析圆弧类型");
    };
    assert_eq!(center, XYZ::new(1.0, 2.0, 7.0));
    assert_eq!(normal, XYZ::new(0.0, 0.0, 1.0));
    assert_eq!(reference_direction, XYZ::new(1.0, 0.0, 0.0));
    assert_eq!(radius, 2.0);
    assert_eq!(start_angle, 0.25);
    assert_eq!(end_angle, 1.5);
}
