use rcmg_core::XYZ;
use rcmg_topo::{BRepFace, CurveGeometry, FaceId, LoopId, SurfaceGeometry};

use super::{CylindricalFeatureKind, classify_kind, cylinder};

fn circular_extrusion(direction: XYZ<f32>) -> BRepFace {
    BRepFace::new(
        FaceId(0),
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Arc {
                center: XYZ::new(3.0, -2.0, 0.0),
                radius: 5.0,
                start_angle: 0.0,
                end_angle: core::f32::consts::FRAC_PI_2,
            },
            direction,
        },
        LoopId(0),
    )
}

#[test]
fn axial_circular_curve_extrusion_normalizes_to_cylinder() {
    let recognized = cylinder(
        &circular_extrusion(XYZ::new(0.0, 0.0, 8.0)),
        1.0e-6,
    )
    .expect("轴向圆弧拉伸必须归一化为圆柱曲面");

    assert_eq!(recognized.origin, XYZ::new(3.0, -2.0, 0.0));
    assert_eq!(recognized.axis, XYZ::new(0.0, 0.0, 1.0));
    assert_eq!(recognized.radius, 5.0);
}

#[test]
fn skew_circular_curve_extrusion_is_not_a_cylinder() {
    assert!(
        cylinder(
            &circular_extrusion(XYZ::new(1.0, 0.0, 8.0)),
            1.0e-6,
        )
        .is_none()
    );
}

#[test]
fn two_inner_loop_openings_prove_through_hole_without_orientation_hint() {
    assert_eq!(
        classify_kind(false, [true, true], [false, false]),
        CylindricalFeatureKind::ThroughHole
    );
}
