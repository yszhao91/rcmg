//! 参数域闭合的误差证书回归。

use super::*;
use crate::{CurveGeometry, SurfaceGeometry};
use alloc::vec;

#[test]
fn closed_nurbs_extrusion_profile_uses_its_native_parameter_period() {
    let profile = CurveGeometry::Nurbs(rcmg_curve::NurbsCurve::new(
        vec![
            rcmg_core::XYZ::new(1.0, 0.0, 0.0),
            rcmg_core::XYZ::new(-1.0, 0.0, 0.0),
            rcmg_core::XYZ::new(1.0, 0.0, 0.0),
        ],
        vec![1.0; 3],
        vec![0.0, 0.0, 0.5, 1.0, 1.0],
        1,
    ));
    let surface = SurfaceGeometry::CurveExtrusion {
        profile,
        direction: rcmg_core::XYZ::new(0.0, 0.0, 1.0),
    };
    assert_eq!(surface_u_period(&surface), 1.0);
}

#[test]
fn short_transverse_segments_are_not_misclassified_as_parallel() {
    let parameter = segment_intersection_parameter(
        [-0.0005, 0.0],
        [0.0005, 0.0],
        [0.0, -0.0005],
        [0.0, 0.0005],
        1.0e-6,
    );

    assert_eq!(parameter, Some(0.5));
}

#[test]
fn adaptive_endpoint_certificates_bound_loop_closure() {
    let certified = loop_with_adaptive_gap(8.0e-6, 1.0e-5);
    assert_eq!(
        certified
            .tessellate(PCurveDomainOptions {
                tolerance: 1.0e-6,
                max_depth: 12,
            })
            .expect("相邻参数曲线证书覆盖的接缝应视为闭合")
            .len(),
        4
    );

    let invalid = loop_with_adaptive_gap(3.0e-5, 1.0e-5);
    assert!(
        matches!(
            invalid.tessellate(PCurveDomainOptions {
                tolerance: 1.0e-6,
                max_depth: 12,
            }),
            Err(PCurveDomainError::OpenLoop { .. })
        ),
        "超过调用容差与相邻证书总和的裂缝必须拒绝"
    );
}

#[test]
fn two_curve_closed_loop_keeps_enough_samples_for_domain_classification() {
    let loop_item = super::ExactParameterLoop {
        segments: vec![
            super::OrientedPCurveSegment {
                curve: crate::ParametricCurve2D::CircularArc {
                    center: [0.0, 0.0],
                    radius: 1.0,
                },
                parameter_range: (0.0, core::f32::consts::PI),
                reversed: false,
            },
            super::OrientedPCurveSegment {
                curve: crate::ParametricCurve2D::CircularArc {
                    center: [0.0, 0.0],
                    radius: 1.0,
                },
                parameter_range: (core::f32::consts::PI, core::f32::consts::TAU),
                reversed: false,
            },
        ],
    };

    let points = loop_item
        .tessellate(super::PCurveDomainOptions {
            tolerance: 2.0,
            max_depth: 4,
        })
        .expect("两段曲线组成的闭环不应因边数少被判为开环");
    assert!(points.len() >= 4);
}

#[test]
fn signed_area_preserves_parameter_loop_winding() {
    let options = PCurveDomainOptions {
        tolerance: 1.0e-6,
        max_depth: 12,
    };
    let counterclockwise = ExactParameterLoop {
        segments: vec![
            line([0.0, 0.0], [1.0, 0.0]),
            line([1.0, 0.0], [1.0, 1.0]),
            line([1.0, 1.0], [0.0, 1.0]),
            line([0.0, 1.0], [0.0, 0.0]),
        ],
    };
    let clockwise = ExactParameterLoop {
        segments: counterclockwise
            .segments
            .iter()
            .rev()
            .map(|segment| OrientedPCurveSegment {
                curve: segment.curve.clone(),
                parameter_range: segment.parameter_range,
                reversed: true,
            })
            .collect(),
    };

    assert!(counterclockwise.signed_area(options).unwrap() > 0.0);
    assert!(clockwise.signed_area(options).unwrap() < 0.0);
}

#[test]
fn dense_circular_domain_uses_the_same_boundary_and_parity_semantics() {
    let domain = ExactParameterFaceDomain {
        outer: ExactParameterLoop {
            segments: vec![OrientedPCurveSegment {
                curve: ParametricCurve2D::CircularArc {
                    center: [2.0, -1.0],
                    radius: 3.0,
                },
                parameter_range: (0.0, core::f32::consts::TAU),
                reversed: false,
            }],
        },
        holes: Vec::new(),
    }
    .tessellate(PCurveDomainOptions {
        tolerance: 1.0e-6,
        max_depth: 20,
    })
    .expect("完整圆参数域应可离散");

    assert!(domain.outer_points().len() > 1_000);
    assert_eq!(domain.classify([2.0, -1.0]), ParameterFaceLocation::Inside);
    assert_eq!(domain.classify([6.0, -1.0]), ParameterFaceLocation::Outside);
    assert_eq!(
        domain.classify([5.0, -1.0]),
        ParameterFaceLocation::Boundary
    );
    let crossings = domain.segment_crossings([-2.0, -1.0], [6.0, -1.0], 0.0);
    assert_eq!(crossings.len(), 2);
    assert!((crossings[0] - 0.125).abs() <= 1.0e-5);
    assert!((crossings[1] - 0.875).abs() <= 1.0e-5);
}

fn loop_with_adaptive_gap(gap: f32, certificate: f32) -> ExactParameterLoop {
    ExactParameterLoop {
        segments: vec![
            line([0.0, 0.0], [1.0, 0.0]),
            OrientedPCurveSegment {
                curve: ParametricCurve2D::AdaptivePolyline {
                    parameters: vec![0.0, 1.0],
                    points: vec![[1.0 + gap, 0.0], [1.0, 1.0]],
                    max_deviation: certificate,
                },
                parameter_range: (0.0, 1.0),
                reversed: false,
            },
            line([1.0, 1.0], [0.0, 1.0]),
            line([0.0, 1.0], [0.0, 0.0]),
        ],
    }
}

fn line(start: [f32; 2], end: [f32; 2]) -> OrientedPCurveSegment {
    OrientedPCurveSegment {
        curve: ParametricCurve2D::Line {
            origin: start,
            direction: [end[0] - start[0], end[1] - start[1]],
        },
        parameter_range: (0.0, 1.0),
        reversed: false,
    }
}
