//! 不支持输入完整拒绝；不能先分配作者身份或默默忽略交叉/散根。
use super::*;

fn rejected_without_ids(
    source: &DirectBodySource,
    face: &str,
    pair: [[f32; 2]; 2],
) -> DirectBodyLineError {
    let frozen = source.clone();
    let error = insert_planar_face_line(
        source,
        face,
        pair[0],
        pair[1],
        DirectBodyLineBudget::default(),
        &mut || panic!("失败预检不得索要持久ID"),
    )
    .unwrap_err();
    assert_eq!(source, &frozen);
    error
}

#[test]
fn ordinary_nondyadic_t_and_x_parameters_are_certified_before_native_splits() {
    super::representation::ordinary_t_and_x();
}

#[test]
fn nearby_but_distinct_endpoints_do_not_become_identity_welds() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    let first = draw(&source, &face, [0.25, 0.25], [0.75, 0.25], &mut allocate).source;
    let near = f32::from_bits(0.75f32.to_bits() + 1);
    assert!(matches!(
        rejected_without_ids(&first, &face, [[near, 0.25], [0.75, 0.75]]),
        DirectBodyLineError::UncertifiedJunction | DirectBodyLineError::UnsupportedIntersection
    ));
}

#[test]
fn invalid_nonfinite_and_zero_reject_while_boundary_and_extended_plane_inputs_are_real_edits() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    assert!(matches!(
        rejected_without_ids(&source, &face, [[f32::NAN, 0.5], [0.8, 0.5]]),
        DirectBodyLineError::NonFiniteInput
    ));
    assert!(matches!(
        rejected_without_ids(&source, &face, [[0.5, 0.5]; 2]),
        DirectBodyLineError::DegenerateOrUncertainLine
    ));
    // 本节点新增合法原外环起笔；保原输入点，不再把边界误当外部。
    let boundary = draw(&source, &face, [0., 0.5], [0.8, 0.5], &mut allocate);
    assert_eq!(boundary.inserted_edges.len(), 1);
    assert_eq!(boundary.source.faces, source.faces);
    boundary.source.to_brep().unwrap();
    let extended = draw(&source, &face, [-0.5, 0.5], [0.5, 0.5], &mut allocate);
    extended.source.to_brep().unwrap();
    assert_eq!(extended.inserted_edges.len(), 2);
    assert_eq!(extended.source.faces, source.faces);
    for vertex in &source.vertices {
        assert_eq!(
            extended.source.vertices.iter().find(|v| v.id == vertex.id),
            Some(vertex)
        );
    }
    scalar_close(volume(&extended.source), 1.);
    assert!(
        matches!(rejected_without_ids(&source, "missing-face", [[0.2, 0.2], [0.8, 0.2]]),
        DirectBodyLineError::Source(error) if matches!(*error, DirectBodySourceError::MissingReference(_)))
    );
}

#[test]
fn all_explicit_work_budgets_reject_before_persistent_identity_allocation() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    for budget in [
        DirectBodyLineBudget {
            max_source_elements: 0,
            ..Default::default()
        },
        DirectBodyLineBudget {
            max_plane_edges: 0,
            ..Default::default()
        },
        DirectBodyLineBudget {
            max_arrangement_half_edges: 1,
            ..Default::default()
        },
    ] {
        assert!(matches!(
            insert_planar_face_line(
                &source,
                &face,
                [0.2, 0.2],
                [0.8, 0.2],
                budget,
                &mut || panic!("预算失败不得索要持久ID")
            ),
            Err(DirectBodyLineError::Budget)
        ));
    }
}

#[test]
fn an_unrelated_independent_point_root_is_preserved_by_the_real_line_edit() {
    let mut allocate = allocator();
    let (source, face) = unit(&mut allocate);
    let mut topology = source.to_brep().unwrap().topology;
    topology.add_vertex(rcmg_core::XYZ::new(5., 6., 7.));
    let roots = rcmg_topo::exact_validation::infer_exact_brep_roots(&topology).unwrap();
    let mixed = DirectBodySource::from_brep_with_roots(
        &topology,
        source.tolerance,
        roots.roots(),
        &mut allocate,
    )
    .unwrap();
    let face_at = source.faces.iter().position(|f| f.id == face).unwrap();
    let point = mixed.vertices.last().unwrap().clone();
    let snapshot = mixed.clone();
    let edited = draw(
        &mixed,
        &mixed.faces[face_at].id,
        [0.2, 0.2],
        [0.8, 0.2],
        &mut allocate,
    );
    edited.source.to_brep().unwrap();
    assert_eq!(edited.inserted_edges.len(), 1);
    assert_eq!(
        edited.source.vertices.iter().find(|v| v.id == point.id),
        Some(&point)
    );
    assert!(
        edited
            .source
            .roots
            .as_ref()
            .unwrap()
            .contains(&DirectBodyElementRef {
                kind: DirectBodyElementKind::Vertex,
                id: point.id,
            })
    );
    assert_eq!(edited.source.faces, mixed.faces);
    scalar_close(volume(&edited.source), 1.);
    assert_eq!(mixed, snapshot);
}

#[path = "rejection/budgets.rs"]
mod budgets;
