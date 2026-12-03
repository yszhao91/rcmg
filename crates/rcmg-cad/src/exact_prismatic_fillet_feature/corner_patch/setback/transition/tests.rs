use rcmg_core::XYZ;

use super::{G1SetbackInput, G1SetbackTransition};

const TOLERANCE: f32 = 1.0e-5;

#[test]
fn orthogonal_transition_has_exact_boundary_and_derivative_certificate() {
    let input = orthogonal_input();
    let transition = G1SetbackTransition::build(input).expect("正交 G1 几何应可证明");
    assert!(transition.certificate.tangent_intersection_residual <= TOLERANCE);
    assert!(transition.certificate.maximum_plane_layer_residual <= TOLERANCE);
    assert!(transition.certificate.maximum_sphere_polar_residual <= TOLERANCE);
    assert!(transition.certificate.sphere_midpoint_derivative_ratio > 0.0);
    assert!(transition.surface.normal(1.0 / 3.0, 1.0 / 3.0).is_ok());
    let connector_u = transition.surface.normal(0.0, 0.5).unwrap();
    let connector_v = transition.surface.normal(0.5, 0.0).unwrap();
    let sphere_boundary = transition.surface.normal(0.5, 0.5).unwrap();
    let sphere_point = transition.surface.evaluate(0.5, 0.5).unwrap();
    let sphere_normal = (sphere_point - input.center).normalize();
    let tangent_alignment = [
        connector_u.dot(input.outer_normals[0]).abs(),
        connector_v.dot(input.outer_normals[1]).abs(),
        sphere_boundary.dot(sphere_normal).abs(),
    ];
    assert!(
        tangent_alignment.iter().all(|dot| *dot >= 1.0 - 1.0e-5),
        "三条公共边必须共享切平面，实际法向绝对点积为 {tangent_alignment:?}"
    );
}

#[test]
fn rigid_rotation_preserves_transition_certificate() {
    let input = orthogonal_input();
    let origin = XYZ::new(12.0, -8.0, 20.0);
    let x_axis = XYZ::new(1.0, 1.0, 1.0).normalize();
    let y_axis = XYZ::new(1.0, -1.0, 0.0).normalize();
    let z_axis = x_axis.cross(y_axis).normalize();
    let point = |value: XYZ<f32>| origin + x_axis * value.x + y_axis * value.y + z_axis * value.z;
    let vector = |value: XYZ<f32>| x_axis * value.x + y_axis * value.y + z_axis * value.z;
    let transition = G1SetbackTransition::build(G1SetbackInput {
        center: point(input.center),
        radius: input.radius,
        closure_axis: vector(input.closure_axis),
        corner: point(input.corner),
        setback: point(input.setback),
        arc_endpoints: input.arc_endpoints.map(point),
        outer_normals: input.outer_normals.map(vector),
        tolerance: input.tolerance,
    })
    .expect("刚体旋转不得破坏 G1 几何证书");
    assert!(transition.certificate.maximum_plane_layer_residual <= TOLERANCE * 8.0);
    assert!(transition.certificate.maximum_sphere_polar_residual <= TOLERANCE * 8.0);
}

#[test]
fn non_tangent_setback_is_structurally_rejected() {
    let mut input = orthogonal_input();
    input.setback.x += 0.1;
    let error = match G1SetbackTransition::build(input) {
        Ok(_) => panic!("非切线交点不得生成补片"),
        Err(error) => error,
    };
    let crate::ExactFeatureError::Kernel { code, .. } = error else {
        panic!("应返回结构化几何错误")
    };
    assert_eq!(code, "FILLET_CORNER_SETBACK_G1_BOUNDARY");
}

fn orthogonal_input() -> G1SetbackInput {
    G1SetbackInput {
        center: XYZ::new(1.0, 1.0, 1.0),
        radius: 1.0,
        closure_axis: XYZ::new(0.0, 0.0, 1.0),
        corner: XYZ::ZERO,
        setback: XYZ::new(0.0, 0.0, 1.0),
        arc_endpoints: [XYZ::new(0.0, 1.0, 1.0), XYZ::new(1.0, 0.0, 1.0)],
        outer_normals: [XYZ::new(-1.0, 0.0, 0.0), XYZ::new(0.0, -1.0, 0.0)],
        tolerance: TOLERANCE,
    }
}
