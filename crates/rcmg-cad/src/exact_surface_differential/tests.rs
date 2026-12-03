//! 解析Plane的坐标、偏导、零曲率及共用面积/挤出消费者Oracle。
use super::*;
use crate::api::modeling::direct::{
    DirectBodyPlane, PlanarFaceRequest, create_planar_face, extrude_open_face,
};
use crate::exact_face_area::{ExactFaceAreaOptions, measure_face_area};
use alloc::{format, string::String};
use rcmg_surface::PlaneSurface;

fn near(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < 1.0e-6, "{actual} != {expected}");
}
fn assert_xyz(actual: XYZ<f32>, expected: XYZ<f32>) {
    assert_eq!(
        [actual.x, actual.y, actual.z],
        [expected.x, expected.y, expected.z]
    );
}

#[test]
fn planar_large_origin_and_native_parameter_domain_have_exact_constant_derivatives() {
    for (u, normal, point, far_point) in [
        (
            XYZ::new(2.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1_000_008.0, -1_999_994.0, 3_000_000.0),
            XYZ::new(1_040_000.0, -1_940_000.0, 3_000_000.0),
        ),
        (
            XYZ::new(-2.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, -1.0),
            XYZ::new(999_996.0, -1_999_994.0, 3_000_000.0),
            XYZ::new(1_000_000.0, -1_940_000.0, 3_000_000.0),
        ),
    ] {
        let plane = SurfaceGeometry::Plane(PlaneSurface {
            origin: XYZ::new(1_000_000.0, -2_000_000.0, 3_000_000.0),
            u_axis: u,
            v_axis: XYZ::new(1.0, 3.0, 0.0),
        });
        for (uv, expected) in [([3.0, 2.0], point), ([10_000.0, 20_000.0], far_point)] {
            let frame = evaluate_surface_differential(
                &plane,
                uv,
                ExactSurfaceDifferentialOptions::default(),
            )
            .unwrap();
            assert_xyz(frame.point, expected);
            assert_xyz(frame.derivative_u, u);
            assert_xyz(frame.derivative_v, XYZ::new(1.0, 3.0, 0.0));
            assert_xyz(frame.normal, normal);
            let curvature = evaluate_surface_normal_curvature(
                &plane,
                uv,
                u,
                ExactSurfaceDifferentialOptions::default(),
            )
            .unwrap();
            assert_xyz(curvature, XYZ::new(0.0, 0.0, 0.0));
        }
    }
}

#[test]
fn three_dimensional_skew_plane_derivatives_and_unit_normal_are_analytic() {
    let plane = SurfaceGeometry::Plane(PlaneSurface {
        origin: XYZ::new(1_000_000.0, -2_000_000.0, 3_000_000.0),
        u_axis: XYZ::new(2.0, 0.0, 0.0),
        v_axis: XYZ::new(1.0, 3.0, 4.0),
    });
    let frame = evaluate_surface_differential(
        &plane,
        [3.0, 2.0],
        ExactSurfaceDifferentialOptions::default(),
    )
    .unwrap();
    assert_xyz(
        frame.point,
        XYZ::new(1_000_008.0, -1_999_994.0, 3_000_008.0),
    );
    assert_xyz(frame.derivative_u, XYZ::new(2.0, 0.0, 0.0));
    assert_xyz(frame.derivative_v, XYZ::new(1.0, 3.0, 4.0));
    near(f64::from(frame.normal.x), 0.0);
    near(f64::from(frame.normal.y), -0.8);
    near(f64::from(frame.normal.z), 0.6);
    assert_xyz(
        evaluate_surface_normal_curvature(
            &plane,
            [3.0, 2.0],
            XYZ::new(1.0, 3.0, 4.0),
            ExactSurfaceDifferentialOptions::default(),
        )
        .unwrap(),
        XYZ::new(0.0, 0.0, 0.0),
    );
}

