use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{BRepTopology, CurveGeometry, OrientedEdge, SurfaceGeometry};

#[test]
fn degenerate_edge_does_not_create_non_manifold_adjacency() {
    let mut topology = BRepTopology::new();
    let vertex = topology.add_vertex(XYZ::ZERO);
    let edge = topology.add_edge(
        vertex,
        vertex,
        CurveGeometry::Line {
            start: XYZ::ZERO,
            end: XYZ::ZERO,
        },
        (0.0, 1.0),
    );
    topology.edges[edge.0].degenerate = true;
    for _ in 0..3 {
        let loop_id = topology.add_loop(true);
        topology.loops[loop_id.0].add_edge(OrientedEdge::forward(edge));
        topology.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(
                XYZ::ZERO,
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
            )),
            loop_id,
        );
    }

    assert!(super::edge_uses(&topology).expect("引用应有效").is_empty());
}
