//! typed复制路径与原生字段的独立损坏控制；产品真实Circle由原closed_pull强门覆盖。
use super::*;
use crate::append_brep;
use crate::exact_fragment_rebuild::CopiedBooleanElements;
use crate::exact_primitives::{ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions};
use rcmg_core::XYZ;
fn fixture() -> (BRepTopology, BRepAppendMap, RebuiltBooleanShells) {
    let source = ExactPrimitiveFactory::cuboid(
        ExactPrimitiveFrame::from_xy(
            XYZ::new(0., 0., 0.),
            XYZ::new(1., 0., 0.),
            XYZ::new(0., 1., 0.),
        )
        .unwrap(),
        [2., 3., 4.],
        ExactPrimitiveOptions::default(),
    )
    .unwrap();
    let mut topology = BRepTopology::new();
    topology.add_vertex(XYZ::new(100., 100., 100.));
    let appended = append_brep(&mut topology, &source);
    let copied = CopiedBooleanElements {
        vertices: appended.vertices.iter().map(|&id| (id, id)).collect(),
        edges: appended.edges.iter().map(|&id| (id, id)).collect(),
        loops: appended.loops.iter().map(|&id| (id, id)).collect(),
    };
    let face_map = appended.faces.iter().map(|&id| (id, id)).collect();
    let rebuilt = RebuiltBooleanShells {
        topology,
        shell_ids: Vec::new(),
        face_map,
        copied,
    };
    (source, appended, rebuilt)
}
#[test]
fn actual_copy_paths_keep_original_rows_and_order_without_slot_or_coordinate_matching() {
    let (source, append, rebuilt) = fixture();
    let p = proof::operand(&source, &append, &rebuilt);
    assert_eq!(p.vertices.len(), source.vertices.len());
    assert_eq!(p.edges.len(), source.edges.len());
    assert_eq!(p.loops.len(), source.loops.len());
    assert_eq!(p.vertices[0], (VertexId(0), VertexId(1)));
    let mut damaged = rebuilt.clone();
    // 恰同世界位置不能弥补缺失typed路径。
    damaged.copied.vertices.clear();
    let p = proof::operand(&source, &append, &damaged);
    assert!(p.vertices.is_empty() && p.edges.is_empty() && p.loops.is_empty());
}
#[test]
fn changed_native_trim_pcurve_order_or_vertex_bits_do_not_get_whole_copy_identity() {
    let (source, append, rebuilt) = fixture();
    let mut changed = rebuilt.clone();
    let point = &mut changed.topology.vertices[append.vertices[0].0].point;
    point.x = f32::from_bits(point.x.to_bits() ^ (1 << 31));
    assert!(
        !proof::operand(&source, &append, &changed)
            .vertices
            .iter()
            .any(|p| p.0 == VertexId(0))
    );
    let mut changed = rebuilt.clone();
    changed.topology.edges[append.edges[0].0].parameter_range.1 = 0.5;
    assert!(
        !proof::operand(&source, &append, &changed)
            .edges
            .iter()
            .any(|p| p.0 == EdgeId(0))
    );
    let mut changed = rebuilt.clone();
    let ring = append.loops[0];
    changed.topology.loops[ring.0].edges.rotate_left(1);
    assert!(
        !proof::operand(&source, &append, &changed)
            .loops
            .iter()
            .any(|p| p.0 == LoopId(0))
    );
    let mut changed = rebuilt.clone();
    let row = changed
        .topology
        .pcurves
        .iter_mut()
        .find(|p| p.loop_id == ring)
        .unwrap();
    row.parameter_range.0 = f32::MIN_POSITIVE;
    assert!(
        !proof::operand(&source, &append, &changed)
            .loops
            .iter()
            .any(|p| p.0 == LoopId(0))
    );
}
#[test]
fn ambiguous_welded_old_identities_are_not_arbitrarily_renamed() {
    let (source, append, mut rebuilt) = fixture();
    rebuilt.copied.vertices.push(rebuilt.copied.vertices[0]);
    assert!(
        !proof::operand(&source, &append, &rebuilt)
            .vertices
            .iter()
            .any(|p| p.0 == VertexId(0))
    );
}
#[test]
fn repeated_compaction_retires_changed_loop_but_keeps_unmodified_copy() {
    let map = ExactCompactionMap {
        vertices: vec![None, Some(VertexId(0))],
        edges: vec![Some(EdgeId(0))],
        loops: vec![Some(LoopId(0)), None],
        faces: vec![],
        shells: vec![],
        solids: vec![],
        pcurves: vec![],
    };
    let mut p = ExactBrepBooleanRetained {
        target_vertices: vec![(VertexId(7), VertexId(1))],
        target_edges: vec![(EdgeId(6), EdgeId(0))],
        target_loops: vec![(LoopId(4), LoopId(0)), (LoopId(5), LoopId(1))],
        ..Default::default()
    };
    p.compact(&map).unwrap();
    assert_eq!(p.target_loops, vec![(LoopId(4), LoopId(0))]);
    let second = ExactCompactionMap {
        vertices: vec![Some(VertexId(0))],
        ..map
    };
    p.compact(&second).unwrap();
    assert_eq!(p.target_vertices, vec![(VertexId(7), VertexId(0))]);
    assert_eq!(p.target_loops, vec![(LoopId(4), LoopId(0))]);
    p.target_edges.push((EdgeId(9), EdgeId(3)));
    assert!(p.compact(&second).is_err());
}
