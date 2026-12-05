use super::*;

#[test]
fn spatial_map_keeps_native_t_for_all_existing_curve_families() {
    let map = Mat3::from_cols(
        XYZ::new(0.0, 2.0, 0.0),
        XYZ::new(-3.0, 0.0, 0.0),
        XYZ::new(5.0, -7.0, 1.0),
    );
    let curves = [
        ParametricCurve2D::Line {
            origin: [1.0, 2.0],
            direction: [3.0, -4.0],
        },
        ParametricCurve2D::CircularArc {
            center: [1.0, 2.0],
            radius: 2.0,
        },
        ParametricCurve2D::EllipseArc {
            center: [1.0, 2.0],
            axis_u: [2.0, 1.0],
            axis_v: [-0.5, 1.5],
        },
        ParametricCurve2D::Nurbs {
            degree: 2,
            control_points: vec![[0.0, 0.0], [1.0, 2.0], [3.0, 1.0]],
            weights: vec![1.0, 0.5, 1.0],
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        },
        ParametricCurve2D::AdaptivePolyline {
            parameters: vec![0.0, 0.5, 1.0],
            points: vec![[0.0, 0.0], [1.0, 2.0], [3.0, 1.0]],
            max_deviation: 0.001,
        },
    ];
    for curve in curves {
        let transformed = curve.spatial_affine_transformed(map).unwrap();
        for t in [0.0, 0.125, 0.5, 0.875, 1.0] {
            let source = curve.evaluate(t).unwrap();
            let target = transformed.evaluate(t).unwrap();
            // 独立解析oracle：x'=5-3*y, y'=-7+2*x。
            assert!((target[0] - (5.0 - 3.0 * source[1])).abs() < 4e-6);
            assert!((target[1] - (-7.0 + 2.0 * source[0])).abs() < 4e-6);
        }
        if let ParametricCurve2D::AdaptivePolyline { max_deviation, .. } = transformed {
            assert!(max_deviation >= 0.003);
        }
    }
}

#[test]
fn identity_keeps_native_bits_and_small_circle_translation_has_no_epsilon_floor() {
    let line = ParametricCurve2D::Line {
        origin: [-0.0, 0.0],
        direction: [1.0, 0.0],
    };
    let ParametricCurve2D::Line { origin, .. } =
        line.spatial_affine_transformed(Mat3::identity()).unwrap()
    else {
        panic!()
    };
    assert_eq!(origin[0].to_bits(), (-0.0_f32).to_bits());
    let circle = ParametricCurve2D::CircularArc {
        center: [0.0; 2],
        radius: 1e-5,
    };
    let mut map = Mat3::identity();
    map.z_axis = XYZ::new(0.01, -0.02, 1.0);
    let mapped = circle.spatial_affine_transformed(map).unwrap();
    assert!(matches!(mapped, ParametricCurve2D::EllipseArc { .. }));
    let point = mapped.evaluate(0.0).unwrap();
    assert!((point[0] - 0.01001).abs() < 1e-9);
    assert_eq!(point[1], -0.02);
    map.x_axis.z = 1.0;
    assert!(circle.spatial_affine_transformed(map).is_err());
}
