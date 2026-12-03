//! 原缝合复用边也必须有typed证书，不能只从新建边provenance反推。
use super::*;
use crate::api::modeling::direct::{
    DirectBodyPlane, PlanarFaceRequest, create_planar_face, imprint_planar_face,
};
use crate::exact_brep_sewing::*;
use alloc::{format, vec};

#[test]
fn sewing_maps_include_reused_vertices_edges_loops_faces_and_parameter_domains() {
    let mut next = 0;
    let mut allocate = || {
        next += 1;
        format!("map-{next}")
    };
    let source = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [4., 0.], [4., 4.], [0., 4.]],
            holes: &[],
            tolerance: 1.0e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let split = imprint_planar_face(
        &source,
        &source.faces[0].id,
        &[[1.5, 1.5], [2.5, 1.5], [2.5, 2.5], [1.5, 2.5]],
        &[],
        &mut allocate,
    )
    .unwrap();
    let decoded = split.source.to_brep().unwrap();
    let patch = FaceId(decoded.index[&split.primary_face].index);
    let original = decoded
        .topology
        .faces
        .iter()
        .map(|face| face.id)
        .filter(|id| *id != patch)
        .collect();
    let result = sew_brep_faces(
        &[
            ExactBRepSewingInput {
                source_name: "outside",
                topology: &decoded.topology,
                faces: original,
            },
            ExactBRepSewingInput {
                source_name: "patch",
                topology: &decoded.topology,
                faces: vec![patch],
            },
        ],
        ExactBRepSewingOptions {
            create_solids: false,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(result.input_maps.len(), 2);
    let outside = &result.input_maps[0];
    let patch = &result.input_maps[1];
    assert_eq!(patch.edges.len(), 4);
    assert_eq!(patch.vertices.len(), 4);
    assert_eq!(patch.loops.len(), 1);
    assert_eq!(patch.faces.len(), 1);
    assert_eq!(result.topology.edges.len(), 8);
    for (source, actual) in &patch.edges {
        assert_eq!(actual.target, outside.edges[source].target);
        assert_eq!(
            actual.source_range,
            decoded.topology.edges[source.0].parameter_range
        );
        assert_eq!(
            actual.target_range,
            result.topology.edges[actual.target.0].parameter_range
        );
        assert!(actual.same_parameter_direction);
    }
    for (source, actual) in &patch.vertices {
        assert_eq!(actual, &outside.vertices[source]);
    }
    assert!(result.topology.solids.is_empty());
    assert!(!result.shells[0].closed);
}
