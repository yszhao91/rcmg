//! 下一容量纵切公开红门；不提高默认预算，不用新私有API模拟提交。
#![cfg(feature = "std")]
#[path = "direct_line_locality/support.rs"]
mod support;
use support::*;

fn far_line_is_local(n: usize) {
    let mut a = ids();
    let old = source(&[], n, &mut a);
    let frozen = serde_json::to_vec(&old).unwrap();
    let budget = DirectBodyLineBudget::default();
    assert_eq!(budget.max_plane_edges, 64, "存储容量不能靠抬默认额度过门");
    let facts = old.planar_root_line_scope(xy(), budget).unwrap();
    assert_eq!((facts.edges.len(), facts.vertices.len()), (n, 2 * n));
    let p = [[-2., 0.], [-1., 0.]];
    let DirectBodyLineEditResult::Changed(edit) =
        insert_planar_root_line(&old, request(&old, p), budget, &mut a).unwrap()
    else {
        panic!("远分量不相关，本笔应真新增Line")
    };
    assert_eq!(serde_json::to_vec(&old).unwrap(), frozen);
    let s = &edit.source;
    s.to_brep().unwrap();
    assert_eq!(
        (s.vertices.len(), s.edges.len(), s.faces.len()),
        (2 * n + 4, n + 2, 0)
    );
    assert_eq!(edit.inserted_edges.len(), 1);
    retain_rows(&old, s);
    for root in old.roots.as_ref().unwrap() {
        assert!(s.roots.as_ref().unwrap().contains(root));
    }
    let bytes = serde_json::to_vec(s).unwrap();
    let readback: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(&readback).unwrap(), bytes);
    readback.to_brep().unwrap();
    for e in &edit.inserted_edges {
        assert!(s.edges.iter().any(|n| &n.id == e));
    }
    let read = s.planar_root_line_scope(xy(), budget).unwrap();
    assert_eq!((read.edges.len(), read.vertices.len()), (n + 1, 2 * n + 2));
    for q in [p, [p[1], p[0]]] {
        assert!(matches!(
            insert_planar_root_line(s, request(s, q), budget, &mut || panic!("NoOp不得申请ID"),)
                .unwrap(),
            DirectBodyLineEditResult::NoOp
        ));
    }
}
#[test]
fn sixty_four_stored_remote_edges_do_not_spend_local_insertion_budget() {
    far_line_is_local(64);
}
#[test]
fn one_thousand_native_edges_remain_readable_and_do_not_lose_native_rows() {
    far_line_is_local(1000);
}

#[test]
fn existing_explicit_face_hole_stays_void_when_local_stroke_misses_its_bounds() {
    for n in [0, 1000] {
        let mut a = ids();
        let old = existing_hole(n, &mut a);
        assert_eq!(total_area(&old), 3.75);
        let frozen = serde_json::to_vec(&old).unwrap();
        let cut = old
            .edges
            .iter()
            .filter(|e| {
                let p = [&e.start_vertex, &e.end_vertex]
                    .map(|id| old.vertices.iter().find(|v| &v.id == id).unwrap().position);
                p[0][2] == 0. && p[0][0] == p[1][0] && (p[0][0] == 0. || p[0][0] == 2.)
            })
            .map(|e| e.id.clone())
            .collect::<Vec<_>>();
        assert_eq!(cut.len(), 2);
        let DirectBodyLineEditResult::Changed(edit) = insert_planar_face_line(
            &old,
            &old.faces[0].id,
            [0., 0.25],
            [2., 0.25],
            Default::default(),
            &mut a,
        )
        .unwrap() else {
            panic!("Face内部切线必须Changed")
        };
        assert_eq!(serde_json::to_vec(&old).unwrap(), frozen);
        assert_eq!(edit.source.faces.len(), 2);
        assert_eq!(total_area(&edit.source), 3.75);
        assert_eq!(
            edit.source
                .faces
                .iter()
                .map(|f| f.inner_loops.len())
                .sum::<usize>(),
            1
        );
        for id in &cut {
            assert!(edit.source.edges.iter().all(|e| &e.id != id));
        }
        retain_except(&old, &edit.source, &cut);
    }
}
#[test]
fn a_new_nested_cycle_partitions_material_into_two_faces_instead_of_making_a_hole() {
    let local = [
        [[0., 0.], [2., 0.]],
        [[2., 0.], [2., 2.]],
        [[2., 2.], [0., 2.]],
    ];
    for n in [0, 1000] {
        let mut a = ids();
        let old = source(&local, n, &mut a);
        let mut s = draw(&old, [[0., 2.], [0., 0.]], &mut a);
        assert_eq!((s.faces.len(), total_area(&s)), (1, 4.));
        retain_rows(&old, &s);
        let outer = s.clone();
        let ring = [[0.75, 0.75], [1.25, 0.75], [1.25, 1.25], [0.75, 1.25]];
        for i in 0..4 {
            s = draw(&s, [ring[i], ring[(i + 1) % 4]], &mut a);
        }
        assert_eq!((s.faces.len(), total_area(&s)), (2, 4.));
        assert_eq!(
            s.faces.iter().map(|f| f.inner_loops.len()).sum::<usize>(),
            1
        );
        retain_rows(&outer, &s);
        let facts = s.planar_root_line_scope(xy(), Default::default()).unwrap();
        assert_eq!(facts.edges.len(), n + 8);
    }
}

