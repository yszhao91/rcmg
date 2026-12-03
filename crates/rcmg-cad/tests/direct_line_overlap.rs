//! 同一公开Root/Face作者链：共线覆盖不是双份边，也不绕过材料/身份/Codec。
#![cfg(feature = "std")]
#[path = "direct_line_overlap/support.rs"]
mod support;
use support::*;

#[test]
fn partial_overlap_reuses_one_atom_without_changing_the_material_face() {
    for root in [false, true] {
        for reverse in [false, true] {
            let mut a = ids();
            let base = face([-1., -1.], [4., 1.], &[], &mut a);
            let old = changed(&base, [[0., 0.], [2., 0.]], root, &mut a).source;
            let parent = atoms(&old, &[[0., 2.]])[0].clone();
            let mut p = [[1., 0.], [3., 0.]];
            if reverse {
                p.reverse();
            }
            let edit = changed(&old, p, root, &mut a);
            check(&old, &edit.source, (8, 7, 1), 10.);
            atoms(&edit.source, &[[0., 1.], [1., 2.], [2., 3.]]);
            children(&edit, &parent, 2);
            retained_except(&old, &edit.source, &[&parent]);
            assert_eq!(
                edit.inserted_edges.len(),
                1,
                "只新增原覆盖外的[2,3]，共享child不冒新几何"
            );
            assert_eq!(edit.source.faces, old.faces);
            for e in &base.edges {
                assert_eq!(edit.source.edges.iter().find(|n| n.id == e.id), Some(e));
            }
            noop(&edit.source, p, root);
        }
    }
}

#[test]
fn reverse_containment_cuts_native_carrier_and_then_covers_multiple_old_atoms() {
    for root in [false, true] {
        let mut a = ids();
        let old = native_reversed_bottom(&mut a);
        let parent = atoms(&old, &[[0., 3.]])[0].clone();
        let first = changed(&old, [[2., 0.], [1., 0.]], root, &mut a);
        check(&old, &first.source, (6, 6, 1), 6.);
        let ordered = atoms(&first.source, &[[0., 1.], [1., 2.], [2., 3.]]);
        let lineage = children(&first, &parent, 3);
        retained_except(&old, &first.source, &[&parent]);
        assert!(
            first.inserted_edges.is_empty(),
            "纯切点Changed不能伪造pending新几何"
        );
        let mut ranges = lineage
            .iter()
            .map(|id| {
                first
                    .source
                    .edges
                    .iter()
                    .find(|e| &e.id == id)
                    .unwrap()
                    .parameter_range
            })
            .collect::<Vec<_>>();
        ranges.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let t1 = f32::from_bits(1076538027);
        let t2 = f32::from_bits(1079334229);
        assert_eq!(ranges, [[2., t1], [t1, t2], [t2, 4.]]);
        noop(&first.source, [[2., 0.], [1., 0.]], root);
        let second = changed(&first.source, [[2.5, 0.], [0.5, 0.]], root, &mut a);
        check(&first.source, &second.source, (8, 8, 1), 6.);
        atoms(
            &second.source,
            &[[0., 0.5], [0.5, 1.], [1., 2.], [2., 2.5], [2.5, 3.]],
        );
        children(&second, &ordered[0], 2);
        children(&second, &ordered[2], 2);
        retained_except(&first.source, &second.source, &[&ordered[0], &ordered[2]]);
        let middle = first
            .source
            .edges
            .iter()
            .find(|e| e.id == ordered[1])
            .unwrap();
        assert_eq!(
            second.source.edges.iter().find(|e| e.id == ordered[1]),
            Some(middle)
        );
        assert!(second.inserted_edges.is_empty());
        noop(&second.source, [[2.5, 0.], [0.5, 0.]], root);
    }
}

#[test]
fn boundary_overlap_keeps_one_face_until_the_true_outside_tail_closes_a_second() {
    for root in [false, true] {
        let mut a = ids();
        let old = face([0., 0.], [2., 2.], &[], &mut a);
        let parent = atoms(&old, &[[0., 2.]])[0].clone();
        let first = changed(&old, [[1., 0.], [3., 0.]], root, &mut a);
        check(&old, &first.source, (6, 6, 1), 4.);
        atoms(&first.source, &[[0., 1.], [1., 2.], [2., 3.]]);
        children(&first, &parent, 2);
        retained_except(&old, &first.source, &[&parent]);
        assert_eq!(first.inserted_edges.len(), 1);
        assert!(first.source.faces[0].inner_loops.is_empty());
        noop(&first.source, [[1., 0.], [3., 0.]], root);
        let tail = first.endpoint_vertices[1].clone();
        let second = changed(&first.source, [[3., 0.], [3., 1.]], root, &mut a);
        assert_eq!(second.endpoint_vertices[0], tail);
        check(&first.source, &second.source, (7, 7, 1), 4.);
        retained_except(&first.source, &second.source, &[]);
        let right = second
            .source
            .edges
            .iter()
            .find(|e| {
                let p = |id: &str| {
                    second
                        .source
                        .vertices
                        .iter()
                        .find(|v| v.id == id)
                        .unwrap()
                        .position
                };
                let a = p(&e.start_vertex);
                let b = p(&e.end_vertex);
                a[0] == 2. && b[0] == 2. && a[1].min(b[1]) == 0. && a[1].max(b[1]) == 2.
            })
            .unwrap()
            .id
            .clone();
        let last = changed(&second.source, [[3., 1.], [2., 1.]], root, &mut a);
        assert_eq!(last.endpoint_vertices[0], second.endpoint_vertices[1]);
        check(&second.source, &last.source, (8, 9, 2), 5.);
        retained_except(&second.source, &last.source, &[&right]);
        assert!(last.source.faces.iter().all(|f| f.inner_loops.is_empty()));
        let decoded = last.source.to_brep().unwrap();
        let mut shared = std::collections::BTreeMap::new();
        for l in &decoded.topology.loops {
            for u in &l.edges {
                *shared.entry(u.edge_id.0).or_insert(0) += 1;
            }
        }
        assert!(
            shared.values().any(|n| *n == 2),
            "新区域必须真共享旧右边子边，不是叠面"
        );
    }
}

#[test]
fn covered_hole_boundary_cut_preserves_void_and_has_no_pending_only_geometry() {
    for root in [false, true] {
        let mut a = ids();
        let holes = vec![vec![[1., 0.], [1., 2.], [2., 2.], [2., 0.]]];
        let old = face([-1., -1.], [4., 3.], &holes, &mut a);
        let parent = atoms(&old, &[[1., 2.]])[0].clone();
        let edit = changed(&old, [[1.25, 0.], [1.75, 0.]], root, &mut a);
        check(&old, &edit.source, (10, 10, 1), 18.);
        atoms(&edit.source, &[[1., 1.25], [1.25, 1.75], [1.75, 2.]]);
        children(&edit, &parent, 3);
        retained_except(&old, &edit.source, &[&parent]);
        assert!(edit.inserted_edges.is_empty());
        assert_eq!(edit.source.faces[0].inner_loops.len(), 1);
        noop(&edit.source, [[1.25, 0.], [1.75, 0.]], root);
    }
}
