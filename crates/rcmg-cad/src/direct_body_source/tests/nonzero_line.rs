//! 维度准入使用精确非零，不以面面积容差代替一维边合同。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, ExactTopologyEntity as Entity};

fn line(a: [f32; 3], b: [f32; 3]) -> BRepTopology {
    let xyz = |p: [f32; 3]| XYZ::new(p[0], p[1], p[2]);
    let mut body = BRepTopology::new();
    let first = body.add_vertex(xyz(a));
    let last = body.add_vertex(xyz(b));
    body.add_edge(
        first,
        last,
        CurveGeometry::Line {
            start: xyz(a),
            end: xyz(b),
        },
        (0.0, 1.0),
    );
    body
}
fn encode(body: &BRepTopology) -> Result<DirectBodySource, DirectBodySourceError> {
    DirectBodySource::from_brep_with_roots(body, 1e-5, &[Entity::Edge(EdgeId(0))], &mut allocator())
}

#[test]
fn zero_support_and_same_vertex_or_equal_vertex_coordinates_are_not_edges() {
    let zero = line([0.0; 3], [-0.0; 3]);
    assert!(encode(&zero).is_err());
    let mut same_id = zero.clone();
    same_id.vertices.pop();
    same_id.edges[0].end_vertex = same_id.edges[0].start_vertex;
    assert!(encode(&same_id).is_err());
    let mut false_endpoints = line([0.0; 3], [1e-7, 0.0, 0.0]);
    false_endpoints.vertices[1].point = false_endpoints.vertices[0].point;
    assert!(encode(&false_endpoints).is_err());
}

#[test]
fn exact_nonzero_short_lines_keep_all_three_dimensions_without_fake_faces() {
    for end in [[1e-30, 0.0, 0.0], [0.0, -1e-30, 0.0], [0.0, 0.0, 1e-30]] {
        let source = encode(&line([0.0; 3], end)).unwrap();
        let decoded = source.to_brep().unwrap();
        assert_eq!(
            decoded.topology.vertices[1].point,
            XYZ::new(end[0], end[1], end[2])
        );
        assert_eq!(
            (source.edges.len(), source.faces.len(), source.solids.len()),
            (1, 0, 0)
        );
    }
}

#[test]
fn z_line_preserves_nonunit_native_parameter_range_and_stable_identity_on_reopen() {
    let mut body = line([0.0; 3], [0.0, 0.0, 3.0]);
    body.edges[0].curve = CurveGeometry::Line {
        start: XYZ::new(0.0, 0.0, -2.0),
        end: XYZ::new(0.0, 0.0, -1.0),
    };
    body.edges[0].parameter_range = (2.0, 5.0);
    let source = encode(&body).unwrap();
    let decoded = source.to_brep().unwrap();
    assert_eq!(decoded.topology.edges[0].parameter_range, (2.0, 5.0));
    assert_eq!(source.edges[0].parameter_range, [2.0, 5.0]);
    assert_eq!(source.roots.as_ref().unwrap()[0].id, source.edges[0].id);
    #[cfg(feature = "std")]
    {
        let bytes = serde_json::to_vec(&source).unwrap();
        let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(source, reopened);
        assert!(reopened.to_brep().is_ok());
    }
}

#[test]
fn zero_or_nonfinite_line_cannot_enter_through_version_two_decode() {
    let source = encode(&line([0.0; 3], [0.0, 0.0, 1.0])).unwrap();
    let mut zero = source.clone();
    zero.vertices[1].position = [0.0; 3];
    zero.edges[0].line_mut().unwrap().end = [0.0; 3];
    assert!(zero.to_brep().is_err());
    let mut same = source.clone();
    same.edges[0].end_vertex = same.edges[0].start_vertex.clone();
    same.vertices.pop();
    assert!(same.to_brep().is_err());
    let mut collapsed = source.clone();
    collapsed.edges[0].line_mut().unwrap().start = [1e20, 0.0, 0.0];
    collapsed.edges[0].line_mut().unwrap().end = [1.000001e20, 0.0, 0.0];
    collapsed.edges[0].parameter_range = [0.0, 1e-30];
    collapsed.vertices[0].position = collapsed.edges[0].line_mut().unwrap().start;
    collapsed.vertices[1].position = collapsed.edges[0].line_mut().unwrap().start;
    assert!(collapsed.to_brep().is_err());
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let mut bad = source.clone();
        bad.edges[0].line_mut().unwrap().end[2] = value;
        assert!(bad.to_brep().is_err());
    }
}
