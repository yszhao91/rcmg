//! 近共面不得聚类、统一组预算必须前置；原别名/近端拒绝另保原direct_native_line_aliases。
use super::*;
use rcmg_cad::api::kernel::topology::append_brep;
use rcmg_topo::BRepTopology;

#[test]
fn near_parallel_surface_inside_model_tolerance_is_not_a_member_or_a_weld_target() {
    let first = quad(xy(), &UNIT, "zero_plane");
    let mut second_plane = xy();
    second_plane.origin = [4., 0., f32::from_bits((127 - 20) << 23)];
    let second = quad(second_plane, &UNIT, "near_layer");
    let mut topology = BRepTopology::new();
    let first_map = append_brep(&mut topology, &first.to_brep().unwrap().topology);
    let second_map = append_brep(&mut topology, &second.to_brep().unwrap().topology);
    let source =
        DirectBodySource::from_brep(&topology, 1e-5, &mut allocate("near_joined")).unwrap();
    let selected = source.faces[first_map.faces[0].0].id.clone();
    let layer = source.faces[second_map.faces[0].0].id.clone();
    let before = source.clone();
    let scope = source
        .planar_face_line_scope(&selected, Default::default())
        .unwrap();
    assert_eq!(scope.faces, vec![selected.clone()]);
    let result = insert_planar_face_line(
        &source,
        &selected,
        [0.25, 0.25],
        [0.75, 0.25],
        Default::default(),
        &mut allocate("near_safe_line"),
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!()
    };
    preserve_remote(&source, &change.source, &layer);
    for row in &source.vertices {
        assert_eq!(
            change.source.vertices.iter().find(|v| v.id == row.id),
            Some(row)
        );
    }
    for row in &source.edges {
        assert_eq!(
            change.source.edges.iter().find(|e| e.id == row.id),
            Some(row)
        );
    }
    reopen(&change.source);
    assert_eq!(source, before);
}

#[test]
fn complete_frame_group_is_charged_once_and_over_budget_refuses_before_ids() {
    let f = fixture(&cases().remove(0));
    let before = f.source.clone();
    let mut calls = 0;
    let error = insert_planar_face_line(
        &f.source,
        &f.left,
        [-0.5, 0.5],
        [2.5, 0.5],
        DirectBodyLineBudget {
            max_plane_edges: 10,
            ..Default::default()
        },
        &mut || {
            calls += 1;
            format!("forbidden_frame_budget_{calls}")
        },
    )
    .unwrap_err();
    assert!(matches!(error, DirectBodyLineError::Budget), "{error:?}");
    assert_eq!(calls, 0);
    assert_eq!(f.source, before);
}

#[test]
fn opposite_effective_sense_is_rejected_without_rewriting_author_or_allocating_ids() {
    let f = fixture(&cases().remove(0));
    let mut source = f.source;
    let remote = source
        .faces
        .iter_mut()
        .find(|face| face.id == f.remote)
        .unwrap();
    remote.reversed = !remote.reversed;
    source.to_brep().unwrap();
    let before = source.clone();
    let mut calls = 0;
    let error = insert_planar_root_line(
        &source,
        DirectBodyRootLineRequest {
            plane: xy(),
            start: [2., 0.],
            end: [3., 0.],
            endpoint_vertices: [None, None],
        },
        Default::default(),
        &mut || {
            calls += 1;
            format!("forbidden_sense_{calls}")
        },
    )
    .unwrap_err();
    assert!(
        matches!(error, DirectBodyLineError::UncertifiedPlaneGroup),
        "{error:?}"
    );
    assert_eq!(calls, 0);
    assert_eq!(source, before);
}
