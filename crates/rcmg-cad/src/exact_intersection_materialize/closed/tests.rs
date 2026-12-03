//! 原三项闭链节点恢复回归，模块路径与断言保持。

use super::*;

#[test]
fn new_vertex_records_bounded_graph_curve_residual() {
    let mut topology = BRepTopology::new();
    let id = vertex(
        &mut topology,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.5e-6, 0.0, 0.0),
        crate::IntersectionEdgeId(0),
        true,
        1.0e-6,
        1.0e-6,
    )
    .expect("累计预算内的图节点残差应被局部顶点记录");
    assert_eq!(topology.vertices[id.0].tolerance, 1.5e-6);
}

#[test]
fn over_budget_graph_curve_residual_does_not_create_vertex() {
    let mut topology = BRepTopology::new();
    let result = vertex(
        &mut topology,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(4.0e-6, 0.0, 0.0),
        crate::IntersectionEdgeId(0),
        true,
        1.0e-6,
        1.0e-6,
    );
    assert!(result.is_err());
    assert!(topology.vertices.is_empty());
}

#[test]
fn reused_vertex_expands_only_its_local_tolerance() {
    let mut topology = BRepTopology::new();
    let existing = topology.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let reused = vertex(
        &mut topology,
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.5e-6, 0.0, 0.0),
        crate::IntersectionEdgeId(0),
        true,
        1.0e-6,
        1.0e-6,
    )
    .expect("既有顶点应消费其既有容差与本次操作容差");
    assert_eq!(reused, existing);
    assert_eq!(topology.vertices[existing.0].tolerance, 1.5e-6);
}

#[test]
fn closed_separator_orientation_is_independent_from_face_orientation() {
    let mut occurrences = [FaceSplitOccurrence {
        edge: OrientedEdge::reversed(rcmg_topo::EdgeId(0)),
        pcurve: rcmg_topo::ParametricCurve2D::CircularArc {
            center: [0.0, 0.0],
            radius: 2.0,
        },
        parameter_range: (0.0, core::f32::consts::TAU),
    }];

    orient_separator(&mut occurrences);

    assert_eq!(
        occurrences[0].edge.orientation,
        rcmg_topo::EdgeOrientation::Forward
    );
}
