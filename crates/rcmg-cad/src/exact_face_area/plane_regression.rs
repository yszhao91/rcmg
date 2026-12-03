//! 常Jac面积的独立解析oracle；不放宽原递归深度、容差或有限值准入。
use super::*;
use crate::api::modeling::direct::{DirectBodyPlane, PlanarFaceRequest, create_planar_face};
use alloc::format;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

fn plane(origin: [f32; 3], u: [f32; 3], v: [f32; 3]) -> SurfaceGeometry {
    let xyz = |p: [f32; 3]| XYZ::new(p[0], p[1], p[2]);
    SurfaceGeometry::Plane(PlaneSurface {
        origin: xyz(origin),
        u_axis: xyz(u),
        v_axis: xyz(v),
    })
}
fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= expected.abs().max(1.) * 1.0e-12,
        "{actual} != {expected}"
    );
}

#[test]
fn plane_skew_nonunit_mirror_and_large_origin_integrate_at_one_depth_with_original_tolerance() {
    for (u, v) in [
        ([2., 0., 0.], [1., 3., 0.]),
        ([-2., 0., 0.], [1., 3., 0.]),
        ([0., 2., 0.], [0., 1., 3.]),
    ] {
        let mut next = 0;
        let source = create_planar_face(
            PlanarFaceRequest {
                plane: DirectBodyPlane {
                    origin: [1_000_000., -2_000_000., 3_000_000.],
                    u_axis: u,
                    v_axis: v,
                },
                outer: &[[0., 0.], [4., 0.], [4., 3.], [0., 3.]],
                holes: &[],
                tolerance: 1.0e-5,
            },
            &mut || {
                next += 1;
                format!("area-{next}")
            },
        )
        .unwrap();
        let decoded = source.to_brep().unwrap();
        let area = measure_face_area(
            &decoded.topology,
            FaceId(0),
            ExactFaceAreaOptions {
                maximum_depth: 1,
                integration_tolerance: 1.0e-14,
                ..Default::default()
            },
        )
        .unwrap();
        near(area, 72.); // 参数矩形4*3，三个独立基的Jacobian均为6。
    }
}

#[test]
fn triangle_coordinates_are_promoted_before_subtraction_and_no_plane_midpoints_are_rounded() {
    let triangle = [[-1., 0.], [16_777_216., 0.], [-1., 1.]];
    near(triangle_area(triangle), 8_388_608.5);
    near(
        integrate_triangle(
            &plane([0.; 3], [1., 0., 0.], [0., 1., 0.]),
            triangle,
            1.0e-14,
            0,
            1,
        )
        .unwrap(),
        8_388_608.5,
    );
    let tiny = 1.0e-38_f32;
    let triangle = [[-f32::MAX, 0.], [f32::MAX, 0.], [-f32::MAX, tiny]];
    let expected = f64::from(f32::MAX) * f64::from(tiny);
    near(
        integrate_triangle(
            &plane([0.; 3], [1., 0., 0.], [0., 1., 0.]),
            triangle,
            1.0e-14,
            0,
            1,
        )
        .unwrap(),
        expected,
    );
}

#[test]
fn plane_shortcut_preserves_nonfinite_frame_uv_degeneracy_and_overflow_rejection() {
    let triangle = [[0., 0.], [1., 0.], [0., 1.]];
    for surface in [
        plane([f32::NAN, 0., 0.], [1., 0., 0.], [0., 1., 0.]),
        plane([0.; 3], [f32::INFINITY, 0., 0.], [0., 1., 0.]),
        plane([0.; 3], [1., 0., 0.], [2., 0., 0.]),
        plane([f32::MAX, 0., 0.], [f32::MAX, 0., 0.], [0., 1., 0.]),
    ] {
        assert!(integrate_triangle(&surface, triangle, 1.0e-8, 0, 1).is_err());
    }
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut triangle = triangle;
        triangle[0][0] = bad;
        assert!(
            integrate_triangle(
                &plane([0.; 3], [1., 0., 0.], [0., 1., 0.]),
                triangle,
                1.0e-8,
                0,
                1
            )
            .is_err()
        );
    }
}
