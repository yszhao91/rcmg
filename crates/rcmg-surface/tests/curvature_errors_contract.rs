//! 曲率和质量统计不吞非法输入；原生参数范围与输出表示范围分别检查。
use rcmg_core::XYZ;
use rcmg_surface::{NurbsSurface, SurfaceAnalysis, SurfaceAnalysisError, evaluate_surface_quality};

fn saddle(scale: f32) -> NurbsSurface {
    NurbsSurface::new(
        [-1., 1.]
            .into_iter()
            .map(|x| {
                [-1., 1.]
                    .into_iter()
                    .map(|y| XYZ::new(x, y, x * y) * scale)
                    .collect()
            })
            .collect(),
        vec![0., 0., 1., 1.],
        vec![0., 0., 1., 1.],
        1,
        1,
    )
}

#[test]
fn singular_outside_and_nonfinite_inputs_are_not_default_directions() {
    let mut surface = saddle(1.);
    for (u, v) in [(f32::NAN, 0.5), (-0.1, 0.5), (0.5, 1.1)] {
        assert!(matches!(
            surface.curvature(u, v),
            Err(SurfaceAnalysisError::Differential(_))
        ));
    }
    surface.weights[0][0] = f32::NAN;
    assert!(matches!(
        surface.curvature(0.5, 0.5),
        Err(SurfaceAnalysisError::Differential(_))
    ));
    let singular = saddle(0.);
    assert!(matches!(
        singular.curvature(0.5, 0.5),
        Err(SurfaceAnalysisError::Differential(_))
    ));
    assert!(matches!(
        evaluate_surface_quality(&singular, 3),
        Err(SurfaceAnalysisError::Differential(_))
    ));
}

#[test]
fn unrepresentable_curvature_statistics_are_explicit_range_failures() {
    // 主曲率±1/scale仍有限，但其乘积无法由公开f32高斯曲率字段表示。
    for scale in [1e-20, 1e25] {
        assert!(matches!(
            saddle(scale).curvature(0.5, 0.5),
            Err(SurfaceAnalysisError::NumericalRange)
        ));
    }
}

#[test]
fn quality_sampling_rejects_invalid_counts_before_work() {
    for samples in [0, 1, 1001, usize::MAX] {
        assert!(matches!(
            evaluate_surface_quality(&saddle(1.), samples),
            Err(SurfaceAnalysisError::InvalidSampling)
        ));
    }
}

#[test]
fn parameter_affine_change_preserves_curvature_and_native_domain_quality() {
    let original = saddle(1.);
    let mut changed = original.clone();
    changed.u_knots = vec![2., 2., 6., 6.];
    changed.v_knots = vec![-8., -8., -4., -4.];
    let curvature = changed.curvature(4., -6.).unwrap();
    assert!((curvature.k1 - 1.).abs() < 2e-5);
    assert!((curvature.k2 + 1.).abs() < 2e-5);
    let quality = evaluate_surface_quality(&changed, 3).unwrap();
    let baseline = evaluate_surface_quality(&original, 3).unwrap();
    assert!((quality.min_radius - baseline.min_radius).abs() < 2e-5);
    assert_eq!(quality.sample_count, 9);
    assert_eq!(quality.flat_sample_count, 0);
}

#[test]
fn planar_quality_reports_infinite_radii_and_explicit_flat_count() {
    let mut surface = saddle(1.);
    for row in &mut surface.control_points {
        for point in row {
            point.z = 0.;
        }
    }
    let quality = evaluate_surface_quality(&surface, 3).unwrap();
    assert_eq!(quality.min_radius, f32::INFINITY);
    assert_eq!(quality.max_radius, f32::INFINITY);
    assert_eq!(quality.avg_radius, f32::INFINITY);
    assert_eq!(quality.curvature_variation, 0.);
    assert_eq!(quality.sample_count, 9);
    assert_eq!(quality.flat_sample_count, 9);
}
