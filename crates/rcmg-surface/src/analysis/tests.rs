//! 原分析与参数化回归；数值接口迁移到显式Result。
use super::*;
use crate::NurbsSurface;
use rcmg_core::XYZ;

fn create_test_surface() -> NurbsSurface {
    let control_points = vec![
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
        vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
    ];

    let u_knots = vec![0.0, 0.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 1.0, 1.0];

    NurbsSurface::new(control_points, u_knots, v_knots, 1, 1)
}

#[test]
fn test_first_fundamental_form() {
    let surface = create_test_surface();
    let (e, f, g) = surface.first_fundamental_form(0.5, 0.5).unwrap();

    // 对于平面，E 和 G 应该接近 1，F 应该接近 0
    assert!((e - 1.0).abs() < 0.1);
    assert!(f.abs() < 0.1);
    assert!((g - 1.0).abs() < 0.1);
}

#[test]
fn test_curvature_planar() {
    let surface = create_test_surface();
    let curvature = surface.curvature(0.5, 0.5).unwrap();

    // 平面的曲率应该接近 0
    assert!(curvature.gaussian.abs() < 0.1);
    assert!(curvature.mean.abs() < 0.1);
    assert_eq!(curvature.surface_type(), SurfaceType::Planar);
}

#[test]
fn test_parameterize_uniform() {
    let points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];

    let params = parameterize_points(&points, ParameterizationMethod::Uniform);

    assert_eq!(params.len(), 3);
    assert!((params[0].0 - 0.0).abs() < 1e-5);
    assert!((params[1].0 - 0.5).abs() < 1e-5);
    assert!((params[2].0 - 1.0).abs() < 1e-5);
}

#[test]
fn test_parameterize_chord_length() {
    let points = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
    ];

    let params = parameterize_points(&points, ParameterizationMethod::ChordLength);

    assert_eq!(params.len(), 3);
    assert!((params[0].0 - 0.0).abs() < 1e-5);
    assert!((params[1].0 - 1.0 / 3.0).abs() < 1e-5);
    assert!((params[2].0 - 1.0).abs() < 1e-5);
}

#[test]
fn test_surface_quality() {
    let surface = create_test_surface();
    let quality = evaluate_surface_quality(&surface, 5).unwrap();

    // 平面的曲率半径应该很大
    assert!(quality.min_radius > 1.0);
}

#[test]
fn test_first_fundamental_form_at_corners() {
    let surface = create_test_surface();

    // 测试四个角点
    let (e, f, g) = surface.first_fundamental_form(0.0, 0.0).unwrap();
    assert!(e.is_finite() && f.is_finite() && g.is_finite());

    let (e, f, g) = surface.first_fundamental_form(1.0, 1.0).unwrap();
    assert!(e.is_finite() && f.is_finite() && g.is_finite());
}

#[test]
fn test_curvature_at_boundary() {
    let surface = create_test_surface();

    // 边界点的曲率应该有效
    let curvature = surface.curvature(0.0, 0.5).unwrap();
    assert!(curvature.gaussian.is_finite());
    assert!(curvature.mean.is_finite());

    let curvature = surface.curvature(1.0, 0.5).unwrap();
    assert!(curvature.gaussian.is_finite());
    assert!(curvature.mean.is_finite());
}

#[test]
fn test_parameterize_single_point() {
    let points = vec![XYZ::new(0.0, 0.0, 0.0)];
    let params = parameterize_points(&points, ParameterizationMethod::ChordLength);

    // 单点使用 ChordLength 方法，参数应该为 0
    assert_eq!(params.len(), 1);
    assert!((params[0].0 - 0.0).abs() < 1e-5);
}

#[test]
fn test_parameterize_two_points() {
    let points = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];
    let params = parameterize_points(&points, ParameterizationMethod::ChordLength);

    assert_eq!(params.len(), 2);
    assert!((params[0].0 - 0.0).abs() < 1e-5);
    assert!((params[1].0 - 1.0).abs() < 1e-5);
}

#[test]
fn test_parameterize_coincident_points() {
    let points = vec![
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
    ];
    let params = parameterize_points(&points, ParameterizationMethod::ChordLength);

    // 重合点的参数化应该处理零长度
    assert_eq!(params.len(), 3);
    assert!(params[0].0.is_finite());
}

#[test]
fn test_surface_quality_minimal_samples() {
    let surface = create_test_surface();
    let quality = evaluate_surface_quality(&surface, 2).unwrap();

    // 即使采样点很少，质量评估也应该有效
    assert!(quality.min_radius.is_infinite());
    assert!(quality.max_radius.is_infinite());
    assert!(quality.avg_radius.is_infinite());
}
