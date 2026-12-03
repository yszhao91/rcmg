use super::batch_fixture::*;
use crate::*;
use alloc::{format, vec};
use rcmg_core::XYZ;

#[test]
fn two_crossing_edges_share_exactly_one_explicit_new_vertex() {
    let mut t = cross();
    let old_vertices = format!("{:?}", t.vertices);
    let unrelated = format!("{:?}", t.edges[2]);
    let cut = [point(0.5, 0)];
    let r = split_brep_edges(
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
        budget(),
    )
    .unwrap();
    assert_eq!(r.new_vertices, vec![VertexId(6)]);
    assert_eq!(r.mappings[0].split.vertices, r.mappings[1].split.vertices);
    assert_eq!(t.vertices.len(), 7);
    assert_eq!(t.edges.len(), 5);
    assert_eq!(format!("{:?}", &t.vertices[..6]), old_vertices);
    assert_eq!(format!("{:?}", t.edges[2]), unrelated);
    for m in &r.mappings {
        assert_eq!(t.edges[m.split.edges[0].0].end_vertex, VertexId(6));
        assert_eq!(t.edges[m.split.edges[1].0].start_vertex, VertexId(6));
    }
    assert!(t.faces.is_empty());
    t.validate().unwrap();
}

#[test]
fn interior_cut_reuses_other_edges_existing_endpoint_without_new_vertex() {
    let mut t = BRepTopology::new();
    line(&mut t, XYZ::ZERO, XYZ::new(2.0, 0.0, 0.0));
    let branch = line(&mut t, XYZ::new(1.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0));
    let endpoint = t.edges[branch.0].start_vertex;
    let old = format!("{:?}", t.vertices);
    let cut = [EdgeSplitVertexPoint {
        parameter: 0.5,
        vertex: EdgeSplitVertex::Existing(endpoint),
    }];
    let r = split_brep_edges(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &cut,
        }],
        &[],
        1e-5,
        budget(),
    )
    .unwrap();
    assert!(r.new_vertices.is_empty());
    assert_eq!(r.mappings[0].split.vertices, vec![endpoint]);
    assert_eq!(format!("{:?}", t.vertices), old);
    assert_eq!(t.edges.len(), 3);
    t.validate().unwrap();
}

#[test]
fn unsorted_multi_cut_updates_both_face_uses_and_native_pcurves() {
    let mut t = two_faces();
    let untouched = format!("{:?}", t.edges[2]);
    let vertices = format!("{:?}", t.vertices);
    let first = [point(0.75, 0), point(0.25, 1)];
    let second = [point(0.5, 2)];
    let r = split_brep_edges(
        &mut t,
        &[
            EdgeSplitRequest {
                edge: EdgeId(0),
                points: &first,
            },
            EdgeSplitRequest {
                edge: EdgeId(1),
                points: &second,
            },
        ],
        &[
            XYZ::new(1.5, 0.0, 0.0),
            XYZ::new(0.5, 0.0, 0.0),
            XYZ::new(2.0, 1.0, 0.0),
        ],
        1e-5,
        budget(),
    )
    .unwrap();
    assert_eq!(r.mappings[0].split.vertices, vec![VertexId(7), VertexId(6)]);
    assert_eq!(
        r.mappings[0].split.edges,
        vec![EdgeId(0), EdgeId(7), EdgeId(8)]
    );
    assert_eq!(t.loops[0].edges.len(), 7);
    assert_eq!(t.loops[1].edges.len(), 6);
    assert_eq!(
        &t.loops[1].edges[3..],
        &[
            OrientedEdge::reversed(EdgeId(8)),
            OrientedEdge::reversed(EdgeId(7)),
            OrientedEdge::reversed(EdgeId(0))
        ]
    );
    assert_eq!(t.pcurves.len(), 13);
    for p in &t.pcurves {
        assert_eq!(p.parameter_range, t.edges[p.edge_id.0].parameter_range);
        assert_eq!(t.loops[p.loop_id.0].edges[p.edge_index].edge_id, p.edge_id);
        for parameter in [p.parameter_range.0, p.parameter_range.1] {
            let uv = p.curve.evaluate(parameter).unwrap();
            let xyz = evaluate_curve(&t.edges[p.edge_id.0].curve, parameter);
            assert_eq!(uv, [xyz.x, xyz.y]);
        }
    }
    assert_eq!(format!("{:?}", t.edges[2]), untouched);
    assert_eq!(format!("{:?}", &t.vertices[..6]), vertices);
    assert_eq!(t.vertices[0].point.x.to_bits(), (-0.0_f32).to_bits());
    t.validate().unwrap();
}

#[test]
fn descending_non_unit_native_range_preserves_source_direction() {
    let mut t = BRepTopology::new();
    let a = t.add_vertex(XYZ::new(6.0, 0.0, 0.0));
    let b = t.add_vertex(XYZ::new(2.0, 0.0, 0.0));
    let e = t.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: XYZ::ZERO,
            end: XYZ::new(1.0, 0.0, 0.0),
        },
        (6.0, 2.0),
    );
    let cut = [point(3.0, 0), point(5.0, 1)];
    let r = split_brep_edges(
        &mut t,
        &[EdgeSplitRequest {
            edge: e,
            points: &cut,
        }],
        &[XYZ::new(3.0, 0.0, 0.0), XYZ::new(5.0, 0.0, 0.0)],
        1e-5,
        budget(),
    )
    .unwrap();
    let ranges = r.mappings[0]
        .split
        .edges
        .iter()
        .map(|e| t.edges[e.0].parameter_range)
        .collect::<alloc::vec::Vec<_>>();
    assert_eq!(ranges, vec![(6.0, 5.0), (5.0, 3.0), (3.0, 2.0)]);
}

#[test]
fn empty_cut_is_strict_noop_and_legacy_entry_uses_same_results() {
    let mut t = cross();
    let before = witness(&t);
    let r = split_brep_edges(
        &mut t,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &[],
        }],
        &[],
        1e-5,
        budget(),
    )
    .unwrap();
    assert_eq!(r.mappings[0].split.edges, vec![EdgeId(0)]);
    assert_eq!(witness(&t), before);
    let mut inplace = t.clone();
    let points = [EdgeSplitPoint {
        parameter: 0.5,
        point: XYZ::new(1.0, 1.0, 0.0),
    }];
    let safe = split_brep_edge(&mut t, EdgeId(0), &points, 1e-5).unwrap();
    let other = split_brep_edge_in_place(&mut inplace, EdgeId(0), &points, 1e-5).unwrap();
    assert_eq!(safe, other);
    assert_eq!(format!("{t:?}"), format!("{inplace:?}"));
}

#[test]
fn legacy_unsorted_points_keep_original_ordered_dense_allocation() {
    let mut t = cross();
    let points = [
        EdgeSplitPoint {
            parameter: 0.75,
            point: XYZ::new(1.5, 1.0, 0.0),
        },
        EdgeSplitPoint {
            parameter: 0.25,
            point: XYZ::new(0.5, 1.0, 0.0),
        },
    ];
    let r = split_brep_edge(&mut t, EdgeId(0), &points, 1e-5).unwrap();
    assert_eq!(r.vertices, vec![VertexId(6), VertexId(7)]);
    assert_eq!(t.vertices[6].point, XYZ::new(0.5, 1.0, 0.0));
    assert_eq!(t.vertices[7].point, XYZ::new(1.5, 1.0, 0.0));
}
