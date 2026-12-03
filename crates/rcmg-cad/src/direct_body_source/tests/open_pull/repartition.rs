//! 原公开拉升后向回推：侧壁必须截短，不能保旧壁再加反向重叠片。
use super::*;
#[test]
fn inward_existing_open_cap_repartitions_walls_keeps_native_carriers_and_single_corner_identity() {
    let mut allocate = allocator();
    let original = partition(&mut allocate);
    let raised =
        pull_open_shell_face(&original.source, &original.primary_face, 1., &mut allocate).unwrap();
    let before = raised.source;
    let bytes = serde_json::to_vec(&before).unwrap();
    let old_cap = before
        .faces
        .iter()
        .find(|f| f.id == raised.primary_face)
        .unwrap();
    let old_loop = before
        .loops
        .iter()
        .find(|l| l.id == old_cap.outer_loop)
        .unwrap();
    let old_edges = old_loop
        .edges
        .iter()
        .map(|u| u.edge_id.clone())
        .collect::<alloc::collections::BTreeSet<_>>();
    let vertical = before
        .edges
        .iter()
        .filter(|e| e.line().unwrap().start[0] == 10. && e.line().unwrap().end[0] == 11.)
        .map(|e| (e.id.clone(), e.clone()))
        .collect::<BTreeMap<_, _>>();
    assert_eq!(vertical.len(), 4);
    let mut ids = 0usize;
    let mut allocate_next = || {
        ids += 1;
        allocate()
    };
    let changed =
        pull_open_shell_face(&before, &raised.primary_face, -0.25, &mut allocate_next).unwrap();
    assert!(ids > 0);
    assert_eq!(serde_json::to_vec(&before).unwrap(), bytes);
    assert_eq!(
        (
            changed.source.vertices.len(),
            changed.source.edges.len(),
            changed.source.faces.len()
        ),
        (
            before.vertices.len(),
            before.edges.len(),
            before.faces.len()
        )
    );
    near(area(&changed.source), 19.);
    near(boundary_length(&changed.source), 16.);
    open_disk(&changed.source);
    let next = &changed.source;
    let index = next.to_brep().unwrap().index;
    assert!(!index.contains_key(&raised.primary_face));
    assert!(!index.contains_key(&old_loop.id));
    assert!(old_edges.iter().all(|id| !index.contains_key(id)));
    assert_eq!(next.shells[0].id, before.shells[0].id);
    for old in &before.vertices {
        if let Some(at) = index.get(&old.id) {
            assert_eq!(next.vertices[at.index], *old);
        }
    }
    for old in &before.edges {
        if let Some(at) = index.get(&old.id) {
            assert_eq!(next.edges[at.index], *old);
        }
    }
    for old in &before.faces {
        if let Some(at) = index.get(&old.id) {
            assert_eq!(
                serde_json::to_vec(&next.faces[at.index]).unwrap(),
                serde_json::to_vec(old).unwrap()
            );
        }
    }
    for old in &before.loops {
        if let Some(at) = index.get(&old.id) {
            assert_eq!(
                serde_json::to_vec(&next.loops[at.index]).unwrap(),
                serde_json::to_vec(old).unwrap()
            );
        }
    }
    let cap = next
        .faces
        .iter()
        .find(|f| f.id == changed.primary_face)
        .unwrap();
    let old_topology = before.to_brep().unwrap().topology;
    let new_topology = next.to_brep().unwrap().topology;
    let old_normal = effective_normal(
        &old_topology,
        FaceId(before.to_brep().unwrap().index[&raised.primary_face].index),
    );
    let new_normal = effective_normal(&new_topology, FaceId(index[&changed.primary_face].index));
    assert!(old_normal[0] > 0. && new_normal[0] > 0.);
    assert!(
        old_normal
            .into_iter()
            .zip(new_normal)
            .map(|(a, b)| a * b)
            .sum::<f64>()
            > 0.
    );
    assert_cap_seams(&new_topology, FaceId(index[&changed.primary_face].index));
    let cap_loop = next.loops.iter().find(|l| l.id == cap.outer_loop).unwrap();
    let uses = edge_uses(next);
    assert_eq!(cap_loop.edges.len(), 4);
    assert!(cap_loop.edges.iter().all(|u| uses[&u.edge_id] == 2));
    for (id, old) in vertical {
        assert!(!index.contains_key(&id));
        let reference = DirectBodyElementRef {
            kind: DirectBodyElementKind::Edge,
            id,
        };
        let DirectBodyReferenceResolution::Replaced(target) = changed.evolution.resolve(&reference)
        else {
            panic!("截壁父边必须有唯一typed child");
        };
        let edge = &next.edges[index[&target.id].index];
        assert_eq!(
            edge.line().unwrap().start.map(f32::to_bits),
            old.line().unwrap().start.map(f32::to_bits)
        );
        assert_eq!(
            edge.line().unwrap().end.map(f32::to_bits),
            old.line().unwrap().end.map(f32::to_bits)
        );
        assert_eq!(
            edge.parameter_range.map(f32::to_bits),
            [0_f32, 0.75].map(f32::to_bits)
        );
    }
    let roundtrip: DirectBodySource =
        serde_json::from_slice(&serde_json::to_vec(next).unwrap()).unwrap();
    assert_eq!(
        serde_json::to_vec(&roundtrip).unwrap(),
        serde_json::to_vec(next).unwrap()
    );
    roundtrip.to_brep().unwrap();
}

