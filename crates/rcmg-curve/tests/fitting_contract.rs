//! 拟合入口的独立几何与失败合同，不以报告中的零误差代替曲线验收。
use rcmg_core::XYZ;
use rcmg_curve::{
    FitError, FitResult, NurbsCurve, fit_approximation, fit_bezier_least_squares, fit_interpolation,
};

fn as_curve(fitted: &FitResult<f64>, degree: usize) -> NurbsCurve<f64> {
    let knots = fitted
        .knots
        .clone()
        .unwrap_or_else(|| [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat());
    NurbsCurve::uniform(fitted.control_points.clone(), knots, degree)
}

fn arch() -> [XYZ<f64>; 3] {
    [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(2.0, 0.0, 0.0),
    ]
}

#[test]
fn degree_one_interpolation_passes_all_three_points_including_end() {
    let points = arch();
    let fitted = fit_interpolation(&points, 1).unwrap();
    let curve = as_curve(&fitted, 1);
    for (parameter, expected) in [0.0, 0.5, 1.0].into_iter().zip(points) {
        assert!((curve.evaluate(parameter) - expected).length() < 1e-12);
    }
    assert!(fitted.max_error < 1e-12);
    assert!(fitted.error < 1e-12);
}

#[test]
fn nonuniform_samples_use_interpolation_knots_not_uniform_approximation_knots() {
    let parameters = [0.0, 0.001, 0.002, 1.0];
    let points = parameters.map(|x| XYZ::new(x, 0.0, 0.0));
    let fitted = fit_interpolation(&points, 1).unwrap();
    let curve = as_curve(&fitted, 1);
    assert_eq!(
        fitted.knots.as_ref().unwrap(),
        &[0.0, 0.0, 0.001, 0.002, 1.0, 1.0]
    );
    for (parameter, expected) in parameters.into_iter().zip(points) {
        assert!((curve.evaluate(parameter) - expected).length() < 1e-12);
    }
}

#[test]
fn quadratic_interpolation_has_analytic_bezier_controls() {
    let fitted = fit_interpolation(&arch(), 2).unwrap();
    assert!(fitted.knots.is_none());
    assert!((fitted.control_points[1] - XYZ::new(1.0, 2.0, 0.0)).length() < 1e-12);
    let curve = as_curve(&fitted, 2);
    for t in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let expected = XYZ::new(2.0 * t, 4.0 * t * (1.0 - t), 0.0);
        assert!((curve.evaluate(t) - expected).length() < 1e-12);
    }
}

#[test]
fn least_squares_preserves_endpoints_and_reports_actual_rms_and_maximum() {
    let points = arch();
    let fitted = fit_bezier_least_squares(&points, 1).unwrap();
    assert_eq!(fitted.control_points, vec![points[0], points[2]]);
    assert!((fitted.error - (1.0_f64 / 3.0).sqrt()).abs() < 1e-12);
    assert!((fitted.max_error - 1.0).abs() < 1e-12);
}

#[test]
fn approximation_tolerance_is_maximum_sample_distance_not_rms_or_stagnation() {
    // 三个等参数拱点的一次无约束最小二乘解：x=2t，y=1/3。
    // RMS=sqrt(2)/3，最大残差=2/3，所以0.6必须拒绝，0.7可以接受。
    let error = fit_approximation(&arch(), 2, 1, 0.6).unwrap_err();
    let FitError::ToleranceNotMet {
        tolerance,
        rms_error,
        max_error,
    } = error
    else {
        panic!("应报告目标未达到，实际={error:?}");
    };
    assert_eq!(tolerance, 0.6);
    assert!((rms_error - 2.0_f64.sqrt() / 3.0).abs() < 1e-12);
    assert!((max_error - 2.0 / 3.0).abs() < 1e-12);
    let fitted = fit_approximation(&arch(), 2, 1, 0.7).unwrap();
    assert!((fitted.control_points[0] - XYZ::new(0.0, 1.0 / 3.0, 0.0)).length() < 1e-12);
    assert!((fitted.control_points[1] - XYZ::new(2.0, 1.0 / 3.0, 0.0)).length() < 1e-12);
    assert!((fitted.max_error - max_error).abs() < 1e-12);
}

#[test]
fn invalid_counts_and_requested_degree_are_not_silently_changed() {
    let points = arch();
    assert!(matches!(
        fit_interpolation::<f64>(&[], 1),
        Err(FitError::InsufficientPoints)
    ));
    assert!(matches!(
        fit_interpolation(&points[..1], 1),
        Err(FitError::InsufficientPoints)
    ));
    for degree in [0, points.len(), usize::MAX] {
        assert!(matches!(
            fit_interpolation(&points, degree),
            Err(FitError::InvalidDegree)
        ));
        assert!(matches!(
            fit_bezier_least_squares(&points, degree),
            Err(FitError::InvalidDegree)
        ));
    }
    for count in [0, 1, 4, usize::MAX] {
        assert!(matches!(
            fit_approximation(&points, count, 1, 0.1),
            Err(FitError::InvalidControlCount)
        ));
    }
}

