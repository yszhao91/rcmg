//! 任意删线主合同：整数面域、真实原生边、稳定身份和非共面失效。
use super::*;
mod curves;
mod fixture;
mod translated;
use alloc::collections::BTreeSet;

#[test]
fn one_sided_boundary_invalidates_face_and_shell_but_keeps_every_unselected_open_edge() {
    let before = fixture::grid(1, 1, None);
    let selected = &before.edges[0].id;
    let result = erase_body_edges(&before, &[selected], Default::default(), &mut || {
        panic!("仅失效不造ID")
    })
    .unwrap();
    assert!(
        result.source.faces.is_empty()
            && result.source.loops.is_empty()
            && result.source.shells.is_empty()
    );
    assert!(result.source.solids.is_empty() && result.source.pcurves.is_empty());
    assert_eq!(result.source.edges.len(), 3);
    assert!(result.primary_faces.is_empty() && result.primary_face.is_none());
    for e in before.edges.iter().filter(|e| &e.id != selected) {
        assert_eq!(result.source.edges.iter().find(|x| x.id == e.id), Some(e));
    }
    assert_eq!(result.source.roots.as_ref().unwrap().len(), 3);
    fixture::roundtrip(&result.source);
}

#[test]
fn non_coplanar_solid_edge_delete_retires_only_two_faces_and_preserves_other_native_geometry() {
    let mut allocate = allocator();
    let (before, _) = unit(&mut allocate);
    let edge = &before.edges[0].id;
    let incident = fixture::incidences(&before)[edge].clone();
    assert_eq!(incident.len(), 2);
    let result = erase_body_edges(&before, &[edge], Default::default(), &mut || {
        panic!("非共面开壳不造ID")
    })
    .unwrap();
    assert!(result.source.solids.is_empty());
    assert_eq!(result.source.shells.len(), 1);
    assert!(!result.source.shells[0].closed);
    assert_eq!(result.source.shells[0].id, before.shells[0].id);
    assert_eq!(result.source.faces.len(), before.faces.len() - 2);
    for (i, f) in before
        .faces
        .iter()
        .enumerate()
        .filter(|(i, _)| !incident.contains(i))
    {
        assert_eq!(
            result.source.faces.iter().find(|v| v.id == f.id),
            Some(f),
            "未选面{i}保持身份/环"
        );
    }
    for e in before.edges.iter().filter(|e| &e.id != edge) {
        assert_eq!(result.source.edges.iter().find(|v| v.id == e.id), Some(e));
    }
    fixture::roundtrip(&result.source);
}

#[test]
fn split_shared_separator_deleting_only_one_segment_merges_face_and_keeps_other_as_open_root() {
    let base = fixture::grid(2, 1, None);
    let common = fixture::incidences(&base)
        .into_iter()
        .find(|(_, u)| u.len() == 2)
        .unwrap()
        .0;
    let d = base.to_brep().unwrap();
    let mut t = d.topology;
    let e = rcmg_topo::EdgeId(d.index[&common].index);
    let middle = (t.vertices[t.edges[e.0].start_vertex.0].point
        + t.vertices[t.edges[e.0].end_vertex.0].point)
        * 0.5;
    let split = rcmg_topo::split_brep_edge(
        &mut t,
        e,
        &[rcmg_topo::EdgeSplitPoint {
            parameter: 0.5,
            point: middle,
        }],
        1e-5,
    )
    .unwrap();
    let before = fixture::encode(&t);
    let (erase, keep) = (
        &before.edges[split.edges[0].0].id,
        &before.edges[split.edges[1].0],
    );
    let result = erase_body_edges(&before, &[erase], Default::default(), &mut allocator()).unwrap();
    assert_eq!(result.source.faces.len(), 1);
    assert_eq!(result.primary_faces.len(), 1);
    assert_eq!(
        result.source.edges.iter().find(|e| e.id == keep.id),
        Some(keep)
    );
    assert!(
        result
            .source
            .roots
            .as_ref()
            .unwrap()
            .iter()
            .any(|r| r.kind == DirectBodyElementKind::Edge && r.id == keep.id)
    );
    assert!((fixture::total_area(&result.source) - 2.).abs() < 1e-10);
    fixture::roundtrip(&result.source);
}

