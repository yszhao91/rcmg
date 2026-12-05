use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, ParametricCurve2D};

use super::{analyze_parameter_overlap, certify_spatial_mapping};
use crate::exact_face_fragment_lineage::WholeBoundaryOverlapFailureRule;

#[test]
fn short_certified_polyline_maps_monotonically_into_a_long_line() {
    let start = 6.190_843_f32;
    let end = f32::from_bits(start.to_bits() + 4);
    let source = ParametricCurve2D::AdaptivePolyline {
        parameters: alloc::vec![start, end],
        points: alloc::vec![[0.25, 0.0], [0.75, 0.0]],
        max_deviation: 1.0e-8,
    };
    let boundary = ParametricCurve2D::Line {
        origin: [0.0, 0.0],
        direction: [1.0, 0.0],
    };

    let analysis =
        analyze_parameter_overlap(&source, (start, end), &boundary, (0.0, 1.0), 0.0, 1.0e-7);
    let overlap = analysis
        .overlap
        .expect("严格单调且误差证书合格的短段应通过");
    assert_eq!(overlap.first, (start, end));
    assert_eq!(overlap.second, (0.25, 0.75));
}

#[test]
fn hidden_polyline_spike_between_nine_uniform_samples_is_rejected() {
    let mut parameters = alloc::vec![0.0_f32];
    let mut points = alloc::vec![[0.0_f32, 0.0_f32]];
    parameters.push(0.0625);
    points.push([0.0625, 1.0]);
    for index in 1..=8 {
        let parameter = index as f32 / 8.0;
        parameters.push(parameter);
        points.push([parameter, 0.0]);
    }
    let source = ParametricCurve2D::AdaptivePolyline {
        parameters,
        points,
        max_deviation: 1.0e-8,
    };
    let boundary = ParametricCurve2D::Line {
        origin: [0.0, 0.0],
        direction: [1.0, 0.0],
    };

    let analysis =
        analyze_parameter_overlap(&source, (0.0, 1.0), &boundary, (0.0, 1.0), 0.0, 1.0e-6);
    assert!(analysis.overlap.is_none());
    assert_eq!(
        analysis.failure_rule,
        WholeBoundaryOverlapFailureRule::DeviationBudgetExceeded
    );
}

#[test]
fn circular_arc_spatial_direction_matching_parameter_overlap_is_certified() {
    let (source, boundary) = oppositely_parameterized_arcs();

    let analysis =
        certify_spatial_mapping(&source, (0.2, 1.4), &boundary, (-0.2, -1.4), true, 1.0e-6);

    assert!(analysis.certified);
}

#[test]
fn circular_arc_spatial_direction_conflicting_with_parameter_overlap_is_rejected() {
    let (source, boundary) = oppositely_parameterized_arcs();

    let analysis =
        certify_spatial_mapping(&source, (0.2, 1.4), &boundary, (-0.2, -1.4), false, 1.0e-6);

    assert!(!analysis.certified);
    assert_eq!(
        analysis.failure_rule,
        WholeBoundaryOverlapFailureRule::CircularArcParameterDirectionMismatch
    );
}

fn oppositely_parameterized_arcs() -> (CurveGeometry, CurveGeometry) {
    let source = CurveGeometry::CircularArc {
        center: XYZ::new(0.0, 0.0, 0.0),
        normal: XYZ::new(0.0, 0.0, 1.0),
        reference_direction: XYZ::new(1.0, 0.0, 0.0),
        radius: 4.0,
        start_angle: 0.2,
        end_angle: 1.4,
    };
    let boundary = CurveGeometry::CircularArc {
        center: XYZ::new(0.0, 0.0, 0.0),
        normal: XYZ::new(0.0, 0.0, -1.0),
        reference_direction: XYZ::new(1.0, 0.0, 0.0),
        radius: 4.0,
        start_angle: -1.4,
        end_angle: -0.2,
    };
    (source, boundary)
}
