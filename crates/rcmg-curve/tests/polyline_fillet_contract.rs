//! 公共点片入口：真实几何/全局点预算/失败原子性；不依赖旧Offset DTO。
use rcmg_core::XYZ;
use rcmg_curve::{fillet::FilletError, fillet_polyline};

#[test]
fn total_budget_includes_all_arcs_straight_vertices_and_endpoints() {
    let source = [-XYZ::X, XYZ::<f64>::ZERO, XYZ::Y, XYZ::Y * 2., XYZ::Y * 3.];
    let before = source;
    let points = fillet_polyline(&source, 0.2, 1e-4, 4096).unwrap();
    assert_eq!(points.first(), source.first());
    assert_eq!(points.last(), source.last());
    assert_eq!(
        fillet_polyline(&source, 0.2, 1e-4, points.len()).unwrap(),
        points
    );
    for limit in [0, 1, source.len() - 1, points.len() - 1] {
        assert_eq!(
            fillet_polyline(&source, 0.2, 1e-4, limit),
            Err(FilletError::SampleBudget)
        );
        assert_eq!(source, before);
    }
}

#[test]
fn invalid_values_are_errors_and_valid_empty_path_is_distinct() {
    assert!(
        fillet_polyline::<f64>(&[], 0.2, 1e-4, 0)
            .unwrap()
            .is_empty()
    );
    for radius in [0., -1., f64::NAN, f64::INFINITY] {
        assert_eq!(
            fillet_polyline::<f64>(&[], radius, 1e-4, 0),
            Err(FilletError::InvalidRadius)
        );
    }
    assert_eq!(
        fillet_polyline(&[XYZ::new(f64::NAN, 0., 0.)], 0.2, 1e-4, 1),
        Err(FilletError::InvalidGeometry)
    );
    assert_eq!(
        fillet_polyline(&[XYZ::<f64>::ZERO], 0.2, 0., 1),
        Err(FilletError::InvalidSampling)
    );
}

#[test]
fn f32_and_f64_keep_native_precision_and_input_units() {
    for scale in [1e-10_f32, 1., 1e10] {
        let input = [-XYZ::X * scale, XYZ::ZERO, XYZ::Y * scale];
        let result = fillet_polyline(&input, 0.2 * scale, 1e-4 * scale, 4096).unwrap();
        for p in &result[1..result.len() - 1] {
            assert!(((*p - XYZ::new(-0.2, 0.2, 0.) * scale).length() / scale - 0.2).abs() < 2e-6);
        }
    }
    for scale in [1e-100_f64, 1., 1e100] {
        let input = [-XYZ::X * scale, XYZ::ZERO, XYZ::Y * scale];
        let result = fillet_polyline(&input, 0.2 * scale, 1e-4 * scale, 4096).unwrap();
        for p in &result[1..result.len() - 1] {
            assert!(((*p - XYZ::new(-0.2, 0.2, 0.) * scale).length() / scale - 0.2).abs() < 1e-13);
        }
    }
}
