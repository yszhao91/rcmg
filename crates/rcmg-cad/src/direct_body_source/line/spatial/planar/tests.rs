//! 新通用入口不能借专用Plane路径漏掉空间影响；原Face接口是对照消费者。
use super::super::*;
use crate::direct_body_source::*;
use alloc::format;
fn plane() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}
fn sheet(allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    create_planar_face(
        PlanarFaceRequest {
            plane: plane(),
            outer: &[[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]],
            holes: &[],
            tolerance: 1.0e-5,
        },
        allocate,
    )
    .unwrap()
}
fn with_foreign_line(
    points: [[f32; 3]; 2],
    allocate: &mut impl FnMut() -> String,
) -> DirectBodySource {
    let original = sheet(allocate);
    let mut decoded = original.to_brep().unwrap();
    let points = points.map(|p| XYZ::new(p[0], p[1], p[2]));
    let a = decoded.topology.add_vertex(points[0]);
    let b = decoded.topology.add_vertex(points[1]);
    let edge = decoded.topology.add_edge(
        a,
        b,
        rcmg_topo::CurveGeometry::Line {
            start: points[0],
            end: points[1],
        },
        (0., 1.),
    );
    decoded
        .roots
        .push(rcmg_topo::ExactTopologyEntity::Edge(edge));
    DirectBodySource::from_brep_with_roots(&decoded.topology, 1.0e-5, &decoded.roots, allocate)
        .unwrap()
}
fn request(points: [[f32; 3]; 2]) -> DirectBodySpatialLineRequest<'static> {
    DirectBodySpatialLineRequest {
        points,
        endpoint_references: [None, None],
        endpoint_parameters: [None; 2],
        budget: Budget::default(),
    }
}
#[test]
fn off_plane_true_crossing_rejects_before_ids_but_same_xy_skew_does_not_connect() {
    for cross in [true, false] {
        let mut n = 0;
        let mut allocate = || {
            n += 1;
            format!("guard_{n}")
        };
        let pair = if cross {
            [[0., 0., -1.], [0., 0., 1.]]
        } else {
            [[0., -1., 1.], [0., 1., 1.]]
        };
        let source = with_foreign_line(pair, &mut allocate);
        let before = serde_json::to_vec(&source).unwrap();
        let mut calls = 0;
        let result =
            insert_spatial_line(&source, request([[-1., 0., 0.], [1., 0., 0.]]), &mut || {
                calls += 1;
                format!("new_guard_{calls}")
            });
        assert_eq!(serde_json::to_vec(&source).unwrap(), before);
        if cross {
            assert!(matches!(result, Err(Error::UnsupportedIntersection)));
            assert_eq!(calls, 0);
        } else {
            let DirectBodyLineEditResult::Changed(change) = result.unwrap() else {
                panic!("不同z不焊接");
            };
            assert_eq!(
                (
                    change.source.vertices.len(),
                    change.source.edges.len(),
                    change.source.faces.len()
                ),
                (
                    source.vertices.len() + 2,
                    source.edges.len() + 1,
                    source.faces.len()
                )
            );
            assert_eq!(
                &change.source.vertices[..source.vertices.len()],
                source.vertices
            );
            assert_eq!(&change.source.edges[..source.edges.len()], source.edges);
            assert!(change.evolution.modified.is_empty());
            change.source.to_brep().unwrap();
        }
    }
}
#[test]
fn cube_shared_edge_partial_overlap_uses_one_adapter_and_splits_all_face_occurrences() {
    let mut n = 0;
    let mut allocate = || {
        n += 1;
        format!("cube_{n}")
    };
    let base = create_planar_face(
        PlanarFaceRequest {
            plane: plane(),
            outer: &[[0., 0.], [2., 0.], [2., 2.], [0., 2.]],
            holes: &[],
            tolerance: 1.0e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let source = extrude_open_face(&base, &base.faces[0].id, 2., &mut allocate)
        .unwrap()
        .source;
    let bottom = source
        .faces
        .iter()
        .find(|f| {
            f.plane()
                .is_some_and(|p| p.origin[2] == 0. && p.u_axis[2] == 0. && p.v_axis[2] == 0.)
        })
        .unwrap();
    // 原真实Face消费者先证明这项旧能力本来可用；不把新入口的拒绝改成预期。
    let baseline = insert_planar_face_line(
        &source,
        &bottom.id,
        [0.5, 0.],
        [1.5, 0.],
        Budget::default(),
        &mut allocate,
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(baseline) = baseline else {
        panic!("原partial overlap");
    };
    assert!(baseline.inserted_edges.is_empty());
    let before = serde_json::to_vec(&source).unwrap();
    let result = insert_spatial_line(
        &source,
        request([[0.5, 0., 0.], [1.5, 0., 0.]]),
        &mut allocate,
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("真实分割");
    };
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    assert!(change.inserted_edges.is_empty());
    assert_eq!(change.source.faces.len(), 6);
    assert_eq!(
        (change.source.vertices.len(), change.source.edges.len()),
        (10, 14)
    );
    assert_eq!(
        (change.source.vertices.len(), change.source.edges.len()),
        (baseline.source.vertices.len(), baseline.source.edges.len())
    );
    assert_eq!(
        &change.source.vertices[..source.vertices.len()],
        source.vertices
    );
    let pieces = change
        .evolution
        .modified
        .iter()
        .filter(|e| e.source.kind == DirectBodyElementKind::Edge)
        .collect::<alloc::vec::Vec<_>>();
    assert_eq!(pieces.len(), 1);
    assert_eq!(pieces[0].results.len(), 3);
    let topology = change.source.to_brep().unwrap().topology;
    for child in &pieces[0].results {
        let edge = change
            .source
            .edges
            .iter()
            .position(|e| e.id == child.id)
            .unwrap();
        assert_eq!(
            topology
                .pcurves
                .iter()
                .filter(|p| p.edge_id == rcmg_topo::EdgeId(edge))
                .count(),
            2
        );
    }
    assert_eq!(change.source.solids, source.solids);
    assert_eq!(change.source.shells, source.shells);
}
#[test]
fn actual_circle_cap_inside_line_keeps_off_plane_side_surface_and_old_curves() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../../../../tests/fixtures/direct_line_spatial_circle_source.json"
    ))
    .unwrap();
    let before = serde_json::to_vec(&source).unwrap();
    let mut n = 0;
    let result = insert_spatial_line(
        &source,
        request([[-0.25, 0., 1.25], [0.25, 0., 1.25]]),
        &mut || {
            n += 1;
            format!("cap_guard_{n}")
        },
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("旧cap内线");
    };
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    assert_eq!(change.source.faces, source.faces);
    assert_eq!(change.source.loops, source.loops);
    assert_eq!(
        &change.source.vertices[..source.vertices.len()],
        source.vertices
    );
    assert_eq!(&change.source.edges[..source.edges.len()], source.edges);
    assert_eq!(change.source.analytic_curves, source.analytic_curves);
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (source.vertices.len() + 2, source.edges.len() + 1, 3)
    );
    change.source.to_brep().unwrap();
}
