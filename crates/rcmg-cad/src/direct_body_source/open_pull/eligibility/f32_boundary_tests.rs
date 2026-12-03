//! 真实Source只读资格及裸BRep兼容路径；不把通过前置门当完整推拉成功。
use super::*;
use crate::direct_body_source::{create_planar_face, imprint_planar_face, pull_direct_body_face};
use alloc::{format, vec};

fn partition() -> (DirectBodySource, String) {
    let mut serial = 0;
    let mut allocate = || {
        serial += 1;
        format!("overlap_boundary_{serial}")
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
    (split.source, split.primary_face)
}

#[test]
fn source_context_and_public_metric_certificate_keep_complete_hole_material() {
    let (source, face) = partition();
    let before = source.clone();
    let decoded = source.to_brep().unwrap();
    let selected = FaceId(decoded.index[&face].index);
    assert!(prepare(&decoded.topology, selected, source.tolerance).is_ok());
    assert!(
        decoded
            .certify_surface_face_pull(selected, source.tolerance)
            .is_ok()
    );
    // 公共裸BRep入口仍保原Metric/完整壳support语义，不冒充Source资格。
    assert!(certify_open_shell_face_pull(&decoded.topology, selected, source.tolerance).is_ok());
    assert_eq!(source, before);
}

#[test]
fn source_boundary_path_does_not_admit_other_curves_frames_or_bad_structure() {
    let (source, face) = partition();
    let decoded = source.to_brep().unwrap();
    let selected = FaceId(decoded.index[&face].index);
    let mut unsupported = decoded.topology.clone();
    // 目标以外的原壳边改Arc，也必须被全工作拓扑资格拒绝，不能只核目标Face枚举。
    unsupported.edges[0].curve = rcmg_topo::CurveGeometry::Arc {
        center: rcmg_core::XYZ::ZERO,
        radius: 1.,
        start_angle: 0.,
        end_angle: 1.,
    };
    assert!(matches!(
        prepare(&unsupported, selected, source.tolerance),
        Err(Error::UnsupportedGeometry(_))
    ));
    assert!(matches!(
        certify_open_shell_face_pull(&unsupported, selected, source.tolerance),
        Err(Error::UnsupportedGeometry(_))
    ));
    unsupported = decoded.topology.clone();
    unsupported.faces[0].surface = SurfaceGeometry::CurveExtrusion {
        profile: unsupported.edges[0].curve.clone(),
        direction: rcmg_core::XYZ::Z,
    };
    assert!(matches!(
        prepare(&unsupported, selected, source.tolerance),
        Err(Error::UnsupportedGeometry(_))
    ));
    for tolerance in [0., -1., f32::NAN, f32::INFINITY] {
        assert!(matches!(
            prepare(&decoded.topology, selected, tolerance),
            Err(Error::InvalidTolerance)
        ));
    }
    assert!(prepare(&decoded.topology, FaceId(usize::MAX), source.tolerance).is_err());
}

#[test]
fn full_native_source_and_original_distance_gates_still_precede_external_ids() {
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/direct_root_line_actual25_area_before.json"
    ))
    .unwrap();
    source.to_brep().unwrap();
    let mut invalid = source.clone();
    invalid.vertices[0].position[2] = 1.;
    assert!(invalid.to_brep().is_err());
    let before = serde_json::to_vec(&invalid).unwrap();
    let mut allocated = 0;
    assert!(
        pull_direct_body_face(&invalid, &invalid.faces[0].id, 1., &mut || {
            allocated += 1;
            format!("must_not_allocate_{allocated}")
        })
        .is_err()
    );
    assert_eq!(allocated, 0);
    assert_eq!(serde_json::to_vec(&invalid).unwrap(), before);
    let (simple, face) = partition();
    for distance in [0., simple.tolerance * 0.5, -simple.tolerance * 0.5] {
        assert!(matches!(
            pull_direct_body_face(&simple, &face, distance, &mut || {
                allocated += 1;
                format!("must_not_allocate_{allocated}")
            }),
            Err(Error::InvalidDistance)
        ));
    }
    assert_eq!(allocated, 0);
    assert_eq!(simple.faces.len(), 2);
    assert_eq!(simple.shells.len(), 1);
    assert_eq!(simple.solids, vec![]);
}

