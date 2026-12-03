use super::nearest_boundary_projection;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeProjectionOptions, OrientedEdge, SurfaceGeometry,
};

#[test]
fn nearest_boundary_projection_skips_one_unprojectable_micro_edge() {
    let mut topology = BRepTopology::new();
    let start = XYZ::new(0.0, 0.0, 0.0);
    let end = XYZ::new(1.0, 0.0, 0.0);
    let start_vertex = topology.add_vertex(start);
    let end_vertex = topology.add_vertex(end);
    let curve = CurveGeometry::Line { start, end };
    let micro_edge = topology.add_edge(
        start_vertex,
        end_vertex,
        curve.clone(),
        (0.0, 1.0e-8),
    );
    let projectable_edge = topology.add_edge(start_vertex, end_vertex, curve, (0.0, 1.0));
    let boundary = topology.add_loop(true);
    topology.loops[boundary.0]
        .edges
        .extend([OrientedEdge::forward(micro_edge), OrientedEdge::reversed(projectable_edge)]);
    let face = topology.add_face(
        SurfaceGeometry::Plane(PlaneSurface::new(
            XYZ::ZERO,
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        )),
        boundary,
    );

    let projection = nearest_boundary_projection(
        &topology,
        face,
        XYZ::new(0.5, 0.25, 0.0),
        EdgeProjectionOptions::default(),
    )
    .unwrap();

    assert_eq!(projection.edge, projectable_edge);
    assert!((projection.parameter - 0.5).abs() <= 1.0e-6);
}