#[test]
fn inward_strip_beyond_existing_wall_rejects_without_ids_or_source_changes() {
    let mut allocate = allocator();
    let original = partition(&mut allocate);
    let raised =
        pull_open_shell_face(&original.source, &original.primary_face, 1., &mut allocate).unwrap();
    let bytes = serde_json::to_vec(&raised.source).unwrap();
    let mut ids = 0;
    let error = pull_open_shell_face(&raised.source, &raised.primary_face, -2., &mut || {
        ids += 1;
        allocate()
    })
    .unwrap_err();
    assert!(
        matches!(error, DirectBodySourceError::OpenShellPullUnsupported(_)),
        "{error:?}"
    );
    assert_eq!(ids, 0);
    assert_eq!(serde_json::to_vec(&raised.source).unwrap(), bytes);
    raised.source.to_brep().unwrap();
}

// 单位Box的dyadic world外环向量独立oracle；不调用生产coverage/sense判定互证。
fn effective_normal(t: &rcmg_topo::BRepTopology, id: FaceId) -> [f64; 3] {
    use rcmg_topo::{EdgeOrientation, FaceOrientation};
    let f = &t.faces[id.0];
    let mut normal = [0_f64; 3];
    for u in &t.loops[f.outer_loop.0].edges {
        let e = &t.edges[u.edge_id.0];
        let mut v = [e.start_vertex, e.end_vertex];
        if u.orientation == EdgeOrientation::Reversed {
            v.reverse();
        }
        let p = t.vertices[v[0].0].point;
        let q = t.vertices[v[1].0].point;
        let a = [f64::from(p.x), f64::from(p.y), f64::from(p.z)];
        let b = [f64::from(q.x), f64::from(q.y), f64::from(q.z)];
        normal[0] += a[1] * b[2] - a[2] * b[1];
        normal[1] += a[2] * b[0] - a[0] * b[2];
        normal[2] += a[0] * b[1] - a[1] * b[0];
    }
    if f.orientation == FaceOrientation::Reversed {
        normal = normal.map(|v| -v);
    }
    normal
}
fn assert_cap_seams(t: &rcmg_topo::BRepTopology, cap: FaceId) {
    use rcmg_topo::{EdgeOrientation, FaceOrientation};
    let mut uses = BTreeMap::<rcmg_topo::EdgeId, Vec<bool>>::new();
    for f in &t.faces {
        for id in core::iter::once(f.outer_loop).chain(f.inner_loops.iter().copied()) {
            for u in &t.loops[id.0].edges {
                uses.entry(u.edge_id).or_default().push(
                    (u.orientation == EdgeOrientation::Forward)
                        != (f.orientation == FaceOrientation::Reversed),
                );
            }
        }
    }
    for u in &t.loops[t.faces[cap.0].outer_loop.0].edges {
        let sides = &uses[&u.edge_id];
        assert_eq!(sides.len(), 2);
        assert_ne!(sides[0], sides[1]);
    }
}
