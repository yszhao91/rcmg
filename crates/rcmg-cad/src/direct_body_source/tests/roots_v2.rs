//! 显式散边来源与旧版本原样读取，测试不代替产品显示/拾取验收。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, ExactTopologyEntity as Entity, LoopId};

fn line() -> BRepTopology {
    let mut body = BRepTopology::new();
    let a = body.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let b = body.add_vertex(XYZ::new(3.0, 0.0, 0.0));
    body.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: XYZ::new(-2.0, 0.0, 0.0),
            end: XYZ::new(-1.0, 0.0, 0.0),
        },
        (2.0, 5.0),
    );
    body
}

#[test]
fn explicit_edge_source_keeps_native_interval_and_has_no_fake_surface() {
    let source = DirectBodySource::from_brep_with_roots(
        &line(),
        1e-5,
        &[Entity::Edge(EdgeId(0))],
        &mut allocator(),
    )
    .unwrap();
    let decoded = source.to_brep().unwrap();
    assert_eq!(source.version, 2);
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len(),
            source.shells.len(),
            source.solids.len()
        ),
        (2, 1, 0, 0, 0)
    );
    assert_eq!(source.edges[0].parameter_range, [2.0, 5.0]);
    assert_eq!(decoded.topology.edges[0].parameter_range, (2.0, 5.0));
    assert_eq!(source.roots.as_ref().unwrap()[0].id, source.edges[0].id);
    assert!(decoded.surface_edit_scope().is_err());
}

#[test]
fn lone_vertex_closed_wire_and_explicit_empty_are_valid_but_open_loop_is_not() {
    let mut point = BRepTopology::new();
    let vertex = point.add_vertex(XYZ::new(1.0, 2.0, 3.0));
    let source = DirectBodySource::from_brep_with_roots(
        &point,
        1e-5,
        &[Entity::Vertex(vertex)],
        &mut allocator(),
    )
    .unwrap();
    assert_eq!(
        source.to_brep().unwrap().topology.vertices[0].point,
        XYZ::new(1.0, 2.0, 3.0)
    );
    let empty =
        DirectBodySource::from_brep_with_roots(&BRepTopology::new(), 1e-5, &[], &mut allocator())
            .unwrap();
    assert_eq!(empty.roots, Some(vec![]));
    assert!(empty.to_brep().unwrap().topology.vertices.is_empty());
    let mut legacy_empty = empty.clone();
    legacy_empty.version = 1;
    legacy_empty.roots = None;
    assert!(legacy_empty.to_brep().is_err());
    let source = face(&[], &mut allocator());
    let mut wire = source.to_brep().unwrap().topology;
    wire.faces.clear();
    wire.shells.clear();
    wire.pcurves.clear();
    let root = [Entity::Loop(LoopId(0))];
    let closed =
        DirectBodySource::from_brep_with_roots(&wire, 1e-5, &root, &mut allocator()).unwrap();
    assert!(closed.faces.is_empty());
    wire.loops[0].edges.pop();
    assert!(DirectBodySource::from_brep_with_roots(&wire, 1e-5, &root, &mut allocator()).is_err());
}

#[test]
fn v2_requires_all_explicit_roots_without_duplicates_wrong_kind_or_ancestor() {
    let valid = DirectBodySource::from_brep_with_roots(
        &line(),
        1e-5,
        &[Entity::Edge(EdgeId(0))],
        &mut allocator(),
    )
    .unwrap();
    let mut absent = valid.clone();
    absent.roots = None;
    let mut empty = valid.clone();
    empty.roots = Some(vec![]);
    let mut duplicate = valid.clone();
    duplicate
        .roots
        .as_mut()
        .unwrap()
        .push(valid.roots.as_ref().unwrap()[0].clone());
    let mut redundant = valid.clone();
    redundant
        .roots
        .as_mut()
        .unwrap()
        .push(DirectBodyElementRef {
            kind: DirectBodyElementKind::Vertex,
            id: valid.vertices[0].id.clone(),
        });
    let mut kind = valid.clone();
    kind.roots.as_mut().unwrap()[0].kind = DirectBodyElementKind::Face;
    for bad in [absent, empty, duplicate, redundant, kind] {
        assert!(bad.to_brep().is_err());
    }
}

#[test]
fn malformed_v1_orphan_is_not_rescued_by_inferred_roots() {
    let mut source = face(&[], &mut allocator());
    source.version = 1;
    source.roots = None;
    assert!(source.to_brep().is_ok());
    source.vertices.push(DirectBodyVertex {
        id: "unowned-v1".into(),
        position: [99.0, 0.0, 0.0],
        tolerance: 1e-5,
    });
    assert!(source.to_brep().is_err());
    assert!(source.upgraded_to_current().is_err());
    let mut v1_with_new_field = face(&[], &mut allocator());
    v1_with_new_field.version = 1;
    assert!(v1_with_new_field.to_brep().is_err());
}

#[cfg(feature = "std")]
#[test]
fn legacy_read_bytes_stay_identical_and_upgrade_is_only_an_explicit_candidate() {
    let mut old = face(&[], &mut allocator());
    old.version = 1;
    old.roots = None;
    let bytes = serde_json::to_vec(&old).unwrap();
    assert!(!String::from_utf8(bytes.clone()).unwrap().contains("roots"));
    let read: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(read.to_brep().unwrap().roots.len(), 1);
    assert_eq!(read.version, 1);
    assert_eq!(serde_json::to_vec(&read).unwrap(), bytes);
    let upgraded = read.upgraded_to_current().unwrap();
    assert_eq!(upgraded.version, 2);
    assert!(upgraded.roots.is_some());
    assert_eq!(upgraded.vertices, read.vertices);
    assert_eq!(upgraded.edges, read.edges);
    assert_eq!(upgraded.faces, read.faces);
    assert_eq!(upgraded.pcurves, read.pcurves);
    assert_eq!(serde_json::to_vec(&read).unwrap(), bytes);
}
