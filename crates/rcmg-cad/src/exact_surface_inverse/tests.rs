use alloc::{vec, vec::Vec};

use rcmg_core::XYZ;
use rcmg_surface::RationalTriangularBezierSurface;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, OrientedEdge, ParametricCurve2D, SurfaceGeometry,
};

use super::{ExactSurfaceInverseOptions, project_point_to_face};
use crate::exact_surface_differential::{
    ExactSurfaceDifferentialOptions, evaluate_surface_differential,
};

#[test]
fn surface_geometry_triangle_supports_differential_and_projection() {
    let surface = RationalTriangularBezierSurface::polynomial(
        1,
        vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
        ],
    )
    .expect("仿射三角面应有效");
    let mut topology = BRepTopology::new();
    let vertices = [
        topology.add_vertex(XYZ::new(0.0, 0.0, 0.0)),
        topology.add_vertex(XYZ::new(1.0, 0.0, 0.0)),
        topology.add_vertex(XYZ::new(0.0, 1.0, 0.0)),
    ];
    let mut edges = Vec::new();
    for index in 0..3 {
        edges.push(topology.add_edge(
            vertices[index],
            vertices[(index + 1) % 3],
            CurveGeometry::Line {
                start: topology.vertices[vertices[index].0].point,
                end: topology.vertices[vertices[(index + 1) % 3].0].point,
            },
            (0.0, 1.0),
        ));
    }
    let loop_id = topology.add_loop(true);
    topology.loops[loop_id.0].edges = edges.iter().copied().map(OrientedEdge::forward).collect();
    let face_id = topology.add_face(SurfaceGeometry::RationalTriangularBezier(surface), loop_id);
    for (edge_index, (origin, direction)) in [
        ([0.0, 0.0], [1.0, 0.0]),
        ([1.0, 0.0], [-1.0, 1.0]),
        ([0.0, 1.0], [0.0, -1.0]),
    ]
    .into_iter()
    .enumerate()
    {
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index,
            edge_id: edges[edge_index],
            curve: ParametricCurve2D::Line { origin, direction },
            parameter_range: (0.0, 1.0),
        });
    }

    let frame = evaluate_surface_differential(
        &topology.faces[face_id.0].surface,
        [0.2, 0.3],
        ExactSurfaceDifferentialOptions::default(),
    )
    .expect("三角面必须通过统一解析微分接口");
    assert!((frame.point - XYZ::new(0.2, 0.3, 0.0)).length() <= 1.0e-6);
    assert!((frame.normal - XYZ::new(0.0, 0.0, 1.0)).length() <= 1.0e-6);

    let projected = project_point_to_face(
        &topology,
        face_id,
        XYZ::new(0.2, 0.3, 2.0),
        None,
        ExactSurfaceInverseOptions::default(),
    )
    .expect("三角面必须通过统一裁剪域投影接口");
    assert!((projected.uv[0] - 0.2).abs() <= 1.0e-5);
    assert!((projected.uv[1] - 0.3).abs() <= 1.0e-5);
    assert!((projected.point - XYZ::new(0.2, 0.3, 0.0)).length() <= 1.0e-5);
}
