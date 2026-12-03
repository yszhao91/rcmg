//! 原生参数比例与空间长度解耦；端点以独立二进制有理数给定。
use crate::{PCurveError, ParametricCurve2D};

fn power(exponent: i32) -> f32 {
    f32::from_bits(((127 + exponent) as u32) << 23)
}

fn source(exponent: i32) -> ParametricCurve2D {
    ParametricCurve2D::Line {
        origin: [3.0, -2.0],
        direction: [power(exponent), -power(exponent - 1)],
    }
}

fn bits(point: [f32; 2]) -> [u32; 2] {
    point.map(f32::to_bits)
}

#[test]
fn finite_nonzero_tiny_line_scale_keeps_analytic_type_and_exact_dyadic_points() {
    for exponent in [26, 40, 80] {
        let original = source(exponent);
        let scale = power(-exponent);
        let forward = original.affine_reparameterized(scale, 0.0).unwrap();
        let reverse = original.affine_reparameterized(-scale, scale).unwrap();
        assert_eq!(
            forward,
            ParametricCurve2D::Line {
                origin: [3.0, -2.0],
                direction: [1.0, -0.5],
            }
        );
        assert_eq!(
            reverse,
            ParametricCurve2D::Line {
                origin: [4.0, -2.5],
                direction: [-1.0, 0.5],
            }
        );
        for parameter in [0.0, 0.25, 0.5, 1.0] {
            assert_eq!(
                bits(forward.evaluate(parameter).unwrap()),
                bits([3.0 + parameter, -2.0 - parameter * 0.5])
            );
            assert_eq!(
                bits(reverse.evaluate(parameter).unwrap()),
                bits([4.0 - parameter, -2.5 + parameter * 0.5])
            );
        }
        assert_eq!(original, source(exponent));
    }
}

#[test]
fn two_endpoint_small_scale_map_stays_line_in_both_directions() {
    let original = source(26);
    let span = power(-26);
    for (correspondence, expected) in [
        ([(0.0, 0.0), (1.0, span)], [[3.0, -2.0], [4.0, -2.5]]),
        ([(0.0, span), (1.0, 0.0)], [[4.0, -2.5], [3.0, -2.0]]),
    ] {
        let result = original
            .piecewise_reparameterized(&correspondence, 1.0e-5)
            .unwrap();
        assert!(matches!(result, ParametricCurve2D::Line { .. }));
        for (index, parameter) in [0.0, 1.0].into_iter().enumerate() {
            assert_eq!(
                bits(result.evaluate(parameter).unwrap()),
                bits(expected[index])
            );
        }
    }
}

#[test]
fn tiny_native_three_point_nonlinear_map_remains_polyline() {
    let original = source(26);
    let span = power(-26);
    let result = original
        .piecewise_reparameterized(&[(0.0, 0.0), (0.5, span * 0.25), (1.0, span)], 1.0e-5)
        .unwrap();
    assert!(matches!(result, ParametricCurve2D::AdaptivePolyline { .. }));
    for (parameter, point) in [
        (0.0, [3.0, -2.0]),
        (0.5, [3.25, -2.125]),
        (1.0, [4.0, -2.5]),
    ] {
        assert_eq!(bits(result.evaluate(parameter).unwrap()), bits(point));
    }
}

#[test]
fn invalid_or_unrepresentable_line_maps_still_fail_typed_validation() {
    let original = source(26);
    for (scale, offset) in [
        (0.0, 0.0),
        (-0.0, 0.0),
        (f32::NAN, 0.0),
        (f32::INFINITY, 0.0),
        (f32::NEG_INFINITY, 0.0),
        (1.0, f32::NAN),
        (1.0, f32::INFINITY),
    ] {
        assert_eq!(
            original.affine_reparameterized(scale, offset),
            Err(PCurveError::InvalidParameterMap)
        );
    }
    let tiny = ParametricCurve2D::Line {
        origin: [0.0; 2],
        direction: [f32::from_bits(1), 0.0],
    };
    assert_eq!(
        tiny.affine_reparameterized(0.5, 0.0),
        Err(PCurveError::DegenerateAxis)
    );
    let huge = ParametricCurve2D::Line {
        origin: [f32::MAX, 0.0],
        direction: [f32::MAX, 0.0],
    };
    assert_eq!(
        huge.affine_reparameterized(2.0, 0.0),
        Err(PCurveError::NonFiniteData)
    );
    assert_eq!(
        huge.affine_reparameterized(1.0, 2.0),
        Err(PCurveError::NonFiniteData)
    );
}

#[test]
fn angular_nonunit_scale_keeps_original_certified_polyline_fallback() {
    let arc = ParametricCurve2D::CircularArc {
        center: [0.0; 2],
        radius: 2.0,
    };
    assert_eq!(
        arc.affine_reparameterized(power(-26), 0.0),
        Err(PCurveError::InvalidParameterMap)
    );
    assert!(matches!(
        arc.piecewise_reparameterized(&[(2.0, 0.0), (4.0, 1.0)], 1.0e-5)
            .unwrap(),
        ParametricCurve2D::AdaptivePolyline { .. }
    ));
}

#[test]
fn tiny_line_shifted_target_parameters_keep_original_uv_endpoint_residual_budget() {
    let original = ParametricCurve2D::Line {
        origin: [0.1, 0.0],
        direction: [power(26), 0.0],
    };
    let target = power(30);
    let correspondence = [(target, 0.0), (target + 128.0, power(-26))];
    let result = original
        .piecewise_reparameterized(&correspondence, 1.0e-5)
        .unwrap();
    assert!(matches!(result, ParametricCurve2D::AdaptivePolyline { .. }));
    for ((parameter, _), expected) in correspondence.into_iter().zip([[0.1_f32, 0.0], [1.1, 0.0]]) {
        assert_eq!(bits(result.evaluate(parameter).unwrap()), bits(expected));
    }
}
