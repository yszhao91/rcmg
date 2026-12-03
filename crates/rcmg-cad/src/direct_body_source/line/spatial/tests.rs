//! 同一公共作者的真实圆柱与旧平面消费者；不把三维草稿成功冒成全影响完成。
use super::*;
use crate::direct_body_source::*;
use alloc::format;
fn empty() -> DirectBodySource {
    DirectBodySource::from_brep_with_roots(
        &rcmg_topo::BRepTopology::new(),
        1.0e-5,
        &[],
        &mut || panic!("空源不分配"),
    )
    .unwrap()
}
fn run(
    source: &DirectBodySource,
    points: [[f32; 3]; 2],
    refs: [Option<&DirectBodyElementRef>; 2],
) -> DirectBodyLineChange {
    let start = crate::direct_body_source::index::all_ids(source).count();
    let mut count = start;
    let result = insert_spatial_line(
        source,
        DirectBodySpatialLineRequest {
            endpoint_parameters: [None; 2],
            points,
            endpoint_references: refs,
            budget: Budget::default(),
        },
        &mut || {
            count += 1;
            format!("spatial_{count}")
        },
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("真实修改");
    };
    assert!(count > start);
    *change
}
fn reference(kind: DirectBodyElementKind, id: &str) -> DirectBodyElementRef {
    DirectBodyElementRef {
        kind,
        id: id.into(),
    }
}
pub(super) fn preserve(old: &DirectBodySource, new: &DirectBodySource) {
    let old = serde_json::to_value(old).unwrap();
    let new = serde_json::to_value(new).unwrap();
    for table in [
        "vertices",
        "edges",
        "loops",
        "faces",
        "shells",
        "solids",
        "analytic_curves",
        "plane_supports",
        "planar_edge_parameters",
        "planar_vertex_parameters",
    ] {
        if let Some(rows) = old[table].as_array() {
            let actual = new[table].as_array().unwrap();
            assert_eq!(&actual[..rows.len()], rows, "旧表逐字段保留: {table}");
        } else {
            assert_eq!(old[table], new[table], "旧可选表: {table}");
        }
    }
    let bytes = serde_json::to_vec(&new).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    reopened.to_brep().unwrap();
    assert_eq!(serde_json::to_value(reopened).unwrap(), new);
}
#[test]
fn actual_circle_side_two_surface_points_create_one_spatial_root_without_fake_plane() {
    // 原2f4b Writer真实Source数据；fixture与原curved_cap/source.json字节相同。
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/direct_line_spatial_circle_source.json"
    ))
    .unwrap();
    let before = serde_json::to_vec(&source).unwrap();
    let decoded = source.to_brep().unwrap();
    let side = decoded
        .topology
        .faces
        .iter()
        .position(|f| matches!(f.surface, rcmg_topo::SurfaceGeometry::CurveExtrusion { .. }))
        .unwrap();
    let surface = &decoded.topology.faces[side].surface;
    let points = [0.25, 0.75].map(|v| {
        let frame = crate::api::kernel::surface::evaluate_surface_differential(
            surface,
            [core::f32::consts::FRAC_PI_2, v],
            crate::api::kernel::surface::ExactSurfaceDifferentialOptions::default(),
        )
        .unwrap();
        [frame.point.x, frame.point.y, frame.point.z]
    });
    assert_eq!(points.map(|p| p[2]), [0.25, 0.75]);
    let face = reference(DirectBodyElementKind::Face, &source.faces[side].id);
    let change = run(&source, points, [Some(&face), Some(&face)]);
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (source.vertices.len() + 2, source.edges.len() + 1, 3)
    );
    assert_eq!(change.inserted_edges.len(), 1);
    assert!(change.primary_face.is_none());
    assert!(change.source.plane_supports.is_none());
    assert!(
        change
            .source
            .roots
            .as_ref()
            .unwrap()
            .iter()
            .any(|r| r.kind == DirectBodyElementKind::Edge && r.id == change.inserted_edges[0])
    );
    for (id, p) in change.endpoint_vertices.iter().zip(points) {
        assert_eq!(
            change
                .source
                .vertices
                .iter()
                .find(|v| &v.id == id)
                .unwrap()
                .position,
            p
        );
    }
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    assert!(change.evolution.deleted.is_empty() && change.evolution.modified.is_empty());
    preserve(&source, &change.source);
}
#[test]
fn spatial_skew_overlapping_bounds_stays_disjoint_and_shared_point_identity_is_explicit() {
    let mut t = rcmg_topo::BRepTopology::new();
    let a = t.add_vertex(XYZ::new(0., 0., 0.));
    let b = t.add_vertex(XYZ::new(2., 2., 2.));
    let edge = t.add_edge(
        a,
        b,
        rcmg_topo::CurveGeometry::Line {
            start: t.vertices[a.0].point,
            end: t.vertices[b.0].point,
        },
        (0., 1.),
    );
    let mut n = 0;
    let source = DirectBodySource::from_brep_with_roots(
        &t,
        1.0e-5,
        &[rcmg_topo::ExactTopologyEntity::Edge(edge)],
        &mut || {
            n += 1;
            format!("old_{n}")
        },
    )
    .unwrap();
    let change = run(&source, [[0., 2., 1.5], [2., 0., 1.5]], [None, None]);
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (4, 2, 0)
    );
    preserve(&source, &change.source);
    let old = reference(DirectBodyElementKind::Vertex, &source.vertices[0].id);
    let connected = run(&source, [[0., 0., 0.], [0., 1., 2.]], [Some(&old), None]);
    assert_eq!(connected.endpoint_vertices[0], old.id);
    assert_eq!(connected.source.vertices.len(), 3);
    preserve(&source, &connected.source);
}
#[test]
fn existing_planar_overlap_and_new_closed_loop_keep_original_region_consumer() {
    let plane = DirectBodyPlane {
        origin: [0.; 3],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    };
    let mut n = 0;
    let DirectBodyLineEditResult::Changed(first) = insert_planar_root_line(
        &empty(),
        DirectBodyRootLineRequest {
            plane,
            start: [0., 0.],
            end: [3., 0.],
            endpoint_vertices: [None, None],
        },
        Budget::default(),
        &mut || {
            n += 1;
            format!("planar_{n}")
        },
    )
    .unwrap() else {
        panic!("首笔");
    };
    let split = run(&first.source, [[1., 0., 0.], [2., 0., 0.]], [None, None]);
    assert!(split.inserted_edges.is_empty());
    assert_eq!(
        (split.source.vertices.len(), split.source.edges.len()),
        (4, 3)
    );
    let original = run(&empty(), [[0., 0., 0.], [2., 0., 0.]], [None, None]);
    assert!(original.source.plane_supports.is_none());
    let end = reference(
        DirectBodyElementKind::Vertex,
        &original.endpoint_vertices[1],
    );
    let second = run(
        &original.source,
        [[2., 0., 0.], [0., 2., 0.]],
        [Some(&end), None],
    );
    let first = reference(
        DirectBodyElementKind::Vertex,
        &original.endpoint_vertices[0],
    );
    let tail = reference(DirectBodyElementKind::Vertex, &second.endpoint_vertices[1]);
    let third = run(
        &second.source,
        [[0., 2., 0.], [0., 0., 0.]],
        [Some(&tail), Some(&first)],
    );
    assert_eq!(
        (
            third.source.vertices.len(),
            third.source.edges.len(),
            third.source.faces.len()
        ),
        (3, 3, 1)
    );
    assert!(third.primary_face.is_some());
}
#[test]
fn unknown_arc_relation_wrong_key_and_budget_fail_before_ids_without_partial_source() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/direct_line_spatial_circle_source.json"
    ))
    .unwrap();
    let before = serde_json::to_vec(&source).unwrap();
    let radius = source.analytic_curves.as_ref().unwrap()[0].radius;
    let mut calls = 0;
    let result = insert_spatial_line(
        &source,
        DirectBodySpatialLineRequest {
            endpoint_parameters: [None; 2],
            points: [[2. * radius, 0., -1.], [0., 0., 1.]],
            endpoint_references: [None, None],
            budget: Budget::default(),
        },
        &mut || {
            calls += 1;
            format!("bad_{calls}")
        },
    );
    assert!(matches!(result, Err(Error::UnsupportedIntersection)));
    assert_eq!(calls, 0);
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    let bad = reference(DirectBodyElementKind::Vertex, &source.vertices[0].id);
    assert!(
        insert_spatial_line(
            &source,
            DirectBodySpatialLineRequest {
                endpoint_parameters: [None; 2],
                points: [[9., 9., 9.], [10., 10., 10.]],
                endpoint_references: [Some(&bad), None],
                budget: Budget::default(),
            },
            &mut || panic!("坏Key不分配")
        )
        .is_err()
    );
    assert!(matches!(
        insert_spatial_line(
            &empty(),
            DirectBodySpatialLineRequest {
                endpoint_parameters: [None; 2],
                points: [[0., 0., 0.], [1., 2., 3.]],
                endpoint_references: [None, None],
                budget: Budget {
                    max_plane_edges: 0,
                    ..Default::default()
                },
            },
            &mut || panic!("预算不分配")
        ),
        Err(Error::Budget)
    ));
}
