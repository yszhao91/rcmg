use super::*;

#[test]
fn analytic_parent_deviation_is_not_recorded_after_leaf_refinement() {
    let curve = ParametricCurve2D::CircularArc {
        center: [0.0, 0.0],
        radius: 2.0,
    };
    let result = anchor_parameter_endpoints(
        curve,
        (0.0, core::f32::consts::FRAC_PI_2),
        [2.0, 1.0e-5],
        [1.0e-5, 2.0],
        1.0e-3,
    )
    .expect("解析圆弧端点锚定应在叶子误差预算内收敛");
    let ParametricCurve2D::AdaptivePolyline { max_deviation, .. } = result else {
        panic!("发生端点修正后应产生带证书的自适应折线");
    };
    assert!(max_deviation <= 3.0e-4, "叶子误差证书异常: {max_deviation}");
}

#[test]
fn adaptive_polyline_breakpoints_survive_endpoint_anchoring() {
    let curve = ParametricCurve2D::AdaptivePolyline {
        parameters: vec![0.0, 0.37, 0.371, 1.0],
        points: vec![[0.0, 0.0], [0.37, 0.0], [0.371, 1.0], [1.0, 1.0]],
        max_deviation: 1.0e-7,
    };
    let result = anchor_parameter_endpoints(
        curve,
        (0.0, 1.0),
        [0.0, 1.0e-6],
        [1.0, 1.0 - 1.0e-6],
        1.0e-4,
    )
    .expect("自适应折线端点锚定应保持原有结构折点");
    let ParametricCurve2D::AdaptivePolyline { parameters, .. } = result else {
        panic!("发生端点修正后应保持自适应折线表示");
    };
    assert!(parameters.iter().any(|value| value.to_bits() == 0.37_f32.to_bits()));
    assert!(parameters.iter().any(|value| value.to_bits() == 0.371_f32.to_bits()));
}
