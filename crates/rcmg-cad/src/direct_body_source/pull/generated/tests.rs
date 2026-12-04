//! 真Circle/Extrude/Boolean候选上的retained root frontier保护，不构造另一作者或假面。
use super::*;
use crate::direct_body_source::{
    DirectBodyPlane, PlanarCircleRequest, create_planar_circle, extrude_open_face,
};
use alloc::format;
use rcmg_mesh::MetricBoundary;

#[test]
fn shared_frontier_vertex_keeps_the_original_valid_boolean_and_does_not_retire_user_root_geometry()
{
    let mut count = 0;
    let mut allocate = || {
        count += 1;
        format!("periodic-protected-{count}")
    };
    let circle = create_planar_circle(
        PlanarCircleRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            center: [0.; 2],
            radius: 2.,
            tolerance: 1e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let body = extrude_open_face(&circle, &circle.faces[0].id, 1., &mut allocate).unwrap();
    let source = body.source;
    let decoded = source.to_brep().unwrap();
    let selected = FaceId(
        index::locate(
            &decoded.index,
            &body.primary_face,
            DirectBodyElementKind::Face,
        )
        .unwrap(),
    );
    let prepared =
        profile::from_face::<MetricBoundary>(&source, &decoded.topology, selected).unwrap();
    let tool = extrude::build::<MetricBoundary>(
        &prepared,
        decoded.topology.faces[selected.0].orientation,
        0.5,
        source.tolerance,
    )
    .unwrap();
    let mut result = crate::exact_brep_boolean::execute_brep_boolean_preserving_partitions(
        &decoded.topology,
        &tool.topology,
        ExactBooleanOperation::Union,
        ExactAnalyticBooleanPipelineOptions {
            geometric_tolerance: source.tolerance,
            ..Default::default()
        },
    )
    .unwrap();
    canonical::family(&mut result.topology, source.tolerance, true).unwrap();
    assert_eq!(
        result.topology.faces.len(),
        4,
        "原Boolean候选必须真实包含本次两侧带"
    );
    let keep = source.vertices[decoded.topology.edges[decoded.topology.loops
        [decoded.topology.faces[selected.0].outer_loop.0]
        .edges[0]
        .edge_id
        .0]
        .start_vertex
        .0]
        .id
        .clone();
    let protected = [keep];
    let before = format!("{:?}", result.topology);
    let original = format!("{source:?}");
    let (after, healed) = run(
        result,
        Request {
            source: &source,
            target: &decoded.topology,
            selected,
            prepared: &prepared,
            tool: &tool,
            protected: &protected,
            distance: 0.5,
        },
    )
    .unwrap();
    assert_eq!(healed, None);
    assert_eq!(format!("{:?}", after.topology), before);
    assert_eq!(format!("{source:?}"), original);
    assert!(after.audit.unwrap().is_valid());
}
