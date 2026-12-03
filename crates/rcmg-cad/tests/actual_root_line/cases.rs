//! 同一Root入口的方向/切分/显式原身份与数值负控。
use super::*;
#[path = "cases/area_boundary.rs"]
mod area_boundary;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

#[test]
fn actual_other_end_continuation_keeps_both_original_vertex_ids() {
    let source = loose();
    let change = draw(&source, [2., -1.], [0., -1.], &mut 0);
    assert_eq!(change.endpoint_vertices[0], source.edges[0].start_vertex);
    assert_eq!(
        (change.source.vertices.len(), change.source.edges.len()),
        (3, 2)
    );
}

#[test]
fn three_old_edges_close_a_real_triangle_without_rebuilding_them() {
    let mut source = empty();
    let mut serial = 0;
    for pair in [[0., 0.], [2., 0.], [0., 1.], [0., 0.]].windows(2) {
        source = draw(&source, pair[0], pair[1], &mut serial).source;
    }
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (3, 3, 1)
    );
    let decoded = source.to_brep().unwrap();
    let area = measure_face_area(
        &decoded.topology,
        rcmg_topo::FaceId(0),
        ExactFaceAreaOptions::default(),
    )
    .unwrap();
    assert_eq!(area, 1.);
}

#[test]
fn open_t_and_crossing_use_the_original_batch_split_and_evolution() {
    for (end, vertices, edges, inserted) in [([2., 0.], 4, 3, 1), ([4., 0.], 5, 4, 2)] {
        let source = loose();
        let snapshot = source.clone();
        let mut serial = 0;
        let result = insert(
            &source,
            xy(),
            [0., 0.],
            end,
            Default::default(),
            &mut || {
                serial += 1;
                format!("root_network_{serial}")
            },
        )
        .unwrap();
        let DirectBodyLineEditResult::Changed(change) = result else {
            panic!()
        };
        assert_eq!(source, snapshot);
        assert_eq!(
            (change.source.vertices.len(), change.source.edges.len()),
            (vertices, edges)
        );
        assert_eq!(change.inserted_edges.len(), inserted);
        assert!(change.source.faces.is_empty() && change.primary_face.is_none());
        for old in &source.vertices {
            assert_eq!(
                change.source.vertices.iter().find(|v| v.id == old.id),
                Some(old)
            );
        }
        let evolved = change
            .evolution
            .modified
            .iter()
            .find(|m| m.source.id == source.edges[0].id)
            .unwrap();
        assert_eq!(evolved.results.len(), 2);
        assert!(
            change
                .source
                .edges
                .iter()
                .all(|e| e.id != source.edges[0].id)
        );
        let junction = change
            .source
            .vertices
            .iter()
            .find(|v| v.position == [2., 0., 0.])
            .unwrap();
        assert_eq!(
            change
                .source
                .edges
                .iter()
                .filter(|e| e.start_vertex == junction.id || e.end_vertex == junction.id)
                .count(),
            edges
        );
        change.source.to_brep().unwrap();
    }
}

fn shifted_frame() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [1. / 3., 1. / 7., 0.],
        u_axis: [2., 0., 0.],
        v_axis: [0.5, 3., 0.],
    }
}

fn coordinates(plane: DirectBodyPlane) -> rcmg_cad::api::kernel::surface::PlanarCoordinates {
    let xyz = |p: [f32; 3]| XYZ::new(p[0], p[1], p[2]);
    rcmg_cad::api::kernel::surface::PlanarCoordinates::try_new(
        PlaneSurface {
            origin: xyz(plane.origin),
            u_axis: xyz(plane.u_axis),
            v_axis: xyz(plane.v_axis),
        },
        1e-5,
    )
    .unwrap()
}

