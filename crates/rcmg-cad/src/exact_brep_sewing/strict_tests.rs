//! 显式跨输入谱系与同输入身份保持；不复制缝合/包含/几何算法。
use super::*;
use crate::api::modeling::direct::{
    DirectBodyPlane, PlanarFaceRequest, create_planar_face, imprint_planar_face,
};
use alloc::{format, vec, vec::Vec};
use rcmg_mesh::CertifiedF32Boundary;
use rcmg_topo::{BRepTopology, EdgeId, FaceId, SurfaceGeometry, VertexId};
mod actual_pull;
mod source33;

fn fixture() -> (BRepTopology, FaceId) {
    let mut count = 0;
    let mut allocate = || {
        count += 1;
        format!("seam-{count}")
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
        &[[1., 1.], [2., 1.], [2., 2.], [1., 2.]],
        &[],
        &mut allocate,
    )
    .unwrap();
    let decoded = split.source.to_brep().unwrap();
    let patch = FaceId(decoded.index[&split.primary_face].index);
    (decoded.topology, patch)
}

fn seam(topology: &BRepTopology, patch: FaceId, input: usize) -> BRepSewingSeams {
    let ring = &topology.loops[topology.faces[patch.0].outer_loop.0];
    let mut vertices = alloc::collections::BTreeSet::new();
    let mut edges = Vec::new();
    for usage in &ring.edges {
        let edge = &topology.edges[usage.edge_id.0];
        vertices.extend([edge.start_vertex, edge.end_vertex]);
        edges.push(((input, edge.id), (0, edge.id), true));
    }
    BRepSewingSeams {
        vertices: vertices
            .into_iter()
            .map(|id| ((input, id), (0, id)))
            .collect(),
        edges,
    }
}

fn options() -> ExactBRepSewingOptions {
    ExactBRepSewingOptions {
        create_solids: false,
        ..Default::default()
    }
}

#[test]
fn explicit_seam_shares_only_declared_elements_and_preserves_all_original_points() {
    let (topology, patch) = fixture();
    let inputs = [
        ExactBRepSewingInput {
            source_name: "outside",
            topology: &topology,
            faces: topology
                .faces
                .iter()
                .map(|f| f.id)
                .filter(|id| *id != patch)
                .collect(),
        },
        ExactBRepSewingInput {
            source_name: "patch",
            topology: &topology,
            faces: vec![patch],
        },
    ];
    let result = sew_brep_faces_with_boundary::<CertifiedF32Boundary>(
        &inputs,
        options(),
        &seam(&topology, patch, 1),
    )
    .unwrap();
    assert_eq!(
        (
            result.topology.vertices.len(),
            result.topology.edges.len(),
            result.topology.faces.len()
        ),
        (8, 8, 2)
    );
    assert_eq!(result.shells.len(), 1);
    assert!(!result.shells[0].closed);
    for (old, map) in &result.input_maps[1].edges {
        assert_eq!(map.target, result.input_maps[0].edges[old].target);
        assert!(map.same_parameter_direction);
    }
    for map in &result.input_maps {
        for (old, target) in &map.vertices {
            let a = topology.vertices[old.0].point;
            let b = result.topology.vertices[target.0].point;
            assert_eq!(
                [a.x, a.y, a.z].map(f32::to_bits),
                [b.x, b.y, b.z].map(f32::to_bits)
            );
        }
    }
}

