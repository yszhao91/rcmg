//! 仅构造演示作者输入；世界坐标m、平面native UV无量纲，原拓扑身份不重建。
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, ExactParameterLoop, FaceId, LoopId, OrientedEdge,
    OrientedPCurveSegment, ParametricCurve2D, SurfaceGeometry,
};

pub(super) fn rectangle([left, bottom, right, top]: [f32; 4]) -> ExactParameterLoop {
    let points = [[left, bottom], [right, bottom], [right, top], [left, top]];
    ExactParameterLoop {
        segments: (0..4)
            .map(|i| {
                let a = points[i];
                let b = points[(i + 1) % 4];
                OrientedPCurveSegment {
                    curve: ParametricCurve2D::Line {
                        origin: a,
                        direction: [b[0] - a[0], b[1] - a[1]],
                    },
                    parameter_range: (0., 1.),
                    reversed: false,
                }
            })
            .collect(),
    }
}

pub(super) fn build(
    plane: PlaneSurface,
    point_uv: [f32; 2],
) -> Result<(BRepTopology, FaceId), String> {
    let mut topology = BRepTopology::new();
    let outer = topology.add_loop(true);
    let face = topology.add_face(SurfaceGeometry::Plane(plane), outer);
    add_polygon(
        &mut topology,
        face,
        outer,
        plane,
        &[[0., 0.], [2., 0.], [2., 1.], [0., 1.]],
    )?;
    let hole = topology.add_loop(false);
    topology.faces[face.0].inner_loops.push(hole);
    add_polygon(
        &mut topology,
        face,
        hole,
        plane,
        &[[0.8, 0.4], [0.8, 0.6], [1., 0.6], [1., 0.4]],
    )?;
    let point_loop = topology.add_loop(false);
    topology.faces[face.0].inner_loops.push(point_loop);
    let point = plane.evaluate(point_uv[0], point_uv[1]);
    if [point.x, point.y, point.z]
        .into_iter()
        .any(|v| !v.is_finite())
    {
        return Err("世界Frame变换超出f32可表示范围".into());
    }
    let vertex = topology.add_vertex(point);
    // 本输入本身为常点直线，确实无面积；不靠小尺寸/容差推断退化资格。
    let edge = topology.add_edge(
        vertex,
        vertex,
        CurveGeometry::Line {
            start: point,
            end: point,
        },
        (0., 1.),
    );
    topology.edges[edge.0].degenerate = true;
    topology.loops[point_loop.0]
        .edges
        .push(OrientedEdge::forward(edge));
    topology.add_pcurve(BRepPCurve {
        face_id: face,
        loop_id: point_loop,
        edge_index: 0,
        edge_id: edge,
        curve: ParametricCurve2D::Nurbs {
            degree: 1,
            control_points: vec![point_uv; 2],
            weights: vec![1.; 2],
            knots: vec![0., 0., 1., 1.],
        },
        parameter_range: (0., 1.),
    });
    topology
        .validate()
        .map_err(|e| format!("原拓扑无效: {e:?}"))?;
    Ok((topology, face))
}

fn add_polygon(
    topology: &mut BRepTopology,
    face: FaceId,
    loop_id: LoopId,
    plane: PlaneSurface,
    uv: &[[f32; 2]],
) -> Result<(), String> {
    let vertices = uv
        .iter()
        .map(|&[u, v]| {
            let point = plane.evaluate(u, v);
            if [point.x, point.y, point.z]
                .into_iter()
                .any(|v| !v.is_finite())
            {
                return Err("世界Frame变换超出f32可表示范围".to_string());
            }
            Ok(topology.add_vertex(point))
        })
        .collect::<Result<Vec<_>, _>>()?;
    for i in 0..uv.len() {
        let j = (i + 1) % uv.len();
        let a = vertices[i];
        let b = vertices[j];
        let edge = topology.add_edge(
            a,
            b,
            CurveGeometry::Line {
                start: topology.vertices[a.0].point,
                end: topology.vertices[b.0].point,
            },
            (0., 1.),
        );
        topology.loops[loop_id.0]
            .edges
            .push(OrientedEdge::forward(edge));
        topology.add_pcurve(BRepPCurve {
            face_id: face,
            loop_id,
            edge_index: i,
            edge_id: edge,
            curve: ParametricCurve2D::Line {
                origin: uv[i],
                direction: [uv[j][0] - uv[i][0], uv[j][1] - uv[i][1]],
            },
            parameter_range: (0., 1.),
        });
    }
    Ok(())
}
