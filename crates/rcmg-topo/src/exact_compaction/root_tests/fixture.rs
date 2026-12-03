//! 原显式roots测试夹具原样拆出；不新增几何算法或放宽断言。
use super::*;
use crate::{BRepPCurve, CurveGeometry, FaceId, OrientedEdge, ParametricCurve2D, SurfaceGeometry};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

pub(super) fn triangle(t: &mut BRepTopology, z: f32) -> FaceId {
    let points = [[0., 0.], [2., 0.], [0., 2.]];
    let vertices = points.map(|p| t.add_vertex(XYZ::new(p[0], p[1], z)));
    let ring = t.add_loop(true);
    let face = t.add_face(
        SurfaceGeometry::Plane(PlaneSurface {
            origin: XYZ::new(0., 0., z),
            u_axis: XYZ::new(1., 0., 0.),
            v_axis: XYZ::new(0., 1., 0.),
        }),
        ring,
    );
    for at in 0..3 {
        let next = (at + 1) % 3;
        let edge = t.add_edge(
            vertices[at],
            vertices[next],
            CurveGeometry::Line {
                start: t.vertices[vertices[at].0].point,
                end: t.vertices[vertices[next].0].point,
            },
            (0., 1.),
        );
        t.loops[ring.0].add_edge(OrientedEdge::forward(edge));
        t.add_pcurve(BRepPCurve {
            face_id: face,
            loop_id: ring,
            edge_index: at,
            edge_id: edge,
            curve: ParametricCurve2D::Line {
                origin: points[at],
                direction: [
                    points[next][0] - points[at][0],
                    points[next][1] - points[at][1],
                ],
            },
            parameter_range: (0., 1.),
        });
    }
    face
}

pub(super) fn fixture() -> (BRepTopology, Vec<ExactTopologyEntity>) {
    use ExactTopologyEntity as E;
    let mut t = BRepTopology::new();
    t.add_vertex(XYZ::new(-7., 8., 9.)); // 明确不在本次roots中的旧临时元素。
    let first = triangle(&mut t, 0.);
    let other_plane = triangle(&mut t, 4.);
    let a = t.add_vertex(XYZ::new(7., 0., 1.));
    let b = t.add_vertex(XYZ::new(8., 0., 1.));
    let wire = t.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: t.vertices[a.0].point,
            end: t.vertices[b.0].point,
        },
        (0., 1.),
    );
    let point = t.add_vertex(XYZ::new(9., 0., 2.));
    t.vertices[point.0].tolerance = 0.125;
    (
        t,
        vec![
            E::Face(first),
            E::Edge(wire),
            E::Vertex(point),
            E::Face(other_plane),
        ],
    )
}
