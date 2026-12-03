//! 字面坐标/有理参数oracle；同源批切后的真实顶点、身份、roots和codec。
use super::*;

fn degree(source: &DirectBodySource, point: [f32; 3]) -> usize {
    let vertices = source
        .vertices
        .iter()
        .filter(|v| v.position == point)
        .collect::<Vec<_>>();
    assert_eq!(
        vertices.len(),
        1,
        "相交必须是同一个真实顶点，不能重叠两份坐标"
    );
    let id = &vertices[0].id;
    source
        .edges
        .iter()
        .filter(|edge| &edge.start_vertex == id || &edge.end_vertex == id)
        .count()
}

fn check_old_identity(
    previous: &DirectBodySource,
    change: &DirectBodyLineChange,
    retired: &[String],
) {
    assert_eq!(
        &change.source.vertices[..previous.vertices.len()],
        previous.vertices
    );
    assert_eq!(change.source.faces, previous.faces);
    assert_eq!(change.source.loops, previous.loops);
    assert_eq!(change.source.pcurves, previous.pcurves);
    for edge in &previous.edges {
        let found = change.source.edges.iter().find(|new| new.id == edge.id);
        if retired.contains(&edge.id) {
            assert!(found.is_none());
        } else {
            assert_eq!(found, Some(edge));
        }
    }
    assert_eq!(change.evolution.modified.len(), retired.len());
    for id in retired {
        let mapped = change
            .evolution
            .modified
            .iter()
            .find(|item| item.source.id == *id)
            .unwrap();
        assert_eq!(mapped.source.kind, DirectBodyElementKind::Edge);
        assert_eq!(mapped.results.len(), 2);
        assert!(
            mapped
                .results
                .iter()
                .all(|item| item.kind == DirectBodyElementKind::Edge
                    && change.source.edges.iter().any(|edge| edge.id == item.id))
        );
    }
    let decoded = change.source.to_brep().unwrap();
    let roots = change.source.roots.as_ref().unwrap();
    for edge in decoded.roots.iter().filter_map(|root| match root {
        rcmg_topo::ExactTopologyEntity::Edge(id) => Some(id),
        _ => None,
    }) {
        assert!(
            roots
                .iter()
                .any(|root| root.kind == DirectBodyElementKind::Edge
                    && root.id == change.source.edges[edge.0].id)
        );
    }
    assert!(
        retired
            .iter()
            .all(|id| roots.iter().all(|root| &root.id != id))
    );
    assert!(change.primary_face.is_none());
    #[cfg(feature = "std")]
    {
        let bytes = serde_json::to_vec(&change.source).unwrap();
        let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(reopened, change.source);
        assert_eq!(serde_json::to_vec(&reopened).unwrap(), bytes);
        reopened.to_brep().unwrap();
    }
}

#[test]
fn certified_t_and_x_share_one_vertex_in_both_draw_directions() {
    for t in [true, false] {
        for reverse_old in [true, false] {
            for reverse_new in [true, false] {
                let mut allocate = allocator();
                let source = unit_face(&mut allocate);
                let face = source.faces[0].id.clone();
                let mut old = [[0.125, 0.5], [0.875, 0.5]];
                if reverse_old {
                    old.reverse();
                }
                let first = draw(&source, &face, old[0], old[1], &mut allocate);
                let retired = first.inserted_edges.clone();
                let previous = first.source;
                let frozen = previous.clone();
                let mut new = [[0.5, 0.125], if t { [0.5, 0.5] } else { [0.5, 0.875] }];
                if reverse_new {
                    new.reverse();
                }
                let change = draw(&previous, &face, new[0], new[1], &mut allocate);
                assert_eq!(
                    degree(&change.source, [0.5, 0.5, 0.]),
                    if t { 3 } else { 4 }
                );
                assert_eq!(change.inserted_edges.len(), if t { 1 } else { 2 });
                assert_eq!(
                    change.source.edges.len() - source.edges.len(),
                    if t { 3 } else { 4 }
                );
                check_old_identity(&previous, &change, &retired);
                assert_eq!(previous, frozen);
            }
        }
    }
}

