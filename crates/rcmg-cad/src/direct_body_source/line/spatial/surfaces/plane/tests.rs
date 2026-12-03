//! 原跨owner只读参考的Source等价请求，以及同Key多Plane端点接触。
use super::*;
use crate::direct_body_source::*;
use alloc::format;
const ACTIVE: [[f32; 2]; 4] = [[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]];
const FOREIGN: [[f32; 2]; 4] = [[-0.5, -1.5], [2.5, -1.5], [2.5, 1.5], [-0.5, 1.5]];
fn native_face(z: f32, prefix: &str, corners: [[f32; 2]; 4]) -> DirectBodySource {
    let mut source = DirectBodySource::from_brep_with_roots(
        &rcmg_topo::BRepTopology::new(),
        1.0e-5,
        &[],
        &mut || panic!("空Source无ID"),
    )
    .unwrap();
    let plane = DirectBodyPlane {
        origin: [0., 0., z],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    };
    let mut n = 0;
    for (at, start) in corners.iter().enumerate() {
        let DirectBodyLineEditResult::Changed(change) = insert_planar_root_line(
            &source,
            DirectBodyRootLineRequest {
                plane,
                start: *start,
                end: corners[(at + 1) % corners.len()],
                endpoint_vertices: [None, None],
            },
            Budget::default(),
            &mut || {
                n += 1;
                format!("{prefix}_{n}")
            },
        )
        .unwrap() else {
            panic!("原native闭圈真实成面")
        };
        source = change.source;
    }
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (4, 4, 1)
    );
    assert_eq!(source.version, NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION);
    source.to_brep().unwrap();
    source
}
fn face(source: &DirectBodySource) -> DirectBodyElementRef {
    DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: source.faces[0].id.clone(),
    }
}
fn apply(
    source: &DirectBodySource,
    points: [[f32; 3]; 2],
    refs: [Option<&DirectBodyElementRef>; 2],
    parameters: [Option<DirectBodySpatialLineParameter>; 2],
) -> DirectBodyLineChange {
    let mut n = 0;
    let result = insert_spatial_line(
        source,
        DirectBodySpatialLineRequest {
            points,
            endpoint_references: refs,
            endpoint_parameters: parameters,
            budget: Budget::default(),
        },
        &mut || {
            n += 1;
            format!("spatial_contact_new_{n}")
        },
    )
    .unwrap();
    assert!(n > 0);
    let DirectBodyLineEditResult::Changed(change) = result else {
        panic!("真实新增Root线")
    };
    *change
}
fn keep(old: &DirectBodySource, new: &DirectBodySource) {
    super::super::super::tests::preserve(old, new);
    assert_eq!(old.pcurves, new.pcurves);
    assert_eq!(old.plane_supports, new.plane_supports);
    assert_eq!(old.planar_vertex_parameters, new.planar_vertex_parameters);
    assert_eq!(old.planar_edge_parameters, new.planar_edge_parameters);
    assert_eq!(old.version, new.version);
    assert_eq!(old.tolerance.to_bits(), new.tolerance.to_bits());
    let roots = new.roots.as_ref().unwrap();
    let before = old.roots.as_ref().unwrap();
    assert_eq!(roots.len(), before.len() + 1);
    assert!(before.iter().all(|r| roots.contains(r)));
}
#[test]
fn readonly_foreign_point_supplies_only_xyz_and_active_native_plane_keeps_every_old_row() {
    let active = native_face(0., "active", ACTIVE);
    let foreign = native_face(1., "foreign", FOREIGN);
    let active_before = serde_json::to_vec(&active).unwrap();
    let foreign_before = serde_json::to_vec(&foreign).unwrap();
    // 原DX12失败实际wire的两个f32点；外源没有ID/native注入Active Source。
    let points = [
        [f32::from_bits(3217031171), 0., 0.],
        [f32::from_bits(1074027677), 0., 1.],
    ];
    let reference = face(&active);
    let mut domains = alloc::collections::BTreeMap::new();
    let first = super::super::super::face_point::prepare(
        &active,
        &active.to_brep().unwrap(),
        &mut domains,
        FaceId(0),
        XYZ::new(points[0][0], points[0][1], points[0][2]),
        None,
    )
    .unwrap()
    .unwrap();
    domains.clear();
    assert!(
        super::super::super::face_point::prepare(
            &foreign,
            &foreign.to_brep().unwrap(),
            &mut domains,
            FaceId(0),
            XYZ::new(points[1][0], points[1][1], points[1][2]),
            None,
        )
        .unwrap()
        .is_some(),
        "参考点确在另一Source真实Face trim内"
    );
    let change = apply(
        &active,
        points,
        [Some(&reference), None],
        [Some(DirectBodySpatialLineParameter::Face(first)), None],
    );
    assert_eq!(serde_json::to_vec(&active).unwrap(), active_before);
    assert_eq!(serde_json::to_vec(&foreign).unwrap(), foreign_before);
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (6, 5, 1)
    );
    assert_eq!(change.inserted_edges.len(), 1);
    assert!(change.evolution.modified.is_empty() && change.evolution.deleted.is_empty());
    keep(&active, &change.source);
    assert!(
        !change
            .source
            .vertices
            .iter()
            .any(|v| foreign.vertices.iter().any(|f| f.id == v.id))
    );
    for (id, point) in change.endpoint_vertices.iter().zip(points) {
        assert_eq!(
            change
                .source
                .vertices
                .iter()
                .find(|v| &v.id == id)
                .unwrap()
                .position,
            point
        );
    }
}
#[test]
fn one_true_cube_vertex_contacts_three_planes_without_selecting_one_face() {
    let mut n = 0;
    let mut ids = || {
        n += 1;
        format!("cube_contact_{n}")
    };
    let base = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            holes: &[],
            tolerance: 1.0e-5,
        },
        &mut ids,
    )
    .unwrap();
    let source = extrude_open_face(&base, &base.faces[0].id, 1., &mut ids)
        .unwrap()
        .source;
    let vertex = source
        .vertices
        .iter()
        .find(|v| v.position == [0.; 3])
        .unwrap();
    let reference = DirectBodyElementRef {
        kind: DirectBodyElementKind::Vertex,
        id: vertex.id.clone(),
    };
    let before = serde_json::to_vec(&source).unwrap();
    let change = apply(
        &source,
        [[0.; 3], [-1.; 3]],
        [Some(&reference), None],
        [None, None],
    );
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    assert_eq!(change.endpoint_vertices[0], reference.id);
    assert_eq!(
        (
            change.source.vertices.len(),
            change.source.edges.len(),
            change.source.faces.len()
        ),
        (9, 13, 6)
    );
    assert_eq!(change.source.faces, source.faces);
    assert_eq!(change.source.loops, source.loops);
    keep(&source, &change.source);
}
#[test]
fn interior_plane_crossing_and_foreign_face_key_reject_before_persistent_ids() {
    let active = native_face(0., "reject_active", ACTIVE);
    let foreign = native_face(1., "reject_foreign", FOREIGN);
    let before = serde_json::to_vec(&active).unwrap();
    let foreign_before = serde_json::to_vec(&foreign).unwrap();
    let wrong = face(&foreign);
    for bad_key in [false, true] {
        let mut calls = 0;
        let result = insert_spatial_line(
            &active,
            DirectBodySpatialLineRequest {
                points: if bad_key {
                    [[0.; 3], [0., 0., 1.]]
                } else {
                    [[0., 0., -1.], [0., 0., 1.]]
                },
                endpoint_references: [bad_key.then_some(&wrong), None],
                endpoint_parameters: [None, None],
                budget: Budget::default(),
            },
            &mut || {
                calls += 1;
                format!("rejected_{calls}")
            },
        );
        assert!(result.is_err());
        assert_eq!(calls, 0);
        if !bad_key {
            assert!(matches!(result, Err(Error::UnsupportedIntersection)));
        }
        assert_eq!(serde_json::to_vec(&active).unwrap(), before);
        assert_eq!(serde_json::to_vec(&foreign).unwrap(), foreign_before);
    }
}