#[test]
fn closing_outer_cycle_discovers_an_existing_material_island_outside_the_last_stroke_bounds() {
    for n in [0, 1000] {
        let mut a = ids();
        let old = existing_island(n, &mut a);
        assert_eq!((old.faces.len(), total_area(&old)), (1, 0.25));
        let island = old.faces[0].clone();
        let next = draw(&old, [[0., 2.], [0., 0.]], &mut a);
        assert_eq!((next.faces.len(), total_area(&next)), (2, 4.));
        assert_eq!(next.faces.iter().find(|f| f.id == island.id), Some(&island));
        retain_rows(&old, &next);
        assert_eq!(
            next.faces
                .iter()
                .map(|f| f.inner_loops.len())
                .sum::<usize>(),
            1
        );
    }
}

#[test]
fn exact_whole_edge_noop_still_precedes_far_old_overlap_qualification() {
    let mut a = ids();
    let old = source(&[[[0., 0.], [2., 0.]], [[1., 0.], [3., 0.]]], 0, &mut a);
    old.to_brep().unwrap();
    let frozen = serde_json::to_vec(&old).unwrap();
    for p in [[[0., 0.], [2., 0.]], [[2., 0.], [0., 0.]]] {
        assert!(matches!(
            insert_planar_root_line(&old, request(&old, p), Default::default(), &mut || panic!(
                "精确重复应先NoOp，不能消耗ID"
            ))
            .unwrap(),
            DirectBodyLineEditResult::NoOp
        ));
    }
    assert!(matches!(
        insert_planar_root_line(
            &old,
            request(&old, [[-2., 0.], [-1., 0.]]),
            Default::default(),
            &mut || panic!("全旧Overlap拒绝不得消耗ID")
        ),
        Err(DirectBodyLineError::UnsupportedIntersection)
    ));
    assert_eq!(serde_json::to_vec(&old).unwrap(), frozen);
}

#[test]
fn implicit_old_cross_is_materialized_in_its_real_component_even_for_a_far_stroke() {
    let mut a = ids();
    let old = source(&[[[0., 0.], [2., 0.]], [[1., -1.], [1., 1.]]], 0, &mut a);
    old.to_brep().unwrap();
    let frozen = serde_json::to_vec(&old).unwrap();
    let cut = old.edges[..2]
        .iter()
        .map(|e| e.id.clone())
        .collect::<Vec<_>>();
    let DirectBodyLineEditResult::Changed(edit) = insert_planar_root_line(
        &old,
        request(&old, [[-2., 0.], [-1., 0.]]),
        Default::default(),
        &mut a,
    )
    .unwrap() else {
        panic!("不能漏掉原全Plane路径需materialize的旧X切点");
    };
    assert_eq!(
        (
            edit.source.vertices.len(),
            edit.source.edges.len(),
            edit.source.faces.len()
        ),
        (old.vertices.len() + 3, old.edges.len() + 3, 0)
    );
    assert_eq!(edit.inserted_edges.len(), 1);
    assert!(
        cut.iter()
            .all(|id| edit.source.edges.iter().all(|edge| &edge.id != id))
    );
    retain_except(&old, &edit.source, &cut);
    edit.source.to_brep().unwrap();
    assert_eq!(serde_json::to_vec(&old).unwrap(), frozen);
}
