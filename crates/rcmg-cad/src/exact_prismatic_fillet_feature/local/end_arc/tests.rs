//! 真曲线端点必须接触本次radius的真实Topo端口，不能仅让VertexId环闭合。
use super::*;
use rcmg_surface::PlaneSurface;
use rcmg_topo::tessellation::evaluate_curve;

#[test]
fn end_arc_center_tracks_requested_radius_instead_of_first_station_radius() {
    let geometry = FilletGeometry {
        axis: XYZ::new(0., 0., 1.),
        center_origin: XYZ::new(1.9999999, 1.9999999, 0.),
        interior_angle: core::f32::consts::FRAC_PI_2,
        source_start: XYZ::ZERO,
        source_end: XYZ::new(0., 0., 8.),
        first_inward: XYZ::new(1., 0., 0.),
        second_inward: XYZ::new(0., 1., 0.),
        bisector: XYZ::new(1., 1., 0.).normalize(),
    };
    for radius in [2., 4.] {
        let mut t = BRepTopology::new();
        let ring = t.add_loop(true);
        let face = t.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(
                XYZ::new(0., 0., 8.),
                XYZ::new(1., 0., 0.),
                XYZ::new(0., 1., 0.),
            )),
            ring,
        );
        let a = t.add_vertex(XYZ::new(radius, 0., 8.));
        let b = t.add_vertex(XYZ::new(0., radius, 8.));
        let id = add_end_arc(&mut t, face, &geometry, radius, a, b, 1e-5).unwrap();
        let edge = &t.edges[id.0];
        for (parameter, vertex) in [(edge.parameter_range.0, a), (edge.parameter_range.1, b)] {
            assert!(
                (evaluate_curve(&edge.curve, parameter) - t.vertices[vertex.0].point).length()
                    <= 1e-5
            );
        }
        assert!(
            ((edge.parameter_range.1 - edge.parameter_range.0).abs()
                - core::f32::consts::FRAC_PI_2)
                .abs()
                <= 1e-5
        );
    }
}
