//! 单共享外环边合面保真；孔、源ID和非共面负控均走原完整codec。
use super::*;
mod fixture;

#[test]
fn outer_separator_join_preserves_two_real_holes_unselected_ids_native_edges_and_exact_area() {
    let (before, edge) = fixture::source(0., true);
    let mut id = 0;
    let result = erase_body_edges(&before, &[&edge], Default::default(), &mut || {
        id += 1;
        alloc::format!("joined-{id}")
    })
    .unwrap();
    assert_eq!(id, 2, "只生成唯一合并Face/OuterLoop身份");
    assert_eq!(result.removed_edges, alloc::vec![edge.clone()]);
    assert_eq!(result.source.faces.len(), 1);
    assert_eq!(result.source.faces[0].inner_loops.len(), 2);
    assert_eq!(result.source.vertices, before.vertices);
    assert_eq!(result.source.shells[0].id, before.shells[0].id);
    for old in before.edges.iter().filter(|e| e.id != edge) {
        assert_eq!(
            result.source.edges.iter().find(|e| e.id == old.id),
            Some(old)
        );
    }
    for hole in before.loops.iter().filter(|ring| !ring.is_outer) {
        assert_eq!(
            result.source.loops.iter().find(|ring| ring.id == hole.id),
            Some(hole)
        );
    }
    let decoded = result.source.to_brep().unwrap();
    let area = crate::exact_face_area::measure_face_area(
        &decoded.topology,
        rcmg_topo::FaceId(0),
        Default::default(),
    )
    .unwrap();
    assert!((area - 1.5).abs() < 1e-10, "手算2x1矩形减两个0.5x0.5孔");
    assert_eq!(result.evolution.modified.len(), 4);
    assert_eq!(result.source.tolerance, before.tolerance);
    before.to_brep().unwrap();
}

#[test]
fn non_coplanar_hinged_edge_erase_invalidates_faces_preserves_all_other_lines_without_new_ids() {
    let (before, edge) = fixture::source(0.25, false);
    let snapshot = before.clone();
    let result = erase_body_edges(&before, &[&edge], Default::default(), &mut || {
        panic!("非共面删边不分配新ID")
    })
    .unwrap();
    assert!(result.source.faces.is_empty() && result.source.shells.is_empty());
    assert_eq!(result.source.edges.len(), before.edges.len() - 1);
    assert_eq!(
        result.source.roots.as_ref().unwrap().len(),
        result.source.edges.len()
    );
    result.source.to_brep().unwrap();
    assert_eq!(before, snapshot);
}
