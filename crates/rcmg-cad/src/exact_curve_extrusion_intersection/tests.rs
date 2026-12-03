use crate::{ExactFacePairRelation, ExactIntersectionCurve3};
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_topo::CurveGeometry;

use super::*;

#[test]
fn circular_and_nurbs_profiles_generate_shared_extrusion_lines() {
    let first = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::CircularArc {
            center: XYZ::ZERO,
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius: 1.0,
            start_angle: 0.0,
            end_angle: core::f32::consts::TAU,
        },
        direction: XYZ::new(0.0, 0.0, 2.0),
    };
    let second = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Nurbs(NurbsCurve::new(
            vec![
                XYZ::new(-1.0, 1.0, 0.0),
                XYZ::new(0.0, -1.0, 0.0),
                XYZ::new(1.0, 1.0, 0.0),
            ],
            vec![1.0, 1.0, 1.0],
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
        )),
        direction: XYZ::new(0.0, 0.0, 3.0),
    };

    let result = intersect(&first, &second, 1.0e-4)
        .unwrap()
        .expect("同向拉伸面应进入降维求交");
    assert_ne!(result.relation, ExactFacePairRelation::Disjoint);
    assert!(!result.curves.is_empty());
}

#[test]
fn transverse_plane_preserves_nurbs_extrusion_profile_as_spline() {
    let plane = SurfaceGeometry::Plane(rcmg_surface::PlaneSurface {
        origin: XYZ::new(0.0, 0.0, 1.5),
        u_axis: XYZ::new(1.0, 0.0, 0.0),
        v_axis: XYZ::new(0.0, 1.0, 0.0),
    });
    let extrusion = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Nurbs(NurbsCurve::new(
            vec![
                XYZ::new(-1.0, 1.0, 0.0),
                XYZ::new(0.0, -1.0, 0.0),
                XYZ::new(1.0, 1.0, 0.0),
            ],
            vec![1.0, 1.0, 1.0],
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
        )),
        direction: XYZ::new(0.0, 0.0, 3.0),
    };

    let result = intersect(&plane, &extrusion, 1.0e-5)
        .unwrap()
        .expect("横截平面与 NURBS 拉伸面应进入精确 Provider");
    assert_eq!(result.relation, ExactFacePairRelation::Transverse);
    let ExactIntersectionCurve3::Spline(curve) = &result.curves[0] else {
        panic!("NURBS 母线的仿射像应保留为样条交线");
    };
    assert!(
        curve
            .segments()
            .iter()
            .flatten()
            .all(|point| (point.z - 1.5).abs() <= 1.0e-5)
    );
}

#[test]
fn plane_parallel_to_extrusion_direction_returns_all_profile_crossing_rulings() {
    let plane = SurfaceGeometry::Plane(rcmg_surface::PlaneSurface {
        origin: XYZ::ZERO,
        u_axis: XYZ::new(1.0, 0.0, 0.0),
        v_axis: XYZ::new(0.0, 0.0, 1.0),
    });
    let extrusion = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Nurbs(NurbsCurve::new(
            vec![
                XYZ::new(-1.0, 1.0, 0.0),
                XYZ::new(0.0, -2.0, 0.0),
                XYZ::new(1.0, 1.0, 0.0),
            ],
            vec![1.0, 1.0, 1.0],
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
        )),
        direction: XYZ::new(0.0, 0.0, 3.0),
    };

    let result = intersect(&plane, &extrusion, 1.0e-5)
        .unwrap()
        .expect("平行于拉伸方向的平面应返回母线交线");
    assert_eq!(result.relation, ExactFacePairRelation::Transverse);
    assert_eq!(result.curves.len(), 2);
    assert!(
        result
            .curves
            .iter()
            .all(|curve| matches!(curve, ExactIntersectionCurve3::Line(_)))
    );
}