#[test]
fn central_closed_region_is_not_swallowed_when_outer_domain_keeps_an_attached_open_separator() {
    let before = fixture::grid(3, 3, None);
    let central = before.faces[4].clone();
    let central_loop = before
        .loops
        .iter()
        .find(|l| l.id == central.outer_loop)
        .unwrap()
        .clone();
    let candidates = fixture::incidences(&before)
        .into_iter()
        .filter(|(_, uses)| uses.len() == 2 && !uses.contains(&4))
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 8, "外侧八面邻接是独立环形oracle");
    let selected = candidates[..7]
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>();
    let result =
        erase_body_edges(&before, &selected, Default::default(), &mut allocator()).unwrap();
    assert_eq!(result.source.faces.len(), 2);
    assert_eq!(
        result.source.faces.iter().find(|f| f.id == central.id),
        Some(&central)
    );
    assert_eq!(
        result.source.loops.iter().find(|l| l.id == central_loop.id),
        Some(&central_loop)
    );
    let merged = result
        .source
        .faces
        .iter()
        .find(|f| f.id != central.id)
        .unwrap();
    assert_eq!(merged.inner_loops.len(), 1);
    assert!(
        result
            .source
            .roots
            .as_ref()
            .unwrap()
            .iter()
            .any(|r| r.kind == DirectBodyElementKind::Edge && r.id == candidates[7])
    );
    assert!((fixture::total_area(&result.source) - 9.).abs() < 1e-10);
    fixture::roundtrip(&result.source);
}

#[test]
fn complete_outer_merge_preserves_real_hole_and_never_fills_preexisting_void() {
    let before = fixture::grid(3, 3, Some((1, 1)));
    let selected = fixture::incidences(&before)
        .into_iter()
        .filter(|(_, u)| u.len() == 2)
        .map(|(id, _)| id)
        .collect::<Vec<_>>();
    let refs = selected.iter().map(String::as_str).collect::<Vec<_>>();
    let result = erase_body_edges(&before, &refs, Default::default(), &mut allocator()).unwrap();
    assert_eq!(result.source.faces.len(), 1);
    assert_eq!(result.source.faces[0].inner_loops.len(), 1);
    assert!((fixture::total_area(&result.source) - 8.).abs() < 1e-10);
    fixture::roundtrip(&result.source);
}

#[test]
fn batch_disjoint_face_domains_return_all_primary_faces_and_preserve_the_unselected_divider() {
    let before = fixture::grid(4, 1, None);
    let uses = fixture::incidences(&before);
    let selected = uses
        .iter()
        .filter(|(_, f)| f.as_slice() == [0, 1] || f.as_slice() == [2, 3])
        .map(|(id, _)| id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 2);
    let remaining = uses.iter().find(|(_, f)| f.as_slice() == [1, 2]).unwrap().0;
    let result =
        erase_body_edges(&before, &selected, Default::default(), &mut allocator()).unwrap();
    assert_eq!(result.primary_faces.len(), 2);
    assert!(result.primary_face.is_none());
    assert_eq!(result.source.faces.len(), 2);
    assert!(result.source.edges.iter().any(|e| &e.id == remaining));
    assert!((fixture::total_area(&result.source) - 4.).abs() < 1e-10);
    let retained = before
        .edges
        .iter()
        .filter(|e| !selected.contains(&e.id.as_str()))
        .map(|e| &e.id)
        .collect::<BTreeSet<_>>();
    assert_eq!(
        result
            .source
            .edges
            .iter()
            .map(|e| &e.id)
            .collect::<BTreeSet<_>>(),
        retained
    );
    fixture::roundtrip(&result.source);
}

#[test]
fn boundary_removal_splits_disconnected_shell_components_without_deleting_unselected_open_line() {
    let before = fixture::grid(3, 1, None);
    let uses = fixture::incidences(&before);
    let selected = uses
        .iter()
        .find(|(id, f)| {
            f.as_slice() == [1] && {
                let e = before.edges.iter().find(|e| &e.id == *id).unwrap();
                let a = before
                    .vertices
                    .iter()
                    .find(|v| v.id == e.start_vertex)
                    .unwrap();
                let b = before
                    .vertices
                    .iter()
                    .find(|v| v.id == e.end_vertex)
                    .unwrap();
                a.position[1] == 1. && b.position[1] == 1.
            }
        })
        .unwrap()
        .0;
    let result =
        erase_body_edges(&before, &[selected], Default::default(), &mut allocator()).unwrap();
    assert_eq!(result.source.faces.len(), 2);
    assert_eq!(result.source.shells.len(), 2);
    assert!(
        result
            .source
            .shells
            .iter()
            .all(|s| !s.closed && s.faces.len() == 1)
    );
    assert_eq!(result.source.edges.len(), before.edges.len() - 1);
    assert_eq!(result.source.roots.as_ref().unwrap().len(), 3);
    assert!(
        result
            .evolution
            .modified
            .iter()
            .any(|m| m.source.kind == DirectBodyElementKind::Shell && m.results.len() == 2)
    );
    assert!((fixture::total_area(&result.source) - 2.).abs() < 1e-10);
    fixture::roundtrip(&result.source);
}
