//! 解析单位正方形参数面，长度采用夹具本地长度单位；无曲线采样 oracle。

use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, OrientedEdge, ParametricCurve2D, SurfaceGeometry,
};

pub fn square(offset: f32) -> BRepTopology {
    let mut topology = BRepTopology::new();
    let points = [
        [offset, 0.0],
        [offset + 1.0, 0.0],
        [offset + 1.0, 1.0],
        [offset, 1.0],
    ];
    let vertices = points.map(|p| topology.add_vertex(XYZ::new(p[0], p[1], 0.0)));
    let loop_id = topology.add_loop(true);
    let face_id = topology.add_face(SurfaceGeometry::Plane(PlaneSurface::xy()), loop_id);
    for index in 0..4 {
        let start = points[index];
        let next = (index + 1) % 4;
        let end = points[next];
        let edge_id = topology.add_edge(
            vertices[index],
            vertices[next],
            CurveGeometry::Line {
                start: XYZ::new(start[0], start[1], 0.0),
                end: XYZ::new(end[0], end[1], 0.0),
            },
            (0.0, 1.0),
        );
        topology.loops[loop_id.0]
            .edges
            .push(OrientedEdge::forward(edge_id));
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index: index,
            edge_id,
            curve: ParametricCurve2D::Line {
                origin: start,
                direction: [end[0] - start[0], end[1] - start[1]],
            },
            parameter_range: (0.0, 1.0),
        });
    }
    topology
}

pub fn translate_parameters(topology: &mut BRepTopology, distance: f32) {
    for pcurve in &mut topology.pcurves {
        let ParametricCurve2D::Line { origin, .. } = &mut pcurve.curve else {
            panic!("直线夹具")
        };
        origin[0] += distance;
    }
}