#[test]
fn nonfinite_inputs_bad_tolerances_and_repeated_parameters_are_explicit_errors() {
    for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let mut points = arch();
        points[1].x = invalid;
        assert!(matches!(
            fit_interpolation(&points, 1),
            Err(FitError::NonFiniteInput)
        ));
        assert!(matches!(
            fit_bezier_least_squares(&points, 2),
            Err(FitError::NonFiniteInput)
        ));
        assert!(matches!(
            fit_approximation(&points, 2, 1, 1.0),
            Err(FitError::NonFiniteInput)
        ));
    }
    for tolerance in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            fit_approximation(&arch(), 2, 1, tolerance),
            Err(FitError::InvalidTolerance)
        ));
    }
    let repeated = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
    ];
    assert!(matches!(
        fit_interpolation(&repeated, 1),
        Err(FitError::DegenerateParameterization)
    ));
    assert!(matches!(
        fit_bezier_least_squares(&repeated, 2),
        Err(FitError::DegenerateParameterization)
    ));
    assert!(matches!(
        fit_approximation(&repeated, 2, 1, 1.0),
        Err(FitError::DegenerateParameterization)
    ));
}

#[test]
fn representable_geometry_keeps_its_scale_for_f64_and_f32() {
    for scale in [1e-200_f64, 1.0, 1e200] {
        let points = arch().map(|point| point * scale);
        let fitted = fit_interpolation(&points, 2).unwrap();
        let control = fitted.control_points[1] / scale;
        assert!((control - XYZ::new(1.0, 2.0, 0.0)).length() < 1e-12);
        assert!(fitted.error.is_finite() && fitted.max_error.is_finite());
        assert!(fitted.max_error / scale < 1e-12);
    }
    for scale in [1e-30_f32, 1.0, 1e30] {
        let points = [
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(scale, scale, 0.0),
            XYZ::new(2.0 * scale, 0.0, 0.0),
        ];
        let fitted = fit_interpolation(&points, 2).unwrap();
        let control = fitted.control_points[1] / scale;
        assert!((control - XYZ::new(1.0, 2.0, 0.0)).length() < 2e-6);
        assert!(fitted.max_error / scale < 2e-6);
    }
}

#[test]
fn finite_inputs_with_unrepresentable_difference_do_not_publish_nonfinite_controls() {
    let points = [XYZ::new(-f64::MAX, 0.0, 0.0), XYZ::new(f64::MAX, 0.0, 0.0)];
    assert!(matches!(
        fit_interpolation(&points, 1),
        Err(FitError::NumericalRange)
    ));
}

#[test]
fn approximation_with_equal_sample_count_still_checks_its_error_contract() {
    let fitted = fit_approximation(&arch(), 3, 2, 1e-12).unwrap();
    assert!(fitted.max_error <= 1e-12);
    assert_eq!(fitted.control_points.len(), 3);
}

#[test]
fn fixed_endpoints_survive_cancellation_when_restoring_world_coordinates() {
    // 两端均可表示，但把第二端点先减1e20再加回来会变成0；端点约束不能丢。
    let points = [XYZ::new(1e20_f64, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];
    for fitted in [
        fit_interpolation(&points, 1).unwrap(),
        fit_bezier_least_squares(&points, 1).unwrap(),
    ] {
        assert_eq!(fitted.control_points, points);
        let curve = as_curve(&fitted, 1);
        assert_eq!(curve.evaluate(0.0), points[0]);
        assert_eq!(curve.evaluate(1.0), points[1]);
        assert_eq!(fitted.error, 0.0);
        assert_eq!(fitted.max_error, 0.0);
    }
}

#[test]
fn closed_polyline_interpolation_keeps_every_corner_and_closed_endpoint() {
    // 首尾相同不等于连续采样重复；合法闭环必须保留。
    let points = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 0.0),
    ];
    let fitted = fit_interpolation(&points, 1).unwrap();
    let curve = as_curve(&fitted, 1);
    for (t, expected) in [0.0, 0.25, 0.5, 0.75, 1.0].into_iter().zip(points) {
        assert!((curve.evaluate(t) - expected).length() < 1e-12);
    }
    assert_eq!(curve.evaluate(0.0), curve.evaluate(1.0));
}

#[test]
fn translation_and_axis_permutation_preserve_fitted_geometry_and_error() {
    let transform = |point: XYZ<f64>| XYZ::new(point.z + 7.0, point.x - 3.0, point.y + 11.0);
    let points = arch();
    let transformed = points.map(transform);
    let original = fit_approximation(&points, 2, 1, 0.7).unwrap();
    let shifted = fit_approximation(&transformed, 2, 1, 0.7).unwrap();
    for (&control, &actual) in original.control_points.iter().zip(&shifted.control_points) {
        assert!((transform(control) - actual).length() < 1e-12);
    }
    assert!((original.error - shifted.error).abs() < 1e-12);
    assert!((original.max_error - shifted.max_error).abs() < 1e-12);
}
