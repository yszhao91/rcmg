//! 原平面/空间/变距行为保留并加强，不以非空点列签收正确性。
use super::*;
use crate::{CubicBezier, QuadraticBezier};
use rcmg_core::XYZ;
fn adaptive() -> OffsetOptions<f32> {
    OffsetOptions {
        sampling: OffsetSampling::Adaptive {
            chord_tolerance: 1e-4,
            initial_segments: 4,
            max_depth: 20,
        },
        max_output_points: 4096,
        max_evaluations: 16384,
    }
}
#[test]
fn test_offset_curve_2d() {
    let curve = CubicBezier::new(
        XYZ::ZERO,
        XYZ::new(1., 1., 0.),
        XYZ::new(2., 1., 0.),
        XYZ::new(3., 0., 0.),
    );
    let result = sample_offset_curve(
        &curve,
        |_| 0.5,
        OffsetDirection::CrossTangent(XYZ::Z),
        adaptive(),
        |_| true,
    )
    .unwrap();
    assert_eq!(result.points.len(), result.parameters.len());
    for (&p, &t) in result.points.iter().zip(&result.parameters) {
        let source = crate::Curve::evaluate(&curve, t);
        let tangent = crate::Curve::tangent(&curve, t);
        assert!(((p - source).length() - 0.5).abs() < 2e-6);
        assert!((p - source).dot(tangent).abs() < 2e-6);
        assert_eq!(p.z, 0.);
    }
}
#[test]
fn test_offset_curve_3d() {
    let curve = CubicBezier::new(
        XYZ::ZERO,
        XYZ::new(1., 1., 1.),
        XYZ::new(2., 1., 1.),
        XYZ::new(3., 0., 0.),
    );
    let result = sample_offset_curve(
        &curve,
        |_| 0.5,
        OffsetDirection::ProjectedReference(XYZ::Z),
        adaptive(),
        |_| true,
    )
    .unwrap();
    for (&p, &t) in result.points.iter().zip(&result.parameters) {
        let source = crate::Curve::evaluate(&curve, t);
        let tangent = crate::Curve::tangent(&curve, t);
        assert!(((p - source).length() - 0.5).abs() < 2e-6);
        assert!((p - source).dot(tangent).abs() < 2e-6);
    }
}
#[test]
fn test_offset_curve_variable() {
    let curve = CubicBezier::new(
        XYZ::ZERO,
        XYZ::new(1., 1., 0.),
        XYZ::new(2., 1., 0.),
        XYZ::new(3., 0., 0.),
    );
    let result = sample_offset_curve(
        &curve,
        |t| 0.5 * t,
        OffsetDirection::CrossTangent(XYZ::Z),
        adaptive(),
        |_| true,
    )
    .unwrap();
    for (&p, &t) in result.points.iter().zip(&result.parameters) {
        assert!(((p - crate::Curve::evaluate(&curve, t)).length() - 0.5 * t).abs() < 2e-6);
    }
}
#[test]
fn fixed_samples_preserve_source_and_have_no_error_certificate() {
    let curve = QuadraticBezier::new(XYZ::ZERO, XYZ::X, XYZ::X * 2.);
    let result = sample_offset_curve(
        &curve,
        |_| 0.25,
        OffsetDirection::CrossTangent(XYZ::Z),
        OffsetOptions {
            sampling: OffsetSampling::Uniform { points: 10 },
            max_output_points: 10,
            max_evaluations: 10,
        },
        |_| true,
    )
    .unwrap();
    assert_eq!(result.evaluations, 10);
    assert_eq!(result.points.len(), 10);
    assert_eq!(result.max_sampled_deviation, None);
    for p in result.points {
        assert!((p.y - 0.25).abs() < 2e-6);
    }
}
