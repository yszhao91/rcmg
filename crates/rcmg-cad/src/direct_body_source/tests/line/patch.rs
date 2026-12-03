//! 既有共面分区交互：手算交点/面积/参数，与稳定作者身份及原codec交叉验证。
use super::*;
mod boundary;
const RING: [[f32; 2]; 4] = [[0.75, 0.75], [1.25, 0.75], [1.25, 1.25], [0.75, 1.25]];

fn fixture(
    allocate: &mut impl FnMut() -> String,
) -> (DirectBodySource, String, String, Vec<String>) {
    let mut source = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [2., 0.], [2., 2.], [0., 2.]],
            holes: &[],
            tolerance: 1e-5,
        },
        allocate,
    )
    .unwrap();
    let face = source.faces[0].id.clone();
    let mut drawn = Vec::new();
    let mut outer = String::new();
    let mut inner = String::new();
    for at in 0..4 {
        let change = draw(&source, &face, RING[at], RING[(at + 1) % 4], allocate);
        drawn.extend(change.inserted_edges);
        if let Some(cap) = change.primary_face {
            inner = cap;
            outer = change
                .evolution
                .modified
                .iter()
                .find(|m| m.source.id == face)
                .unwrap()
                .results
                .iter()
                .find(|r| r.id != inner)
                .unwrap()
                .id
                .clone();
        }
        source = change.source;
    }
    (source, outer, inner, drawn)
}

fn cross(reverse: bool, native: bool) {
    let mut allocate = allocator();
    let (mut before, outer, inner, ring) = fixture(&mut allocate);
    if native {
        before = native_ranges(&before, &[&ring[1], &ring[3]]);
    }
    let frozen = before.clone();
    let mut pair = [[0.5, 1.], [1.5, 1.]];
    if reverse {
        pair.reverse();
    }
    let result = draw(&before, &outer, pair[0], pair[1], &mut allocate);
    assert_eq!(before, frozen);
    assert_eq!(result.inserted_edges.len(), 3);
    assert!(result.primary_face.is_none(), "两新面没有唯一primary face");
    assert_eq!(result.source.faces.len(), 3);
    assert_eq!(result.source.roots.as_ref().unwrap().len(), 3);
    scalar_close(area(&result.source, &outer), 3.75);
    assert_eq!(
        result
            .source
            .faces
            .iter()
            .filter(|face| face.id == outer)
            .count(),
        1
    );
    let changed = result
        .evolution
        .modified
        .iter()
        .find(|m| m.source.id == inner)
        .unwrap();
    assert_eq!(changed.source.kind, DirectBodyElementKind::Face);
    assert_eq!(changed.results.len(), 2);
    for child in &changed.results {
        scalar_close(area(&result.source, &child.id), 0.125);
    }
    for id in [&ring[0], &ring[2]] {
        assert_eq!(
            result.source.edges.iter().find(|e| &e.id == id),
            before.edges.iter().find(|e| &e.id == id)
        );
    }
    for id in [&ring[1], &ring[3]] {
        assert!(result.source.edges.iter().all(|e| &e.id != id));
        let mapping = result
            .evolution
            .modified
            .iter()
            .find(|m| &m.source.id == id)
            .unwrap();
        let expected = if native {
            [[2., 3.], [3., 4.]]
        } else {
            [[0., 0.5], [0.5, 1.]]
        };
        let actual = mapping
            .results
            .iter()
            .map(|r| {
                result
                    .source
                    .edges
                    .iter()
                    .find(|e| e.id == r.id)
                    .unwrap()
                    .parameter_range
            })
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
    }
    let ranges = result
        .inserted_edges
        .iter()
        .map(|id| {
            result
                .source
                .edges
                .iter()
                .find(|e| &e.id == id)
                .unwrap()
                .parameter_range
        })
        .collect::<Vec<_>>();
    assert_eq!(ranges, [[0., 0.25], [0.25, 0.75], [0.75, 1.]]);
    for x in [0.75, 1.25] {
        let vertices = result
            .source
            .vertices
            .iter()
            .filter(|v| v.position == [x, 1., 0.])
            .collect::<Vec<_>>();
        assert_eq!(vertices.len(), 1);
        let id = &vertices[0].id;
        assert_eq!(
            result
                .source
                .edges
                .iter()
                .filter(|e| &e.start_vertex == id || &e.end_vertex == id)
                .count(),
            4
        );
    }
    assert_eq!(
        &result.source.vertices[..before.vertices.len()],
        before.vertices
    );
    result.source.to_brep().unwrap();
    result
        .source
        .check_planar_face_line_context(&outer, Default::default())
        .unwrap();
    #[cfg(feature = "std")]
    {
        let bytes = serde_json::to_vec(&result.source).unwrap();
        let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(reopened, result.source);
        assert_eq!(serde_json::to_vec(&reopened).unwrap(), bytes);
        reopened.to_brep().unwrap();
    }
}

#[test]
fn crosses_existing_coplanar_faces_with_one_shared_vertex_per_cut_and_exact_partition_area() {
    cross(false, false);
    cross(true, false);
}

#[test]
fn crossing_preserves_native_two_to_four_ranges_and_original_vertices_in_both_directions() {
    cross(false, true);
    cross(true, true);
}

fn native_ranges(source: &DirectBodySource, ids: &[&str]) -> DirectBodySource {
    let mut result = source.clone();
    for &id in ids {
        reparameterize_line_two_to_four(&mut result, id);
    }
    result.to_brep().unwrap();
    result
}

#[test]
fn internal_separator_endpoint_and_existing_vertex_share_original_topological_identity() {
    for start in [[0.75, 1.], RING[0]] {
        let mut allocate = allocator();
        let (before, _outer, inner, _ring) = fixture(&mut allocate);
        let result = draw(&before, &inner, start, [1., 1.], &mut allocate);
        assert_eq!(result.source.faces, before.faces);
        assert_eq!(result.inserted_edges.len(), 1);
        assert_eq!(result.source.roots.as_ref().unwrap().len(), 2);
        let vertex = result
            .source
            .vertices
            .iter()
            .find(|v| v.position == [start[0], start[1], 0.])
            .unwrap();
        if start == RING[0] {
            assert_eq!(
                Some(vertex),
                before
                    .vertices
                    .iter()
                    .find(|v| v.position == vertex.position)
            );
        }
        result.source.to_brep().unwrap();
    }
}

#[test]
fn starts_in_outer_face_and_ends_in_inner_face_without_faking_another_face() {
    let mut allocate = allocator();
    let (before, outer, _inner, _ring) = fixture(&mut allocate);
    let result = draw(&before, &outer, [0.5, 1.], [1., 1.], &mut allocate);
    assert_eq!(result.source.faces, before.faces);
    assert_eq!(result.inserted_edges.len(), 2);
    assert_eq!(result.source.roots.as_ref().unwrap().len(), 3);
    result.source.to_brep().unwrap();
}

#[test]
fn outer_boundary_extension_preserves_material_and_budget_rejects_before_ids() {
    boundary::verify();
}
