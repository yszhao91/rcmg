use super::batch_fixture::*;
use crate::*;
use rcmg_core::XYZ;

fn rejected(
    t: &mut BRepTopology,
    requests: &[EdgeSplitRequest<'_>],
    new_points: &[XYZ<f32>],
    tolerance: f32,
    expected: EdgeSplitBatchError,
) {
    let before = witness(t);
    assert_eq!(
        split_brep_edges(t, requests, new_points, tolerance, budget()),
        Err(expected)
    );
    assert_eq!(witness(t), before);
}

#[test]
fn bad_later_request_never_partially_splits_first_edge() {
    let mut t = cross();
    let first = [point(0.5, 0)];
    let wrong = [point(0.5, 1)];
    rejected(
        &mut t,
        &[
            EdgeSplitRequest {
                edge: EdgeId(0),
                points: &first,
            },
            EdgeSplitRequest {
                edge: EdgeId(999),
                points: &wrong,
            },
        ],
        &[XYZ::new(1.0, 1.0, 0.0), XYZ::ZERO],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::InvalidEdge),
    );
}

#[test]
fn shared_slot_must_match_every_incident_curve_not_just_first() {
    let mut t = cross();
    t.edges[1].curve = CurveGeometry::Line {
        start: XYZ::new(1.25, 0.0, 0.0),
        end: XYZ::new(1.25, 2.0, 0.0),
    };
    t.vertices[2].point = XYZ::new(1.25, 0.0, 0.0);
    t.vertices[3].point = XYZ::new(1.25, 2.0, 0.0);
    let cut = [point(0.5, 0)];
    rejected(
        &mut t,
        &[
            EdgeSplitRequest {
                edge: EdgeId(0),
                points: &cut,
            },
            EdgeSplitRequest {
                edge: EdgeId(1),
                points: &cut,
            },
        ],
        &[XYZ::new(1.0, 1.0, 0.0)],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::InvalidSplitPoint),
    );
}

#[test]
fn duplicate_edge_new_slot_unused_vertex_and_off_curve_are_atomic() {
    let mut t = cross();
    let cut = [point(0.5, 0)];
    let r = EdgeSplitRequest {
        edge: EdgeId(0),
        points: &cut,
    };
    rejected(
        &mut t,
        &[r, r],
        &[XYZ::new(1.0, 1.0, 0.0)],
        1e-5,
        EdgeSplitBatchError::DuplicateEdge,
    );
    let wrong = [point(0.5, 1)];
    rejected(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &wrong,
        }],
        &[XYZ::new(1.0, 1.0, 0.0)],
        1e-5,
        EdgeSplitBatchError::InvalidVertex,
    );
    rejected(
        &mut t,
        &[],
        &[XYZ::ZERO],
        1e-5,
        EdgeSplitBatchError::InvalidVertex,
    );
    rejected(
        &mut t,
        &[r],
        &[XYZ::new(1.0, 1.01, 0.0)],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::InvalidSplitPoint),
    );
    let old = [EdgeSplitVertexPoint {
        parameter: 0.5,
        vertex: EdgeSplitVertex::Existing(VertexId(999)),
    }];
    rejected(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &old,
        }],
        &[],
        1e-5,
        EdgeSplitBatchError::InvalidVertex,
    );
}

#[test]
fn exact_and_geometrically_indistinguishable_parameters_are_rejected() {
    let mut t = cross();
    let cut = [point(0.5, 0), point(0.5, 1)];
    rejected(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &cut,
        }],
        &[XYZ::new(1.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::DuplicateParameter),
    );
    let close = [point(0.5, 0), point(0.5000001, 1)];
    rejected(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &close,
        }],
        &[XYZ::new(1.0, 1.0, 0.0), XYZ::new(1.0000002, 1.0, 0.0)],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::DuplicateParameter),
    );
}

#[test]
fn invalid_parameter_tolerance_and_nan_payload_preserve_all_input_bits() {
    let mut t = cross();
    for parameter in [0.0, 1.0, -1.0, 2.0, f32::NAN, f32::INFINITY] {
        let cut = [point(parameter, 0)];
        rejected(
            &mut t,
            &[EdgeSplitRequest {
                edge: EdgeId(0),
                points: &cut,
            }],
            &[XYZ::new(1.0, 1.0, 0.0)],
            1e-5,
            EdgeSplitBatchError::Input(EdgeSplitError::InvalidSplitPoint),
        );
    }
    for tolerance in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        rejected(
            &mut t,
            &[],
            &[],
            tolerance,
            EdgeSplitBatchError::Input(EdgeSplitError::InvalidTolerance),
        );
    }
    t.vertices[5].point.z = f32::from_bits(0x7fc01234);
    let cut = [point(0.5, 0)];
    rejected(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &cut,
        }],
        &[XYZ::new(1.0, f32::from_bits(0x7fc05678), 0.0)],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::InvalidSplitPoint),
    );
}

#[test]
fn degenerate_source_and_bad_pcurve_do_not_publish_partial_tables() {
    let mut t = cross();
    t.edges[0].parameter_range = (0.5, 0.5);
    rejected(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &[],
        }],
        &[],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::DegenerateRange),
    );
    let mut t = two_faces();
    t.pcurves[4].edge_index = 999;
    let cut = [point(0.5, 0)];
    rejected(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &cut,
        }],
        &[XYZ::new(1.0, 0.0, 0.0)],
        1e-5,
        EdgeSplitBatchError::Input(EdgeSplitError::InvalidTopology),
    );
}
