//! 持久ID前的稠密声明准入；计划与原Codec共享相同Topo和表示关系约束。
use super::*;
use crate::direct_body_source::{DirectBodyPlane, DirectBodySourceError};
use alloc::vec;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, ParametricCurve2D};

fn plan() -> (BRepTopology, NativeParameterDraft) {
    let plane = DirectBodyPlane {
        origin: [3., 5., 7.],
        u_axis: [2., 0., 1.],
        v_axis: [0.25, 1., 0.5],
    };
    let xyz = |p: [f32; 3]| XYZ::new(p[0], p[1], p[2]);
    let point =
        |uv: [f32; 2]| xyz(plane.origin) + xyz(plane.u_axis) * uv[0] + xyz(plane.v_axis) * uv[1];
    let start = point([0.3, 0.7]);
    let end = point([0.8, 0.95]);
    let mut topology = BRepTopology::new();
    let a = topology.add_vertex(start);
    let b = topology.add_vertex(end);
    let edge = topology.add_edge(a, b, CurveGeometry::Line { start, end }, (0., 1.));
    (
        topology,
        NativeParameterDraft {
            plane,
            vertices: vec![(a, [0.3, 0.7]), (b, [0.8, 0.95])],
            edges: vec![(
                edge,
                ParametricCurve2D::Line {
                    origin: [0.3, 0.7],
                    direction: [0.5, 0.25],
                },
            )],
        },
    )
}

#[test]
fn true_oblique_native_draft_passes_final_family_validation_before_any_stable_names_exist() {
    let (topology, draft) = plan();
    certify_drafts(&topology, core::slice::from_ref(&draft), 1e-5).unwrap();
    assert_eq!((topology.vertices.len(), topology.edges.len()), (2, 1));
    assert_eq!((draft.vertices.len(), draft.edges.len()), (2, 1));
}

#[test]
fn false_uv_and_wrong_dense_vertex_are_typed_prepublication_failures() {
    let (topology, mut draft) = plan();
    draft.vertices[0].1[0] += 1.;
    assert!(matches!(
        certify_drafts(&topology, core::slice::from_ref(&draft), 1e-5),
        Err(DirectBodySourceError::InvalidNativeParameter(_))
    ));
    draft.vertices[0].0 = rcmg_topo::VertexId(99);
    assert!(matches!(
        certify_drafts(&topology, core::slice::from_ref(&draft), 1e-5),
        Err(DirectBodySourceError::InvalidNativeParameter(_))
    ));
    assert_eq!(topology.vertices.len(), 2);
}

#[test]
fn batch_preflight_keeps_original_topology_policy_and_rejects_same_frame_aliases() {
    let (mut topology, first) = plan();
    let (_, duplicate) = plan();
    assert!(matches!(
        certify_drafts(&topology, &[first, duplicate], 1e-5),
        Err(DirectBodySourceError::InvalidNativeParameter(_))
    ));
    let (_, draft) = plan();
    topology.edges[0].parameter_range = (1., 0.);
    assert!(matches!(
        certify_drafts(&topology, core::slice::from_ref(&draft), 1e-5),
        Err(DirectBodySourceError::TopologyValidation(_))
    ));
}

#[test]
fn shared_native_row_count_preflights_overflow_without_a_temporary_source() {
    assert_eq!(native_parameter_row_count(1, 2, 3).unwrap(), 6);
    assert_eq!(native_parameter_row_count(0, 0, 0).unwrap(), 0);
    assert!(matches!(
        native_parameter_row_count(usize::MAX, 1, 0),
        Err(DirectBodySourceError::InvalidNativeParameter(
            "native关联表计数溢出"
        ))
    ));
    assert!(matches!(
        native_parameter_row_count(1, 0, usize::MAX),
        Err(DirectBodySourceError::InvalidNativeParameter(
            "native关联表计数溢出"
        ))
    ));
}