#[test]
fn one_stroke_batches_two_old_edges_and_three_new_native_intervals() {
    let mut allocate = allocator();
    let source = unit_face(&mut allocate);
    let face = source.faces[0].id.clone();
    let first = draw(
        &source,
        &face,
        [0.125, 0.3125],
        [0.875, 0.3125],
        &mut allocate,
    );
    let second = draw(
        &first.source,
        &face,
        [0.125, 0.6875],
        [0.875, 0.6875],
        &mut allocate,
    );
    let retired = vec![
        first.inserted_edges[0].clone(),
        second.inserted_edges[0].clone(),
    ];
    let change = draw(
        &second.source,
        &face,
        [0.5, 0.125],
        [0.5, 0.875],
        &mut allocate,
    );
    assert_eq!(degree(&change.source, [0.5, 0.3125, 0.]), 4);
    assert_eq!(degree(&change.source, [0.5, 0.6875, 0.]), 4);
    assert_eq!(change.inserted_edges.len(), 3);
    let mut ranges = change
        .inserted_edges
        .iter()
        .map(|id| {
            change
                .source
                .edges
                .iter()
                .find(|edge| &edge.id == id)
                .unwrap()
                .parameter_range
        })
        .collect::<Vec<_>>();
    ranges.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(ranges, [[0., 0.25], [0.25, 0.75], [0.75, 1.]]);
    check_old_identity(&second.source, &change, &retired);
}

#[test]
fn old_native_two_to_four_range_is_split_at_three_with_stable_endpoint_identity() {
    let mut allocate = allocator();
    let source = unit_face(&mut allocate);
    let face = source.faces[0].id.clone();
    let first = draw(&source, &face, [0.125, 0.5], [0.875, 0.5], &mut allocate);
    let old = first.inserted_edges[0].clone();
    let mut previous = first.source;
    reparameterize_line_two_to_four(&mut previous, &old);
    let change = draw(&previous, &face, [0.5, 0.125], [0.5, 0.875], &mut allocate);
    check_old_identity(&previous, &change, core::slice::from_ref(&old));
    let mapping = change
        .evolution
        .modified
        .iter()
        .find(|item| item.source.id == old)
        .unwrap();
    let ranges = mapping
        .results
        .iter()
        .map(|item| {
            change
                .source
                .edges
                .iter()
                .find(|edge| edge.id == item.id)
                .unwrap()
                .parameter_range
        })
        .collect::<Vec<_>>();
    assert_eq!(ranges, [[2., 3.], [3., 4.]]);
    assert_eq!(degree(&change.source, [0.5, 0.5, 0.]), 4);
}

#[test]
fn atomic_output_budget_rejects_but_real_branched_closure_keeps_the_residual_network() {
    let mut allocate = allocator();
    let source = unit_face(&mut allocate);
    let face = source.faces[0].id.clone();
    let first = draw(&source, &face, [0.125, 0.5], [0.875, 0.5], &mut allocate);
    let frozen = first.source.clone();
    assert!(matches!(
        insert_planar_face_line(
            &first.source,
            &face,
            [0.5, 0.125],
            [0.5, 0.875],
            DirectBodyLineBudget {
                max_plane_edges: 2,
                ..Default::default()
            },
            &mut || panic!("实际4段超预算必须在持久ID之前")
        ),
        Err(DirectBodyLineError::Budget)
    ));
    assert_eq!(first.source, frozen);
    let cross = draw(
        &first.source,
        &face,
        [0.5, 0.125],
        [0.5, 0.875],
        &mut allocate,
    );
    let frozen = cross.source.clone();
    let changed = draw(
        &cross.source,
        &face,
        [0.125, 0.5],
        [0.5, 0.875],
        &mut allocate,
    );
    changed.source.to_brep().unwrap();
    assert_eq!(changed.source.faces.len(), 2);
    let primary = changed.primary_face.as_ref().expect("真实新增三角面");
    scalar_close(area(&changed.source, primary), 0.0703125);
    scalar_close(
        changed
            .source
            .faces
            .iter()
            .map(|f| area(&changed.source, &f.id))
            .sum(),
        1.,
    );
    assert_eq!(changed.inserted_edges.len(), 1);
    for v in &frozen.vertices {
        assert_eq!(
            changed.source.vertices.iter().find(|n| n.id == v.id),
            Some(v)
        );
    }
    for e in &frozen.edges {
        assert_eq!(changed.source.edges.iter().find(|n| n.id == e.id), Some(e));
    }
    assert!(
        changed
            .source
            .roots
            .as_ref()
            .unwrap()
            .iter()
            .any(|r| r.kind == DirectBodyElementKind::Edge)
    );
    assert_eq!(cross.source, frozen);
}
