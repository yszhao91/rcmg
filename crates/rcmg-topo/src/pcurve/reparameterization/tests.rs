use super::*;

#[test]
fn non_unit_angular_map_falls_back_to_certified_adaptive_polyline() {
    let source = ParametricCurve2D::CircularArc {
        center: [0.0, 0.0],
        radius: 2.0,
    };
    let result = source
        .piecewise_reparameterized(&[(2.0, 0.0), (4.0, 1.0)], 1.0e-5)
        .expect("非单位角度映射应转换为自适应参数折线");
    assert!(matches!(result, ParametricCurve2D::AdaptivePolyline { .. }));
    for parameter in [2.0_f32, 3.0, 4.0] {
        let actual = result.evaluate(parameter).unwrap();
        let expected = source.evaluate((parameter - 2.0) * 0.5).unwrap();
        assert!(distance(actual, expected) <= 2.0e-5);
    }
}

#[test]
fn nonlinear_map_preserves_adaptive_source_breakpoints() {
    let source = ParametricCurve2D::AdaptivePolyline {
        parameters: vec![0.0, 0.37, 0.371, 1.0],
        points: vec![[0.0, 0.0], [0.37, 0.0], [0.371, 1.0], [1.0, 1.0]],
        max_deviation: 1.0e-7,
    };
    let result = source
        .piecewise_reparameterized(&[(2.0, 0.0), (3.0, 0.2), (4.0, 1.0)], 1.0e-5)
        .expect("非线性映射应显式逆映射源折点");
    let ParametricCurve2D::AdaptivePolyline { parameters, .. } = result else {
        panic!("非线性映射应生成自适应折线");
    };
    let expected_first = 3.0 + (0.37 - 0.2) / 0.8;
    let expected_second = 3.0 + (0.371 - 0.2) / 0.8;
    assert!(
        parameters
            .iter()
            .any(|value| (*value - expected_first).abs() <= f32::EPSILON)
    );
    assert!(
        parameters
            .iter()
            .any(|value| (*value - expected_second).abs() <= f32::EPSILON)
    );
}

#[test]
fn nonlinear_map_keeps_exact_endpoint_correspondence() {
    let source = ParametricCurve2D::EllipseArc {
        center: [1.0, -2.0],
        axis_u: [3.0, 0.5],
        axis_v: [-0.25, 2.0],
    };
    let correspondence = [(5.0, -0.4), (7.0, 0.25), (8.0, 1.2)];
    let result = source
        .piecewise_reparameterized(&correspondence, 1.0e-5)
        .expect("分段非线性映射应保持权威端点");
    for (result_parameter, source_parameter) in correspondence {
        let actual = result.evaluate(result_parameter).unwrap();
        let expected = source.evaluate(source_parameter).unwrap();
        assert!(distance(actual, expected) <= f32::EPSILON * 16.0);
    }
}
