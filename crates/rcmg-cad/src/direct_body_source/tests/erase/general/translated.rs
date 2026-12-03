//! 原codec真实平移作者及未触几何保真；面积和身份期望独立于待测计划。
use super::*;

#[test]
fn admitted_large_uv_translated_adjacent_faces_erase_without_changing_tolerance_or_source_coordinates()
 {
    for offset in [1048576., -1048576.] {
        let mut before = fixture::grid(2, 1, None);
        for v in &mut before.vertices {
            v.position[0] += offset;
            v.position[1] += offset;
        }
        for e in &mut before.edges {
            let line = e.line_mut().unwrap();
            for axis in 0..2 {
                line.start[axis] += offset;
                line.end[axis] += offset;
            }
        }
        for p in &mut before.pcurves {
            let DirectBodyPCurveGeometry::Line { origin, .. } = &mut p.geometry else {
                panic!()
            };
            origin[0] += offset;
            origin[1] += offset;
        }
        before.to_brep().unwrap();
        let selected = fixture::incidences(&before)
            .into_iter()
            .find(|(_, f)| f.len() == 2)
            .unwrap()
            .0;
        let result =
            erase_body_edges(&before, &[&selected], Default::default(), &mut allocator()).unwrap();
        assert_eq!(result.source.faces.len(), 1);
        assert_eq!(result.source.vertices, before.vertices);
        assert_eq!(result.source.tolerance, before.tolerance);
        assert!((fixture::total_area(&result.source) - 2.).abs() < 1e-10);
        fixture::roundtrip(&result.source);
    }
}

#[test]
fn unrelated_open_declared_but_geometrically_closed_shell_is_not_normalized_when_erasing_loose_line()
 {
    let mut allocate = allocator();
    let (solid, _) = unit(&mut allocate);
    let mut t = solid.to_brep().unwrap().topology;
    t.solids.clear();
    t.shells[0].closed = false;
    let a = t.add_vertex(rcmg_core::XYZ::new(10., 10., 10.));
    let b = t.add_vertex(rcmg_core::XYZ::new(11., 10., 10.));
    let edge = t.add_edge(
        a,
        b,
        rcmg_topo::CurveGeometry::Line {
            start: t.vertices[a.0].point,
            end: t.vertices[b.0].point,
        },
        (0., 1.),
    );
    let source = DirectBodySource::from_brep_with_roots(
        &t,
        1e-5,
        &[
            rcmg_topo::ExactTopologyEntity::Shell(rcmg_topo::ShellId(0)),
            rcmg_topo::ExactTopologyEntity::Edge(edge),
        ],
        &mut allocate,
    )
    .unwrap();
    let id = &source.edges[edge.0].id;
    let result = erase_body_edges(&source, &[id], Default::default(), &mut || {
        panic!("不改未触壳身份")
    })
    .unwrap();
    assert_eq!(result.source.shells, source.shells);
    assert_eq!(result.source.faces, source.faces);
    assert_eq!(result.source.loops, source.loops);
    fixture::roundtrip(&result.source);
}

#[test]
fn existing_trial_prefix_ids_remain_real_roots_and_cannot_collide_with_temporary_naming() {
    let mut before = fixture::grid(2, 1, None);
    for i in 0..64 {
        let id = alloc::format!("__erase_trial_{i}");
        before.vertices.push(DirectBodyVertex {
            id: id.clone(),
            position: [1000. + i as f32, 0., 0.],
            tolerance: 1e-5,
        });
        before.roots.as_mut().unwrap().push(DirectBodyElementRef {
            kind: DirectBodyElementKind::Vertex,
            id,
        });
    }
    before.to_brep().unwrap();
    let selected = fixture::incidences(&before)
        .into_iter()
        .find(|(_, u)| u.len() == 2)
        .unwrap()
        .0;
    let result =
        erase_body_edges(&before, &[&selected], Default::default(), &mut allocator()).unwrap();
    assert_eq!(result.source.faces.len(), 1);
    assert_eq!(result.source.vertices, before.vertices);
    assert_eq!(
        result
            .source
            .roots
            .as_ref()
            .unwrap()
            .iter()
            .filter(|r| r.kind == DirectBodyElementKind::Vertex)
            .count(),
        64
    );
    fixture::roundtrip(&result.source);
}
