use super::*;

#[test]
fn test_nurbs_surface_creation() {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    let surface = NurbsSurface::new(control_points, u_knots, v_knots, 1, 1);

    assert_eq!(surface.u_degree, 1);
    assert_eq!(surface.v_degree, 1);
}

#[test]
fn test_nurbs_surface_evaluate_corner() {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    let surface = NurbsSurface::new(control_points, u_knots, v_knots, 1, 1);

    let p00 = surface.evaluate(0.0, 0.0);
    assert!((p00.x - 0.0).abs() < 1e-5);
    assert!((p00.y - 0.0).abs() < 1e-5);
}

#[test]
fn test_nurbs_surface_evaluate_center() {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    let surface = NurbsSurface::new(control_points, u_knots, v_knots, 1, 1);

    let center = surface.evaluate(0.5, 0.5);
    assert!((center.x - 0.5).abs() < 1e-5);
    assert!((center.y - 0.5).abs() < 1e-5);
}

#[test]
fn test_nurbs_surface_tessellate() {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    let surface = NurbsSurface::new(control_points, u_knots, v_knots, 1, 1);

    let mesh = surface.tessellate(3, 3);

    assert_eq!(mesh.len(), 3);
    assert_eq!(mesh[0].len(), 3);
}

#[test]
fn test_nurbs_surface_normal() {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    let surface = NurbsSurface::new(control_points, u_knots, v_knots, 1, 1);

    let normal = surface.normal(0.5, 0.5);

    // 平面法向量应该指向 Z 轴
    assert!((normal.z.abs() - 1.0).abs() < 0.1);
}

#[test]
fn test_nurbs_surface_with_weights() {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let weights = vec![vec![1.0, 1.0], vec![1.0, 1.0]];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    let surface = NurbsSurface::new_with_weights(control_points, weights, u_knots, v_knots, 1, 1);

    let point = surface.evaluate(0.5, 0.5);
    assert!((point.x - 0.5).abs() < 1e-5);
    assert!((point.y - 0.5).abs() < 1e-5);
}

#[test]
fn test_nurbs_surface_tessellate_minimal() {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    let surface = NurbsSurface::new(control_points, u_knots, v_knots, 1, 1);

    // 最小细分（2x2）
    let mesh = surface.tessellate(2, 2);
    assert_eq!(mesh.len(), 2);
    assert_eq!(mesh[0].len(), 2);
}

#[test]
fn test_nurbs_surface_normal_at_corners() {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    let surface = NurbsSurface::new(control_points, u_knots, v_knots, 1, 1);

    // 角点的法向量应该有效
    let n00 = surface.normal(0.0, 0.0);
    assert!(n00.length() > 0.9 && n00.length() < 1.1);

    let n11 = surface.normal(1.0, 1.0);
    assert!(n11.length() > 0.9 && n11.length() < 1.1);
}

#[test]
fn test_nurbs_surface_varying_weights() {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let weights = vec![
        vec![1.0, 2.0], // 不同权重
        vec![1.0, 1.0],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    let surface = NurbsSurface::new_with_weights(control_points, weights, u_knots, v_knots, 1, 1);

    // 不同权重会影响曲面形状
    let point = surface.evaluate(0.5, 0.5);
    assert!(point.x.is_finite() && point.y.is_finite());
}

#[test]
fn test_nurbs_surface_parameter_clamping() {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    let surface = NurbsSurface::new(control_points, u_knots, v_knots, 1, 1);

    // 超出范围的参数应该被钳制
    let p_neg = surface.evaluate(-0.5, -0.5);
    let p_over = surface.evaluate(1.5, 1.5);

    assert!(p_neg.x.is_finite() && p_neg.y.is_finite());
    assert!(p_over.x.is_finite() && p_over.y.is_finite());
}