#[test]
fn actual_source33_shared_vertex_boundary_keeps_native_rows_and_rejects_no_phantom_overlap() {
    use crate::direct_body_source::{
        DirectBodyLineEditResult, DirectBodyRootLineRequest, insert_planar_root_line,
    };
    let source: DirectBodySource = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/direct_root_line_actual25_area_before.json"
    ))
    .unwrap();
    let mut serial = 0;
    let edit = insert_planar_root_line(
        &source,
        DirectBodyRootLineRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            start: [1075838974_u32, 880803840].map(f32::from_bits),
            end: [3217031170_u32, 0].map(f32::from_bits),
            endpoint_vertices: [None, Some("body_288a6eef-108d-4d85-be3f-68c8eb096fa5")],
        },
        Default::default(),
        &mut || {
            serial += 1;
            format!("stable_boundary_{serial}")
        },
    )
    .unwrap();
    let DirectBodyLineEditResult::Changed(edit) = edit else {
        panic!("原实际续笔必须Changed")
    };
    let source = edit.source;
    assert_eq!(
        (
            source.vertices.len(),
            source.edges.len(),
            source.faces.len()
        ),
        (33, 46, 14)
    );
    let top_edge = "body_e1a8eec6-298d-4a82-bc9d-67980b12b2f5";
    let matches = source
        .faces
        .iter()
        .filter(|face| {
            face.inner_loops.is_empty()
                && source
                    .loops
                    .iter()
                    .find(|ring| ring.id == face.outer_loop)
                    .unwrap()
                    .edges
                    .iter()
                    .any(|usage| usage.edge_id == top_edge)
        })
        .collect::<Vec<_>>();
    assert_eq!(
        matches.len(),
        1,
        "按原稳定共享边及环语义找原target，不能挑另一大面"
    );
    let selected = matches[0];
    let before = serde_json::to_vec(&source).unwrap();
    let decoded = source.to_brep().unwrap();
    let id = FaceId(decoded.index[&selected.id].index);
    let face = &decoded.topology.faces[id.0];
    assert_eq!(decoded.topology.loops[face.outer_loop.0].edges.len(), 8);
    let SurfaceGeometry::Plane(plane) = face.surface else {
        panic!()
    };
    let frame = PlanarCoordinates::try_new(plane, source.tolerance).unwrap();
    let sampled = ExactParameterFaceDomain::from_topology(&decoded.topology, id)
        .unwrap()
        .tessellate(PCurveDomainOptions {
            tolerance: frame.parameter_tolerance().unwrap(),
            max_depth: 12,
        })
        .unwrap();
    let mut work = |_| Ok::<(), ()>(());
    let stored = rcmg_topo::tessellation::tessellate_loop_with_work_and_boundary::<
        rcmg_mesh::CertifiedF32Boundary,
        _,
    >(
        &decoded.topology,
        face.outer_loop,
        rcmg_topo::TessellationOptions {
            chord_tolerance: source.tolerance,
            max_curve_depth: 12,
        },
        &mut work,
    )
    .unwrap();
    let stored_uv = stored
        .iter()
        .map(|&p| frame.project_point(p).unwrap())
        .collect::<Vec<_>>();
    assert_ne!(
        sampled.outer_points(),
        stored_uv.as_slice(),
        "真实输入必须含这次native入边求值差异"
    );
    for (point, usage) in stored
        .iter()
        .zip(&decoded.topology.loops[face.outer_loop.0].edges)
    {
        let edge = &decoded.topology.edges[usage.edge_id.0];
        let vertex = if usage.orientation == rcmg_topo::EdgeOrientation::Reversed {
            edge.end_vertex
        } else {
            edge.start_vertex
        };
        assert_eq!(
            [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()],
            [
                decoded.topology.vertices[vertex.0].point.x.to_bits(),
                decoded.topology.vertices[vertex.0].point.y.to_bits(),
                decoded.topology.vertices[vertex.0].point.z.to_bits()
            ]
        );
    }
    decoded
        .certify_surface_face_pull(id, source.tolerance)
        .unwrap();
    assert!(
        source
            .planar_vertex_parameters
            .as_ref()
            .is_some_and(|r| !r.is_empty())
    );
    assert!(
        source
            .planar_edge_parameters
            .as_ref()
            .is_some_and(|r| !r.is_empty())
    );
    assert_eq!(serde_json::to_vec(&source).unwrap(), before);
    source.to_brep().unwrap();
}
