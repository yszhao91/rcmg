use super::math::{cross, dot, length, normalize, rotate_around_axis};
use super::*;
use approx::assert_relative_eq;
use rcmg_core::XYZ;

fn right_angle_params(fillet_type: FilletType) -> FilletParams {
    FilletParams {
        radius: 0.1,
        fillet_type,
        segments: 8,
        start_radius: None,
        end_radius: None,
        continuity: 1,
    }
}

fn right_angle() -> (XYZ<f32>, XYZ<f32>, XYZ<f32>) {
    (
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
}

#[test]
fn constant_radius_uses_true_fillet_center() {
    let (first, corner, second) = right_angle();
    let vertices = fillet_edge(
        first,
        corner,
        second,
        &right_angle_params(FilletType::ConstantRadius),
    )
    .expect("直角圆角应可构造");
    let center = XYZ::new(0.1, 0.1, 0.0);
    for point in &vertices[1..vertices.len() - 1] {
        assert_relative_eq!(length(*point - center), 0.1, epsilon = 1.0e-5);
    }
}

#[test]
fn chamfer_contains_two_tangent_points() {
    let (first, corner, second) = right_angle();
    let vertices = fillet_edge(
        first,
        corner,
        second,
        &right_angle_params(FilletType::Chamfer),
    )
    .expect("直角倒角应可构造");
    assert_eq!(vertices.len(), 4);
    assert_relative_eq!(vertices[1].x, 0.1, epsilon = 1.0e-5);
    assert_relative_eq!(vertices[2].y, 0.1, epsilon = 1.0e-5);
}

#[test]
fn invalid_radius_and_segments_are_rejected() {
    let (first, corner, second) = right_angle();
    let mut params = right_angle_params(FilletType::ConstantRadius);
    params.radius = 0.0;
    assert_eq!(
        fillet_edge(first, corner, second, &params),
        Err(FilletError::InvalidRadius)
    );
    params.radius = 0.1;
    params.segments = 0;
    assert_eq!(
        fillet_edge(first, corner, second, &params),
        Err(FilletError::InvalidGeometry)
    );
}

#[test]
fn non_finite_input_is_rejected() {
    let (_, corner, second) = right_angle();
    let first = XYZ::new(f32::NAN, 0.0, 0.0);
    assert_eq!(
        fillet_edge(first, corner, second, &FilletParams::default()),
        Err(FilletError::InvalidGeometry)
    );
}

#[test]
fn excessive_radius_is_rejected() {
    let params = FilletParams {
        radius: 1.0,
        ..FilletParams::default()
    };
    assert_eq!(
        fillet_edge(
            XYZ::new(0.1, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.1, 0.0),
            &params,
        ),
        Err(FilletError::RadiusTooLarge)
    );
}

#[test]
fn straight_line_remains_unchanged() {
    let points = (
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(-1.0, 0.0, 0.0),
    );
    assert_eq!(
        fillet_edge(points.0, points.1, points.2, &FilletParams::default())
            .expect("共线边应保持不变"),
        vec![points.0, points.1, points.2]
    );
}

#[test]
fn all_transition_strategies_generate_profiles() {
    let (first, corner, second) = right_angle();
    for fillet_type in [
        FilletType::VariableRadius,
        FilletType::RollingBall,
        FilletType::BlendSurface,
    ] {
        let profile = fillet_edge(first, corner, second, &right_angle_params(fillet_type))
            .expect("过渡轮廓应可构造");
        assert!(profile.len() > 3);
    }
}

#[test]
fn variable_radius_accepts_explicit_end_values() {
    let (first, corner, second) = right_angle();
    let params = FilletParams {
        start_radius: Some(0.1),
        end_radius: Some(0.05),
        ..right_angle_params(FilletType::VariableRadius)
    };
    assert!(fillet_edge(first, corner, second, &params).is_ok());
}

#[test]
fn equal_variable_radii_use_the_constant_arc_contract() {
    let (first, corner, second) = right_angle();
    let params = FilletParams {
        start_radius: Some(0.1),
        end_radius: Some(0.1),
        ..right_angle_params(FilletType::VariableRadius)
    };
    let variable = fillet_edge(first, corner, second, &params).unwrap();
    let constant = fillet_edge(
        first,
        corner,
        second,
        &right_angle_params(FilletType::ConstantRadius),
    )
    .unwrap();
    assert_eq!(variable, constant);
}

#[test]
fn polygon_fillet_handles_closed_profiles() {
    let polygon = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ];
    let result = fillet_polygon(&polygon, &right_angle_params(FilletType::ConstantRadius))
        .expect("矩形圆角应可构造");
    assert!(result.len() > polygon.len());
}

#[test]
fn polygon_requires_three_vertices() {
    let polygon = [XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];
    assert_eq!(
        fillet_polygon(&polygon, &FilletParams::default()),
        Err(FilletError::InvalidGeometry)
    );
}

#[test]
fn vector_helpers_preserve_expected_orientation() {
    let x = XYZ::new(1.0, 0.0, 0.0);
    let y = XYZ::new(0.0, 1.0, 0.0);
    assert_eq!(dot(x, y), 0.0);
    assert_eq!(cross(x, y), XYZ::new(0.0, 0.0, 1.0));
    assert_relative_eq!(
        length(normalize(XYZ::new(3.0, 4.0, 0.0))),
        1.0,
        epsilon = 1.0e-5
    );
    let rotated = rotate_around_axis(x, XYZ::new(0.0, 0.0, 1.0), core::f32::consts::PI * 0.5);
    assert_relative_eq!(rotated.x, 0.0, epsilon = 1.0e-5);
    assert_relative_eq!(rotated.y, 1.0, epsilon = 1.0e-5);
}
