use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

use super::{
    ExactAnalyticSurface, supports_surface_parameterization, surface_parameter_periods,
    unwrap_surface_parameters,
};

#[test]
fn native_f64_plane_keeps_survey_micro_distance_and_nonunit_parameters() {
    let origin = XYZ::new(100_000_000.0_f64, 0.0, 0.0);
    let surface = ExactAnalyticSurface::Plane(PlaneSurface {
        origin,
        u_axis: XYZ::new(2.0, 0.0, 0.0),
        v_axis: XYZ::new(1.0, 3.0, 0.0),
    });
    let point = XYZ::new(origin.x + 0.0002, 0.0003, 0.0);
    let uv = surface.project(point, 1e-12).unwrap();
    assert!((uv[1] - 0.0001).abs() < 1e-15);
    assert!((uv[0] - ((point.x - origin.x) - 0.0001) / 2.0).abs() < 1e-15);
    assert!((surface.evaluate(uv) - point).length() < 1e-12);
    assert!(uv[0] > 0.0);
}

#[test]
fn widened_analytic_surfaces_keep_native_frames_and_stored_sphere_axes() {
    let axis = XYZ::new(0.9_f32, (1.0 - 0.9_f32.powi(2)).sqrt(), 0.0);
    let cylinder = ExactAnalyticSurface::Cylinder(rcmg_surface::CylindricalSurface {
        origin: XYZ::ZERO,
        axis,
        radius: 5.0,
    });
    let sphere = ExactAnalyticSurface::Sphere(
        rcmg_surface::SphericalSurface::from_frame(XYZ::new(68.0, 12.0, 8.0), 5.0, XYZ::Y, XYZ::X)
            .unwrap(),
    );
    for surface in [cylinder, sphere] {
        let expected = [0.2_f32, 0.3];
        let point = surface.evaluate(expected);
        let native = surface.project(point, 1e-7).unwrap();
        let wide = surface.to_f64().project(super::widen(point), 1e-7).unwrap();
        for i in 0..2 {
            assert!((native[i] - expected[i]).abs() < 2e-6, "{native:?}");
            assert!((wide[i] - f64::from(expected[i])).abs() < 2e-6, "{wide:?}");
        }
    }
}

#[test]
fn planar_offset_surface_keeps_analytic_plane_ray_and_projection_support() {
    let surface = SurfaceGeometry::Offset {
        base: Box::new(SurfaceGeometry::Plane(PlaneSurface::xy())),
        distance: 1.25,
    };
    let Some(ExactAnalyticSurface::Plane(plane)) = ExactAnalyticSurface::from_geometry(&surface)
    else {
        panic!("平面偏移仍应保持平面解析参数化");
    };
    assert_eq!(plane.origin, XYZ::new(0.0, 0.0, 1.25));
    assert_eq!(plane.u_axis, XYZ::new(1.0, 0.0, 0.0));
    assert_eq!(plane.v_axis, XYZ::new(0.0, 1.0, 0.0));
}

#[test]
fn legacy_xy_arc_extrusion_has_the_same_cylinder_semantics_as_oriented_arc() {
    let geometry = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Arc {
            center: XYZ::new(3.0, -2.0, 0.0),
            radius: 5.0,
            start_angle: 0.25,
            end_angle: 1.75,
        },
        direction: XYZ::new(0.0, 0.0, 8.0),
    };

    let surface =
        ExactAnalyticSurface::from_geometry(&geometry).expect("XY 圆弧拉伸应识别为解析圆柱");
    assert_eq!(surface.u_period(), core::f32::consts::TAU);

    let point = rcmg_topo::evaluate_curve(
        match &geometry {
            SurfaceGeometry::CurveExtrusion { profile, .. } => profile,
            _ => unreachable!(),
        },
        0.75,
    ) + XYZ::new(0.0, 0.0, 4.0);
    let (uv, _) = ExactAnalyticSurface::project_geometry(&geometry, point, 1.0e-5)
        .expect("XY 圆弧拉伸应保留母线角度和归一化拉伸参数");
    assert!((uv[0] - 0.75).abs() <= 1.0e-5);
    assert!((uv[1] - 0.5).abs() <= 1.0e-5);
}

#[test]
fn line_extrusion_projection_preserves_profile_and_normalized_height_parameters() {
    let start = XYZ::new(-6.690_248, 11.291_866, 0.0);
    let end = XYZ::new(-7.184_924, 12.126_784, 0.0);
    let geometry = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Line { start, end },
        direction: XYZ::new(0.0, 0.0, 12.0),
    };
    let point = XYZ::new(start.x, start.y - 1.0e-6, 6.0);

    let (uv, _) = ExactAnalyticSurface::project_geometry(&geometry, point, 1.0e-5)
        .expect("容差内的直线拉伸边界点应保持原始参数语义");

    assert!(uv[0].abs() <= 1.0e-5, "母线起点参数应为 0: {uv:?}");
    assert!((uv[1] - 0.5).abs() <= 1.0e-5, "半高参数应为 0.5: {uv:?}");
}

#[test]
fn line_extrusion_projection_extrapolates_on_the_infinite_plane_support() {
    let start = XYZ::new(13.067_739_5, 1.224_671, 0.0);
    let end = XYZ::new(14.033_966, 1.315_222_7, 0.0);
    let profile_direction = end - start;
    let geometry = SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Line { start, end },
        direction: XYZ::new(0.0, 0.0, 12.0),
    };
    let point = start + profile_direction * -27.0 + XYZ::new(0.0, 0.0, -1.0e-5);

    let (uv, _) = ExactAnalyticSurface::project_geometry(&geometry, point, 1.0e-5)
        .expect("直线拉伸的无限平面支撑应允许参数域外投影");

    assert!((uv[0] + 27.0).abs() <= 1.0e-4, "母线参数应允许外推: {uv:?}");
    assert!(
        (uv[1] + 1.0e-5 / 12.0).abs() <= 1.0e-5,
        "拉伸参数应允许外推: {uv:?}"
    );
}

#[test]
fn offset_surface_uses_the_same_uv_as_its_base_surface() {
    let base = SurfaceGeometry::Plane(PlaneSurface::new(
        XYZ::new(2.0, -3.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ));
    let offset = SurfaceGeometry::Offset {
        base: alloc::boxed::Box::new(base),
        distance: 4.0,
    };
    let point = XYZ::new(7.0, 5.0, 4.0);

    let (uv, normal) = ExactAnalyticSurface::project_geometry(&offset, point, 1.0e-6)
        .expect("偏置平面应由统一入口反参数化");

    assert!((uv[0] - 5.0).abs() <= 1.0e-5);
    assert!((uv[1] - 8.0).abs() <= 1.0e-5);
    assert!((normal - XYZ::new(0.0, 0.0, 1.0)).length() <= 1.0e-6);
    assert!(supports_surface_parameterization(&offset));
}

#[test]
fn torus_period_unwrap_is_identical_for_both_parameter_axes() {
    let surface = SurfaceGeometry::Torus(rcmg_surface::ToroidalSurface::new(
        XYZ::ZERO,
        XYZ::new(0.0, 0.0, 1.0),
        10.0,
        2.0,
    ));
    let reference = [core::f32::consts::PI - 0.1; 2];
    let value = [-core::f32::consts::PI + 0.1; 2];

    let unwrapped = unwrap_surface_parameters(&surface, value, reference);

    assert_eq!(
        surface_parameter_periods(&surface),
        [core::f32::consts::TAU; 2]
    );
    assert!(unwrapped[0] > core::f32::consts::PI);
    assert!(unwrapped[1] > core::f32::consts::PI);
}
