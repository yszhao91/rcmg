//! 严格参数证书先后与真正外界拒绝；沿原patch fixture和唯一插入入口。
use super::*;

pub(super) fn verify() {
    let mut allocate = allocator();
    let (source, outer, _inner, _ring) = fixture(&mut allocate);
    let before = source.clone();
    // 原精确外环终点保持强正控；Plane扩展、跨面和域外散线本轮统一准入。
    let boundary = draw(&source, &outer, [0.5, 1.], [2., 1.], &mut allocate);
    assert_eq!(boundary.source.faces.len(), 3);
    boundary.source.to_brep().unwrap();
    // 原输入原样迁为工作Plane扩展正控；不是把点移回polygon内部骗过旧门。
    for (pair, faces, edges) in [
        ([[-0.5, 1.], [1., 1.]], 2, 3),
        ([[0.5, 1.], [2.5, 1.]], 3, 4),
        ([[-0.5, 1.], [1.5, 1.]], 3, 4),
    ] {
        let result = draw(&source, &outer, pair[0], pair[1], &mut allocate);
        result.source.to_brep().unwrap();
        assert_eq!(
            (result.source.faces.len(), result.inserted_edges.len()),
            (faces, edges)
        );
        scalar_close(
            result
                .source
                .faces
                .iter()
                .map(|f| area(&result.source, &f.id))
                .sum(),
            4.,
        );
        for v in &before.vertices {
            assert_eq!(
                result.source.vertices.iter().find(|new| new.id == v.id),
                Some(v)
            );
        }
        assert_eq!(source, before);
    }
    let budget = DirectBodyLineBudget {
        max_plane_edges: 8,
        ..Default::default()
    };
    assert!(matches!(
        insert_planar_face_line(
            &source,
            &outer,
            [0.5, 1.],
            [1.5, 1.],
            budget,
            &mut || panic!("建图预算先于ID")
        ),
        Err(DirectBodyLineError::Budget)
    ));
    assert_eq!(source, before);
}

#[test]
fn outer_boundary_cuts_preserve_native_two_to_four_ranges_and_existing_vertices() {
    let mut allocate = allocator();
    let plain = unit_face(&mut allocate);
    let ids = [plain.edges[1].id.as_str(), plain.edges[3].id.as_str()];
    let source = native_ranges(&plain, &ids);
    let face = source.faces[0].id.clone();
    let first = draw(&source, &face, [0., 0.5], [0.5, 0.5], &mut allocate);
    let left = first
        .evolution
        .modified
        .iter()
        .find(|m| m.source.id == ids[1])
        .unwrap();
    let ranges = left
        .results
        .iter()
        .map(|r| {
            first
                .source
                .edges
                .iter()
                .find(|e| e.id == r.id)
                .unwrap()
                .parameter_range
        })
        .collect::<Vec<_>>();
    assert_eq!(ranges, [[2., 3.], [3., 4.]]);
    let second = draw(&first.source, &face, [0.5, 0.5], [1., 0.5], &mut allocate);
    for vertex in &source.vertices {
        assert_eq!(
            second.source.vertices.iter().find(|v| v.id == vertex.id),
            Some(vertex)
        );
    }
    let right = second
        .evolution
        .modified
        .iter()
        .find(|m| m.source.id == ids[0])
        .unwrap();
    let ranges = right
        .results
        .iter()
        .map(|r| {
            second
                .source
                .edges
                .iter()
                .find(|e| e.id == r.id)
                .unwrap()
                .parameter_range
        })
        .collect::<Vec<_>>();
    assert_eq!(ranges, [[2., 3.], [3., 4.]]);
    second.source.to_brep().unwrap();
}