#[test]
fn missing_foreign_noninjective_wrong_direction_and_bad_residual_seams_fail() {
    let (topology, patch) = fixture();
    let inputs = [
        ExactBRepSewingInput {
            source_name: "outside",
            topology: &topology,
            faces: topology
                .faces
                .iter()
                .map(|f| f.id)
                .filter(|id| *id != patch)
                .collect(),
        },
        ExactBRepSewingInput {
            source_name: "patch",
            topology: &topology,
            faces: vec![patch],
        },
    ];
    let valid = seam(&topology, patch, 1);
    for mode in 0..8 {
        let mut invalid = valid.clone();
        match mode {
            0 => {
                invalid.vertices.pop();
            }
            1 => invalid.edges[0].0.1 = EdgeId(usize::MAX),
            2 => invalid.vertices[1].1 = invalid.vertices[0].1,
            3 => invalid.edges[0].2 = false,
            4 => invalid.vertices[0].0.0 = 0,
            5 => invalid.vertices[0].0.1 = VertexId(0),
            6 => invalid.edges[0].0.1 = EdgeId(0),
            _ => invalid.edges[1].1 = invalid.edges[0].1,
        }
        assert!(
            matches!(
                sew_brep_faces_with_boundary::<CertifiedF32Boundary>(&inputs, options(), &invalid),
                Err(ExactBRepSewingError::InvalidCorrespondence)
            ),
            "mode={mode}"
        );
    }
    let mut displaced = topology.clone();
    let vertex = valid.vertices[0].0.1;
    displaced.vertices[vertex.0].point.x += 0.01;
    let inputs = [
        ExactBRepSewingInput {
            source_name: "outside",
            topology: &topology,
            faces: inputs[0].faces.clone(),
        },
        ExactBRepSewingInput {
            source_name: "patch",
            topology: &displaced,
            faces: vec![patch],
        },
    ];
    assert!(matches!(
        sew_brep_faces_with_boundary::<CertifiedF32Boundary>(&inputs, options(), &valid),
        Err(ExactBRepSewingError::InvalidCorrespondence)
    ));
}

#[test]
fn coincident_coordinates_without_declared_identity_do_not_join_inputs() {
    let (topology, patch) = fixture();
    let inputs = [
        ExactBRepSewingInput {
            source_name: "one",
            topology: &topology,
            faces: vec![patch],
        },
        ExactBRepSewingInput {
            source_name: "two",
            topology: &topology,
            faces: vec![patch],
        },
    ];
    let result = sew_brep_faces_with_boundary::<CertifiedF32Boundary>(
        &inputs,
        options(),
        &BRepSewingSeams::default(),
    )
    .unwrap();
    assert_eq!(result.shells.len(), 2);
    assert_eq!(
        (result.topology.vertices.len(), result.topology.edges.len()),
        (8, 8)
    );
    assert_ne!(
        result.input_maps[0].vertices.values().next(),
        result.input_maps[1].vertices.values().next()
    );
}

#[test]
fn explicit_three_face_join_keeps_real_nonmanifold_rejection() {
    let (topology, patch) = fixture();
    let inputs = ["one", "two", "three"].map(|source_name| ExactBRepSewingInput {
        source_name,
        topology: &topology,
        faces: vec![patch],
    });
    let mut aliases = seam(&topology, patch, 1);
    let third = seam(&topology, patch, 2);
    aliases.vertices.extend(third.vertices);
    aliases.edges.extend(third.edges);
    let mut chain = aliases.clone();
    for pair in &mut chain.vertices {
        if pair.0.0 == 2 {
            pair.1.0 = 1;
        }
    }
    for pair in &mut chain.edges {
        if pair.0.0 == 2 {
            pair.1.0 = 1;
        }
    }
    assert!(matches!(
        sew_brep_faces_with_boundary::<CertifiedF32Boundary>(&inputs, options(), &chain),
        Err(ExactBRepSewingError::InvalidCorrespondence)
    ));
    assert!(matches!(
        sew_brep_faces_with_boundary::<CertifiedF32Boundary>(&inputs, options(), &aliases),
        Err(ExactBRepSewingError::NonManifoldEdge { .. })
    ));
}

#[test]
fn strict_public_entry_rejects_nonfinite_and_degenerate_plane_frames() {
    let (topology, patch) = fixture();
    for mode in 0..4 {
        let mut invalid = topology.clone();
        let SurfaceGeometry::Plane(plane) = &mut invalid.faces[patch.0].surface else {
            unreachable!()
        };
        match mode {
            0 => plane.origin.x = f32::NAN,
            1 => plane.u_axis.x = f32::INFINITY,
            2 => plane.u_axis = rcmg_core::XYZ::ZERO,
            _ => plane.v_axis = plane.u_axis,
        }
        let inputs = [ExactBRepSewingInput {
            source_name: "invalid",
            topology: &invalid,
            faces: vec![patch],
        }];
        assert!(
            matches!(
                sew_brep_faces_with_boundary::<CertifiedF32Boundary>(
                    &inputs,
                    options(),
                    &BRepSewingSeams::default()
                ),
                Err(ExactBRepSewingError::InvalidBoundaryGeometry)
            ),
            "mode={mode}"
        );
    }
}
