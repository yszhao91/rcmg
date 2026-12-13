//! 原支撑面适配只提供完整域速度上界，不拿单点切线或退化标架冒充。
use super::*;
use rcmg_surface::PlaneSurface;

#[test]
fn plane_axes_keep_anisotropic_units_and_reject_degenerate_frames() {
    for axis in [XYZ::new(0., 0., 0.), XYZ::new(f32::INFINITY, 0., 0.)] {
        let geometry = SurfaceGeometry::Plane(PlaneSurface {
            origin: XYZ::new(0., 0., 0.),
            u_axis: axis,
            v_axis: XYZ::new(0., 2., 0.),
        });
        let surface = FaceParameterization {
            geometry: Some(&geometry),
            analytic: None,
        };
        assert!(surface.endpoint_metric(1e-6).is_none());
    }
    let geometry = SurfaceGeometry::Plane(PlaneSurface {
        origin: XYZ::new(0., 0., 0.),
        u_axis: XYZ::new(3.4, 0., 0.),
        v_axis: XYZ::new(0., 1.9, 0.),
    });
    let surface = FaceParameterization {
        geometry: Some(&geometry),
        analytic: None,
    };
    let budget = surface.endpoint_metric(1e-6).unwrap();
    assert!(budget.parameter_speeds[0] >= 3.4_f32 as f64);
    assert!(budget.parameter_speeds[1] >= 1.9_f32 as f64);
    assert_eq!(budget.geometric_tolerance, 1e-6_f32 as f64);
}

#[test]
fn circular_profile_uses_original_axes_and_refuses_invalid_frames() {
    for normal in [XYZ::new(0., 0., 1.), XYZ::new(0., 0., 0.)] {
        let profile = CurveGeometry::CircularArc {
            center: XYZ::new(0., 0., 0.),
            normal,
            reference_direction: XYZ::new(1., 1., 0.),
            radius: 0.3,
            start_angle: 0.,
            end_angle: 6.,
        };
        let geometry = SurfaceGeometry::CurveExtrusion {
            profile,
            direction: XYZ::new(0., 0., 2.),
        };
        let surface = FaceParameterization {
            geometry: Some(&geometry),
            analytic: None,
        };
        let budget = surface.endpoint_metric(1e-6);
        if normal.z == 0. {
            assert!(budget.is_none());
        } else {
            assert!(budget.unwrap().parameter_speeds[0] > 0.3);
        }
    }
}
