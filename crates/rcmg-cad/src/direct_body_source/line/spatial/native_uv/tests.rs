//! 原真实CAD斜面混合Vertex/Face见证；stored XYZ、声明UV和所有旧身份不能重建替换。
use super::super::*;
use crate::direct_body_source::*;
use alloc::format;

const OLD_BITS: [u32; 3] = [1079194419, 1085695590, 1089103463];
const NEXT_BITS: [u32; 3] = [1082654720, 1085695590, 1090099610];
const NEXT_UV: [f32; 2] = [1.25, 0.7];

fn fixture() -> (DirectBodySource, DirectBodyPlane, String) {
    let plane = DirectBodyPlane {
        origin: [3., 5., 7.],
        u_axis: [1., 0., 0.5],
        v_axis: [0., 1., 0.25],
    };
    let mut n = 0;
    let mut allocate = || {
        n += 1;
        format!("native-session-{n}")
    };
    let initial = create_planar_face(
        PlanarFaceRequest {
            plane,
            outer: &[[0., 0.], [2., 0.], [2., 2.], [0., 2.]],
            holes: &[],
            tolerance: 1.0e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(change) = insert_planar_root_line(
        &initial,
        DirectBodyRootLineRequest {
            plane,
            start: [0.1, 0.1],
            end: [0.3, 0.7],
            endpoint_vertices: [None, None],
        },
        Budget::default(),
        &mut allocate,
    )
    .unwrap() else {
        panic!("原公开RootLine发布真实V4来源")
    };
    (change.source, plane, change.endpoint_vertices[1].clone())
}

#[test]
fn real_oblique_vertex_and_face_mix_native_evidence_without_xyz_reconstruction() {
    let (source, plane, vertex) = fixture();
    let frozen = serde_json::to_vec(&source).unwrap();
    let decoded = source.to_brep().unwrap();
    let old = source.vertices.iter().find(|v| v.id == vertex).unwrap();
    assert_eq!(old.position.map(f32::to_bits), OLD_BITS);
    let as_xyz = |p: [f32; 3]| XYZ::new(p[0], p[1], p[2]);
    assert!(
        !rcmg_geometry::plane_frame_relation::point_on_plane_support_f32(
            [plane.origin, plane.u_axis, plane.v_axis].map(as_xyz),
            as_xyz(old.position),
        )
        .unwrap(),
        "同原CAD首红：stored点合法，但并非严格数学Plane表达式"
    );
    let handle = decoded.native_parameters.plane_index(plane).unwrap();
    let old_slot = source.vertices.iter().position(|v| v.id == vertex).unwrap();
    assert_eq!(
        decoded
            .native_parameters
            .vertex_uv(handle, VertexId(old_slot)),
        Some([0.3, 0.7])
    );
    let face = DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: source.faces[0].id.clone(),
    };
    let reference = DirectBodyElementRef {
        kind: DirectBodyElementKind::Vertex,
        id: vertex.clone(),
    };
    let points = [old.position, NEXT_BITS.map(f32::from_bits)];
    // 原真实次点XYZ取trace位型，不用理想UV改写；原Face eval/trim仍须自行核验。
    for reversed in [false, true] {
        let mut points = points;
        let mut refs = [Some(&reference), Some(&face)];
        let mut parameters = [None, Some(DirectBodySpatialLineParameter::Face(NEXT_UV))];
        if reversed {
            points.reverse();
            refs.reverse();
            parameters.reverse();
        }
        let mut n = 0;
        let DirectBodyLineEditResult::Changed(change) = insert_spatial_line(
            &source,
            DirectBodySpatialLineRequest {
                points,
                endpoint_references: refs,
                endpoint_parameters: parameters,
                budget: Budget::default(),
            },
            &mut || {
                n += 1;
                format!("mixed_new_{n}")
            },
        )
        .unwrap() else {
            panic!("真实原Vertex续至同Face：一条新边")
        };
        assert!(n > 0);
        assert_eq!(serde_json::to_vec(&source).unwrap(), frozen);
        super::super::tests::preserve(&source, &change.source);
        assert_eq!(change.source.faces, source.faces);
        assert_eq!(change.source.loops, source.loops);
        assert_eq!(change.source.pcurves, source.pcurves);
        assert_eq!(change.source.plane_supports, source.plane_supports);
        assert_eq!(change.source.vertices.len(), source.vertices.len() + 1);
        assert_eq!(change.source.edges.len(), source.edges.len() + 1);
        assert_eq!(change.inserted_edges.len(), 1);
        assert!(change.primary_face.is_none());
        assert!(change.evolution.modified.is_empty() && change.evolution.deleted.is_empty());
        let old_side = usize::from(reversed);
        assert_eq!(change.endpoint_vertices[old_side], vertex);
        for (id, point) in change.endpoint_vertices.iter().zip(points) {
            let actual = change.source.vertices.iter().find(|v| &v.id == id).unwrap();
            assert_eq!(actual.position.map(f32::to_bits), point.map(f32::to_bits));
        }
        let new_id = &change.endpoint_vertices[1 - old_side];
        let after = change.source.to_brep().unwrap();
        let new_slot = change
            .source
            .vertices
            .iter()
            .position(|v| &v.id == new_id)
            .unwrap();
        let handle = after.native_parameters.plane_index(plane).unwrap();
        assert_eq!(
            after
                .native_parameters
                .vertex_uv(handle, VertexId(old_slot)),
            Some([0.3, 0.7])
        );
        assert_eq!(
            after
                .native_parameters
                .vertex_uv(handle, VertexId(new_slot)),
            Some(NEXT_UV)
        );
        let roots = change.source.roots.as_ref().unwrap();
        assert!(
            source
                .roots
                .as_ref()
                .unwrap()
                .iter()
                .all(|r| roots.contains(r))
        );
    }
}

#[test]
fn mixed_native_selection_cannot_authorize_wrong_face_parameter_or_changed_old_key_position() {
    let (source, _, vertex) = fixture();
    let frozen = serde_json::to_vec(&source).unwrap();
    let reference = DirectBodyElementRef {
        kind: DirectBodyElementKind::Vertex,
        id: vertex,
    };
    let face = DirectBodyElementRef {
        kind: DirectBodyElementKind::Face,
        id: source.faces[0].id.clone(),
    };
    for changed_vertex in [false, true] {
        let mut points = [OLD_BITS.map(f32::from_bits), NEXT_BITS.map(f32::from_bits)];
        if changed_vertex {
            points[0][0] = f32::from_bits(OLD_BITS[0] + 1);
        }
        let uv = if changed_vertex { NEXT_UV } else { [1.25, 1.7] };
        let mut allocated = 0;
        assert!(
            insert_spatial_line(
                &source,
                DirectBodySpatialLineRequest {
                    points,
                    endpoint_references: [Some(&reference), Some(&face)],
                    endpoint_parameters: [None, Some(DirectBodySpatialLineParameter::Face(uv))],
                    budget: Budget::default(),
                },
                &mut || {
                    allocated += 1;
                    format!("reject_{allocated}")
                },
            )
            .is_err()
        );
        assert_eq!(allocated, 0);
        assert_eq!(serde_json::to_vec(&source).unwrap(), frozen);
    }
}
