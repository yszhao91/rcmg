use super::*;
use rcmg_core::XYZ;

#[test]
fn translated_profiles_use_exact_curve_extrusion_with_native_edge_parameters() {
    let outer = CurveGeometry::Nurbs(rcmg_curve::NurbsCurve::new(
        vec![XYZ::new(0.0, 0.0, 0.75), XYZ::new(2.0, 0.0, 0.75)],
        vec![1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        1,
    ));
    let inner = CurveGeometry::Line {
        start: XYZ::new(0.0, 0.0, 0.0),
        end: XYZ::new(2.0, 0.0, 0.0),
    };
    let surface = side_surface(&inner, (0.0, 1.0), &outer, (0.0, 1.0), true, true, 1.0e-6);
    let SurfaceGeometry::CurveExtrusion { profile, direction } = surface else {
        panic!("精确平移的线母线应使用内核已有的精确拉伸面");
    };
    assert!(matches!(profile, CurveGeometry::Line { .. }));
    assert_eq!(direction, XYZ::new(0.0, 0.0, 0.75));
}

#[test]
fn unmatched_parameterization_keeps_general_ruled_loft_fallback() {
    let inner = CurveGeometry::Line {
        start: XYZ::new(0.0, 0.0, 0.0),
        end: XYZ::new(1.0, 0.0, 0.0),
    };
    let outer = CurveGeometry::Line {
        start: XYZ::new(0.0, 0.0, 1.0),
        end: XYZ::new(1.0, 0.0, 1.0),
    };
    let surface = side_surface(&inner, (0.0, 1.0), &outer, (0.0, 0.5), false, false, 1.0e-6);
    assert!(matches!(surface, SurfaceGeometry::CurveLoft { .. }));
}
