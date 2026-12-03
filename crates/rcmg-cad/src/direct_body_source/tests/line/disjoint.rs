//! 两有限线段确实不交：保独立新线和原身份，不以距离小于tol制造假交点。
use super::*;

#[test]
fn near_miss_preserves_two_disjoint_edges_without_false_intersection() {
    let mut allocate = allocator();
    let source = unit_face(&mut allocate);
    let face = source.faces[0].id.clone();
    // 保原输入：old横线，new在old末点右侧8ULP的竖线，不改成更远的容易夹具。
    let first = draw(&source, &face, [0.2, 0.5], [0.8, 0.5], &mut allocate);
    let near = f32::from_bits(0.8f32.to_bits() + 8);
    let old = first.source.clone();
    // Fraction：距old末端为2^-21；无限交点old参数40265351/40265319>1。
    assert_eq!(near.to_bits(), 1061997781);
    assert_eq!(f64::from(near) - f64::from(0.8f32), 2_f64.powi(-21));
    let next = draw(&old, &face, [near, 0.25], [near, 0.75], &mut allocate);
    assert_eq!(old, first.source, "新作者只能发布新Source，不能改原快照");
    assert_eq!(next.source.vertices.len(), old.vertices.len() + 2);
    assert_eq!(next.source.edges.len(), old.edges.len() + 1);
    for vertex in &old.vertices {
        let actual = next
            .source
            .vertices
            .iter()
            .find(|v| v.id == vertex.id)
            .unwrap();
        assert_eq!(actual, vertex);
        assert_eq!(
            actual.position.map(f32::to_bits),
            vertex.position.map(f32::to_bits)
        );
    }
    for edge in &old.edges {
        assert_eq!(
            next.source.edges.iter().find(|e| e.id == edge.id),
            Some(edge)
        );
    }
    assert!(
        next.evolution.modified.is_empty(),
        "不交不能切旧边或冒改旧实体"
    );
    assert!(next.evolution.deleted.is_empty());
    assert_eq!(next.source.faces, old.faces);
    assert_eq!(next.source.loops, old.loops);
    assert_eq!(next.source.pcurves, old.pcurves);
    assert_eq!(next.source.shells, old.shells);
    assert_eq!(next.source.solids, old.solids);
    assert!(
        !next
            .source
            .vertices
            .iter()
            .any(|v| v.position == [near, 0.5, 0.]),
        "不能造最短距垂足为假交点"
    );
    assert_eq!(next.inserted_edges.len(), 1);
    let added = next
        .source
        .edges
        .iter()
        .find(|e| e.id == next.inserted_edges[0])
        .unwrap();
    assert!(!old.edges.iter().any(|e| e.id == added.id));
    assert_eq!(added.parameter_range, [0., 1.]);
    assert_eq!(
        (&added.start_vertex, &added.end_vertex),
        (&next.endpoint_vertices[0], &next.endpoint_vertices[1])
    );
    for (id, y) in next.endpoint_vertices.iter().zip([0.25, 0.75]) {
        assert!(
            !old.vertices.iter().any(|v| &v.id == id),
            "不交不能借用旧Vertex Key"
        );
        let actual = next.source.vertices.iter().find(|v| &v.id == id).unwrap();
        assert_eq!(
            actual.position.map(f32::to_bits),
            [near, y, 0.].map(f32::to_bits)
        );
    }
    assert_ne!(next.endpoint_vertices[0], next.endpoint_vertices[1]);
    let support = added.line().unwrap();
    assert_eq!(support.start, [near, 0.25, 0.]);
    assert_eq!(support.end, [near, 0.75, 0.]);
    let roots = next.source.roots.as_ref().unwrap();
    assert!(old.roots.iter().flatten().all(|r| roots.contains(r)));
    assert!(roots.contains(&DirectBodyElementRef {
        kind: DirectBodyElementKind::Edge,
        id: added.id.clone()
    }));
    for old_end in &first.endpoint_vertices {
        assert_eq!(
            next.source
                .edges
                .iter()
                .filter(|e| &e.start_vertex == old_end || &e.end_vertex == old_end)
                .count(),
            1
        );
    }
    scalar_close(area(&next.source, &face), 1.);
    next.source.to_brep().unwrap();
    #[cfg(feature = "std")]
    {
        let bytes = serde_json::to_vec(&next.source).unwrap();
        let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(reopened, next.source);
        assert_eq!(serde_json::to_vec(&reopened).unwrap(), bytes);
        reopened.to_brep().unwrap();
        assert_eq!(
            serde_json::to_vec(&old).unwrap(),
            serde_json::to_vec(&first.source).unwrap()
        );
    }
}
