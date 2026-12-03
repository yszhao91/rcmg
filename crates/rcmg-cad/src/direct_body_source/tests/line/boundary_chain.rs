//! 原公开Line作者的边界两笔链；面积/邻接/原生裁剪值为独立手算oracle。
use super::*;
mod solid;

fn rectangle(allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0., 0., 2.],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [2., 0.], [2., 2.], [0., 2.]],
            holes: &[],
            tolerance: 1e-5,
        },
        allocate,
    )
    .unwrap()
}

fn old_vertices(before: &DirectBodySource, after: &DirectBodySource) {
    for vertex in &before.vertices {
        assert_eq!(
            after.vertices.iter().find(|v| v.id == vertex.id),
            Some(vertex)
        );
    }
}

#[test]
fn boundary_to_inside_then_opposite_boundary_keeps_old_chain_and_splits_original_face() {
    for reverse in [false, true] {
        let mut allocate = allocator();
        let before = rectangle(&mut allocate);
        let face = before.faces[0].id.clone();
        let mut points = [[0., 1.], [1., 1.], [2., 1.]];
        if reverse {
            points.reverse();
        }
        let first = draw(&before, &face, points[0], points[1], &mut allocate);
        assert_eq!(
            (
                first.source.vertices.len(),
                first.source.edges.len(),
                first.source.faces.len()
            ),
            (6, 6, 1)
        );
        assert_eq!(first.source.faces, before.faces);
        assert_eq!(first.inserted_edges.len(), 1);
        assert!(first.primary_face.is_none());
        old_vertices(&before, &first.source);
        let split = first
            .evolution
            .modified
            .iter()
            .find(|m| m.source.kind == DirectBodyElementKind::Edge)
            .unwrap();
        assert_eq!(split.results.len(), 2);
        let ranges = split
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
        assert_eq!(ranges, [[0., 0.5], [0.5, 1.]]);
        let chain = first
            .source
            .edges
            .iter()
            .find(|e| e.id == first.inserted_edges[0])
            .unwrap()
            .clone();
        first.source.to_brep().unwrap();
        first
            .source
            .check_planar_face_line_context(&face, Default::default())
            .unwrap();
        let second = draw(&first.source, &face, points[1], points[2], &mut allocate);
        assert_eq!(
            (
                second.source.vertices.len(),
                second.source.edges.len(),
                second.source.faces.len()
            ),
            (7, 8, 2)
        );
        assert_eq!(
            second.inserted_edges.len(),
            1,
            "回执不能混入上一笔及旧边切分产物"
        );
        assert_eq!(
            second.source.edges.iter().find(|e| e.id == chain.id),
            Some(&chain)
        );
        old_vertices(&first.source, &second.source);
        let faces = &second
            .evolution
            .modified
            .iter()
            .find(|m| m.source.kind == DirectBodyElementKind::Face)
            .unwrap()
            .results;
        assert_eq!(faces.len(), 2);
        for result in faces {
            scalar_close(area(&second.source, &result.id), 2.);
        }
        assert!(
            second
                .source
                .roots
                .as_ref()
                .unwrap()
                .iter()
                .all(|r| r.kind != DirectBodyElementKind::Edge)
        );
        for id in [&first.inserted_edges[0], &second.inserted_edges[0]] {
            assert_eq!(
                second
                    .source
                    .loops
                    .iter()
                    .flat_map(|l| &l.edges)
                    .filter(|e| &e.edge_id == id)
                    .count(),
                2
            );
        }
        second.source.to_brep().unwrap();
        #[cfg(feature = "std")]
        {
            let bytes = serde_json::to_vec(&second.source).unwrap();
            let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(reopened, second.source);
            reopened.to_brep().unwrap();
        }
    }
}

#[test]
fn original_outer_vertex_is_reused_and_three_segment_boundary_chain_is_not_rebuilt() {
    let mut allocate = allocator();
    let before = rectangle(&mut allocate);
    let face = before.faces[0].id.clone();
    let corner = before
        .vertices
        .iter()
        .find(|v| v.position == [0., 0., 2.])
        .unwrap();
    let mut source = before.clone();
    let mut lines = Vec::new();
    for pair in [
        [[0., 0.], [0.5, 0.5]],
        [[0.5, 0.5], [1.5, 0.5]],
        [[1.5, 0.5], [2., 0.]],
    ] {
        let edit = draw(&source, &face, pair[0], pair[1], &mut allocate);
        lines.extend(edit.inserted_edges);
        source = edit.source;
    }
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (6, 7, 2)
    );
    assert_eq!(
        source.vertices.iter().find(|v| v.id == corner.id),
        Some(corner)
    );
    assert_eq!(
        source
            .vertices
            .iter()
            .filter(|v| v.position == corner.position)
            .count(),
        1
    );
    for line in lines {
        assert_eq!(
            source
                .loops
                .iter()
                .flat_map(|l| &l.edges)
                .filter(|e| e.edge_id == line)
                .count(),
            2
        );
    }
    let mut areas = source
        .faces
        .iter()
        .map(|f| area(&source, &f.id))
        .collect::<Vec<_>>();
    areas.sort_by(f64::total_cmp);
    scalar_close(areas[0], 0.75);
    scalar_close(areas[1], 3.25);
    source.to_brep().unwrap();
}

mod qualification;