#[test]
fn planar_area_and_extruded_volume_keep_native_skew_metric_at_shifted_origins() {
    let outer = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]];
    let mut next = 0_u64;
    let mut allocate = || -> String {
        next += 1;
        format!("plane-test-{next}")
    };
    for x_axis in [2.0, -2.0] {
        let source = create_planar_face(
            PlanarFaceRequest {
                plane: DirectBodyPlane {
                    origin: [1024.0, -2048.0, 4096.0],
                    u_axis: [x_axis, 0.0, 0.0],
                    v_axis: [1.0, 3.0, 0.0],
                },
                outer: &outer,
                holes: &[],
                tolerance: 1.0e-5,
            },
            &mut allocate,
        )
        .unwrap();
        let body = source.to_brep().unwrap();
        // |U×V|=6、参数面积4；常Jacobian不应靠提高递归深度/放宽误差才收敛。
        let area = measure_face_area(
            &body.topology,
            rcmg_topo::FaceId(0),
            ExactFaceAreaOptions {
                maximum_depth: 1,
                integration_tolerance: 1.0e-10,
                ..Default::default()
            },
        )
        .unwrap();
        near(area, 24.0);
        for distance in [4.0, -4.0] {
            let extruded =
                extrude_open_face(&source, &source.faces[0].id, distance, &mut allocate).unwrap();
            let body = extruded.source.to_brep().unwrap();
            let report = crate::audit_exact_solid(
                &body.topology,
                crate::ExactSolidAuditOptions::for_feature_result(&body.topology),
            );
            assert!(report.is_valid(), "{:?}", report.issues);
            near(report.mass_properties.unwrap().volume, 96.0);
        }
    }
}

#[test]
fn planar_analytic_path_preserves_degeneracy_nonfinite_and_direction_validation() {
    let valid = PlaneSurface {
        origin: XYZ::new(1.0, 2.0, 3.0),
        u_axis: XYZ::new(2.0, 0.0, 0.0),
        v_axis: XYZ::new(1.0, 3.0, 0.0),
    };
    for u_axis in [
        XYZ::new(0.0, 0.0, 0.0),
        valid.v_axis,
        XYZ::new(f32::NAN, 0.0, 0.0),
        XYZ::new(f32::INFINITY, 0.0, 0.0),
    ] {
        let invalid = SurfaceGeometry::Plane(PlaneSurface { u_axis, ..valid });
        assert!(
            evaluate_surface_differential(
                &invalid,
                [0.0, 0.0],
                ExactSurfaceDifferentialOptions::default()
            )
            .is_err()
        );
    }
    let plane = SurfaceGeometry::Plane(valid);
    for uv in [[f32::NAN, 0.0], [0.0, f32::INFINITY]] {
        assert!(
            evaluate_surface_differential(&plane, uv, ExactSurfaceDifferentialOptions::default())
                .is_err()
        );
    }
    for tangent in [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
        XYZ::new(f32::NAN, 0.0, 0.0),
    ] {
        assert!(
            evaluate_surface_normal_curvature(
                &plane,
                [0.0, 0.0],
                tangent,
                ExactSurfaceDifferentialOptions::default()
            )
            .is_err()
        );
    }
    let invalid_origin = SurfaceGeometry::Plane(PlaneSurface {
        origin: XYZ::new(f32::NAN, 0.0, 0.0),
        ..valid
    });
    assert!(
        evaluate_surface_differential(
            &invalid_origin,
            [0.0, 0.0],
            ExactSurfaceDifferentialOptions::default()
        )
        .is_err()
    );
    let small = SurfaceGeometry::Plane(PlaneSurface {
        origin: XYZ::new(0.0, 0.0, 0.0),
        u_axis: XYZ::new(1.0e-3, 0.0, 0.0),
        v_axis: XYZ::new(0.0, 2.0e-3, 0.0),
    });
    let frame = evaluate_surface_differential(
        &small,
        [1.0, 2.0],
        ExactSurfaceDifferentialOptions::default(),
    )
    .unwrap();
    assert_xyz(frame.derivative_u, XYZ::new(1.0e-3, 0.0, 0.0));
    assert_xyz(
        evaluate_surface_normal_curvature(
            &small,
            [1.0, 2.0],
            XYZ::new(1.0, 0.0, 0.0),
            ExactSurfaceDifferentialOptions::default(),
        )
        .unwrap(),
        XYZ::new(0.0, 0.0, 0.0),
    );
}
