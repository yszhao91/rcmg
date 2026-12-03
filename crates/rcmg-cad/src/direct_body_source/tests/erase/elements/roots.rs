//! 容器与孤立根删除：保其它根共同使用的下级，不把已删除实体边界复活成散线。
use super::*;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, ExactTopologyEntity as E};
fn with_loose_root() -> (DirectBodySource, String) {
    let (base, _) = unit(&mut allocator());
    let mut d = base.to_brep().unwrap();
    let old = d.topology.vertices[0].id;
    let p = d.topology.vertices[0].point;
    let q = p + XYZ::new(3., 0., 0.);
    let next = d.topology.add_vertex(q);
    // 原生[2,4]沿同一carrier映回p/q；不是把trim重置为0..1。
    let edge = d.topology.add_edge(
        old,
        next,
        CurveGeometry::Line {
            start: p - (q - p),
            end: p - (q - p) * 0.5,
        },
        (2., 4.),
    );
    d.roots.push(E::Edge(edge));
    let mut n = 0;
    let source =
        DirectBodySource::from_brep_with_roots(&d.topology, base.tolerance, &d.roots, &mut || {
            n += 1;
            format!("container-fixture-{n}")
        })
        .unwrap();
    let edge_id = source.edges[edge.0].id.clone();
    (source, edge_id)
}
#[test]
fn shell_and_solid_delete_only_owned_closure_and_keep_shared_loose_root() {
    for kind in [Kind::Shell, Kind::Solid] {
        let (before, loose) = with_loose_root();
        assert_eq!(before.solids.len(), 1);
        let id = if kind == Kind::Shell {
            &before.shells[0].id
        } else {
            &before.solids[0].id
        };
        let edge = before.edges.iter().find(|e| e.id == loose).unwrap();
        let result = apply(
            &before,
            &[target(kind, id), target(Kind::Face, &before.faces[0].id)],
        );
        assert_eq!(
            (result.source.vertices.len(), result.source.edges.len()),
            (2, 1)
        );
        assert!(result.source.faces.is_empty());
        assert!(result.source.shells.is_empty());
        assert!(result.source.solids.is_empty());
        assert_eq!(&result.source.edges[0], edge);
        for v in &result.source.vertices {
            assert!(before.vertices.contains(v));
        }
        assert_eq!(
            result.source.roots.as_ref().unwrap(),
            &vec![target(Kind::Edge, &loose)]
        );
        assert!(result.evolution.deleted.contains(&target(kind, id)));
    }
}
#[test]
fn solid_delete_can_publish_valid_empty_source_without_resurrecting_lower_roots() {
    let (before, _) = unit(&mut allocator());
    let result = apply(&before, &[target(Kind::Solid, &before.solids[0].id)]);
    assert!(result.source.vertices.is_empty());
    assert!(result.source.edges.is_empty());
    assert!(result.source.loops.is_empty());
    assert!(result.source.faces.is_empty());
    assert!(result.source.shells.is_empty());
    assert!(result.source.solids.is_empty());
    assert!(result.source.roots.as_ref().unwrap().is_empty());
    assert!(result.evolution.generated.is_empty());
}
#[test]
fn isolated_vertex_and_root_loop_are_real_elements_and_duplicate_is_one_delete() {
    let mut t = BRepTopology::new();
    let isolated = t.add_vertex(XYZ::new(9., 8., 7.));
    let p = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]]
        .map(|p| t.add_vertex(XYZ::new(p[0], p[1], p[2])));
    let ring = t.add_loop(true);
    for i in 0..3 {
        let (a, b) = (p[i], p[(i + 1) % 3]);
        let e = t.add_edge(
            a,
            b,
            CurveGeometry::Line {
                start: t.vertices[a.0].point,
                end: t.vertices[b.0].point,
            },
            (0., 1.),
        );
        t.loops[ring.0]
            .edges
            .push(rcmg_topo::OrientedEdge::forward(e));
    }
    let mut n = 0;
    let before = DirectBodySource::from_brep_with_roots(
        &t,
        1e-5,
        &[E::Vertex(isolated), E::Loop(ring)],
        &mut || {
            n += 1;
            format!("root-fixture-{n}")
        },
    )
    .unwrap();
    let vertex = target(Kind::Vertex, &before.vertices[isolated.0].id);
    let loop_ref = target(Kind::Loop, &before.loops[ring.0].id);
    let result = apply(&before, &[vertex.clone(), loop_ref, vertex]);
    assert_eq!(
        (
            result.source.vertices.len(),
            result.source.edges.len(),
            result.source.loops.len()
        ),
        (3, 3, 0)
    );
    assert_eq!(result.source.edges, before.edges);
    assert_eq!(result.evolution.deleted.len(), 2);
}
