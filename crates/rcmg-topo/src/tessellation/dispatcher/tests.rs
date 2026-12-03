use super::*;
use crate::{BRepPCurve, CurveGeometry, OrientedEdge, ParametricCurve2D};

#[test]
fn curve_extrusion_tessellation_does_not_depend_on_first_loop_edge() {
    let mut topology = BRepTopology::new();
    let points = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 3.0),
        XYZ::new(2.0, 0.0, 3.0),
        XYZ::new(2.0, 0.0, 0.0),
    ];
    let vertices = points.map(|point| topology.add_vertex(point));
    let loop_id = topology.add_loop(true);
    let edge_specs = [(0, 1, false), (1, 2, false), (3, 2, true), (3, 0, false)];
    for (start, end, reversed) in edge_specs {
        let edge = topology.add_edge(
            vertices[start],
            vertices[end],
            CurveGeometry::Line {
                start: points[start],
                end: points[end],
            },
            (0.0, 1.0),
        );
        topology.loops[loop_id.0].add_edge(if reversed {
            OrientedEdge::reversed(edge)
        } else {
            OrientedEdge::forward(edge)
        });
    }
    let face_id = topology.add_face(
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Line {
                start: points[0],
                end: points[3],
            },
            direction: XYZ::new(0.0, 0.0, 3.0),
        },
        loop_id,
    );
    let uv_edges = [
        ([0.0, 0.0], [0.0, 1.0]),
        ([0.0, 1.0], [1.0, 1.0]),
        ([1.0, 0.0], [1.0, 1.0]),
        ([1.0, 0.0], [0.0, 0.0]),
    ];
    for (edge_index, (start, end)) in uv_edges.into_iter().enumerate() {
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index,
            edge_id: topology.loops[loop_id.0].edges[edge_index].edge_id,
            curve: ParametricCurve2D::Line {
                origin: start,
                direction: [end[0] - start[0], end[1] - start[1]],
            },
            parameter_range: (0.0, 1.0),
        });
    }

    let triangles = tessellate_face(&topology, face_id, TessellationOptions::default())
        .expect("拉伸面必须按参数域而非首条边方向网格化");

    assert_eq!(triangles.len(), 2);
    assert!(triangles.iter().all(|triangle| {
        (triangle[1] - triangle[0])
            .cross(triangle[2] - triangle[0])
            .length()
            > 0.0
    }));
    let normal = (triangles[0][1] - triangles[0][0]).cross(triangles[0][2] - triangles[0][0]);
    assert!(
        normal.dot(XYZ::new(0.0, 1.0, 0.0)) > 0.0,
        "曲线原生参数方向不得覆盖 B-Rep 有效外环方向"
    );
}