#[test]
fn explicit_old_vertex_keeps_identity_in_a_shifted_nonunit_oblique_frame_both_directions() {
    let native = draw(&empty(), [0.1, 0.2], [0.7, 0.4], &mut 0).source;
    let body = native.to_brep().unwrap();
    // 此原公开兼容合同明确针对真实旧v2；用原工厂编码，不伪造降版Header/丢v4三表。
    let mut serial = 0;
    let source = DirectBodySource::from_brep_with_roots(
        &body.topology,
        native.tolerance,
        &body.roots,
        &mut || {
            serial += 1;
            format!("legacy_frame_{serial}")
        },
    )
    .unwrap();
    assert_eq!(source.version, 2);
    let plane = shifted_frame();
    source
        .check_planar_root_line_context(plane, Default::default())
        .unwrap();
    let coordinates = coordinates(plane);
    let mut roundtrip_differs = false;
    for reverse in [false, true] {
        let vertex = &source.vertices[usize::from(reverse)];
        let world = XYZ::new(vertex.position[0], vertex.position[1], vertex.position[2]);
        let uv = coordinates.project_point(world).unwrap();
        let eval = XYZ::new(plane.origin[0], plane.origin[1], 0.)
            + XYZ::new(plane.u_axis[0], plane.u_axis[1], 0.) * uv[0]
            + XYZ::new(plane.v_axis[0], plane.v_axis[1], 0.) * uv[1];
        roundtrip_differs |= eval != world;
        let far = [uv[0] + 0.5, uv[1] + 0.25];
        let request = DirectBodyRootLineRequest {
            plane,
            start: if reverse { far } else { uv },
            end: if reverse { uv } else { far },
            endpoint_vertices: if reverse {
                [None, Some(vertex.id.as_str())]
            } else {
                [Some(vertex.id.as_str()), None]
            },
        };
        let mut serial = 0;
        let change = insert_planar_root_line(&source, request, Default::default(), &mut || {
            serial += 1;
            format!("root_explicit_{serial}")
        })
        .unwrap();
        let DirectBodyLineEditResult::Changed(change) = change else {
            panic!()
        };
        assert_eq!(change.endpoint_vertices[usize::from(reverse)], vertex.id);
        for old in &source.vertices {
            assert_eq!(
                change.source.vertices.iter().find(|v| v.id == old.id),
                Some(old)
            );
        }
        for old in &source.edges {
            assert_eq!(
                change.source.edges.iter().find(|e| e.id == old.id),
                Some(old)
            );
        }
    }
    assert!(roundtrip_differs, "至少一个输入须真正覆盖非位等的投影往返");
}

#[test]
fn forged_or_mismatched_explicit_vertex_is_not_an_identity_authorization() {
    let source = loose();
    let old = &source.vertices[0];
    let bad_uv = [
        old.position[0],
        f32::from_bits(old.position[1].to_bits() + 32),
    ];
    for (id, start) in [
        ("not-a-real-vertex", [2., -1.]),
        (source.edges[0].id.as_str(), [2., -1.]),
        (old.id.as_str(), bad_uv),
    ] {
        let snapshot = source.clone();
        let request = DirectBodyRootLineRequest {
            plane: xy(),
            start,
            end: [0., -1.],
            endpoint_vertices: [Some(id), None],
        };
        let mut allocated = 0;
        let error = insert_planar_root_line(&source, request, Default::default(), &mut || {
            allocated += 1;
            format!("bad_id_{allocated}")
        })
        .unwrap_err();
        assert!(matches!(error, DirectBodyLineError::UncertifiedJunction));
        assert_eq!(allocated, 0);
        assert_eq!(source, snapshot);
    }
}

#[test]
fn root_output_budget_rejection_precedes_persistent_id_allocation() {
    let source = empty();
    let snapshot = source.clone();
    // 同一中性计数：输出2V+1E+2个端点引用+1根=6，失败不得消费任何持久身份。
    // 3在原批切输入预检失败，5在原输出/暂存根工作预算失败；都须保持预算typed语义。
    for maximum in [3, 5] {
        let budget = DirectBodyLineBudget {
            max_source_elements: maximum,
            ..Default::default()
        };
        let mut calls = 0;
        let error = insert(&source, xy(), [0., 0.], [1., 0.], budget, &mut || {
            calls += 1;
            format!("output_budget_{calls}")
        })
        .unwrap_err();
        assert!(
            matches!(error, DirectBodyLineError::Budget),
            "maximum={maximum}, actual={error:?}"
        );
        assert_eq!(calls, 0);
        assert_eq!(source, snapshot);
    }
}

#[test]
fn invalid_external_allocator_is_not_misreported_as_zero_id_calls() {
    let source = empty();
    let snapshot = source.clone();
    let mut calls = 0;
    let error = insert(
        &source,
        xy(),
        [0., 0.],
        [1., 0.],
        Default::default(),
        &mut || {
            calls += 1;
            String::new()
        },
    )
    .unwrap_err();
    let DirectBodyLineError::Source(error) = error else {
        panic!()
    };
    assert!(
        matches!(*error, rcmg_cad::api::modeling::direct::DirectBodySourceError::InvalidStableId(ref id) if id.is_empty())
    );
    assert_eq!(calls, 1);
    assert_eq!(source, snapshot);
}
