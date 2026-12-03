//! 原公共拓扑/参数曲线/codec构造两个相邻面和两个真实孔，不造简化作者后门。
use super::*;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{BRepTopology, CurveGeometry, OrientedEdge, SurfaceGeometry};

pub(super) fn source(tilt: f32, holes: bool) -> (DirectBodySource, String) {
    let mut t = BRepTopology::new();
    for p in [
        [0., 0., 0.],
        [1., 0., 0.],
        [1., 1., 0.],
        [0., 1., 0.],
        [2., 0., tilt],
        [2., 1., tilt],
    ] {
        t.add_vertex(XYZ::new(p[0], p[1], p[2]));
    }
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (1, 4), (4, 5), (5, 2)] {
        t.add_edge(
            rcmg_topo::VertexId(a),
            rcmg_topo::VertexId(b),
            CurveGeometry::Line {
                start: t.vertices[a].point,
                end: t.vertices[b].point,
            },
            (0., 1.),
        );
    }
    let a = t.add_loop(true);
    t.loops[a.0].edges = [0, 1, 2, 3]
        .map(|i| OrientedEdge::forward(rcmg_topo::EdgeId(i)))
        .to_vec();
    let b = t.add_loop(true);
    t.loops[b.0].edges = alloc::vec![
        OrientedEdge::forward(rcmg_topo::EdgeId(4)),
        OrientedEdge::forward(rcmg_topo::EdgeId(5)),
        OrientedEdge::forward(rcmg_topo::EdgeId(6)),
        OrientedEdge::reversed(rcmg_topo::EdgeId(1))
    ];
    let first = t.add_face(SurfaceGeometry::Plane(PlaneSurface::xy()), a);
    let plane = if tilt == 0. {
        PlaneSurface {
            origin: XYZ::new(2., 0., 0.),
            u_axis: XYZ::new(0., 1., 0.),
            v_axis: XYZ::new(-1., 0., 0.),
        }
    } else {
        PlaneSurface {
            origin: XYZ::new(1., 0., 0.),
            u_axis: XYZ::new(1., 0., tilt),
            v_axis: XYZ::new(0., 1., 0.),
        }
    };
    let second = t.add_face(SurfaceGeometry::Plane(plane), b);
    if holes {
        for (face, x) in [(first, 0.25), (second, 1.25)] {
            let points = [[x, 0.25], [x, 0.75], [x + 0.5, 0.75], [x + 0.5, 0.25]].map(|p| {
                XYZ::new(
                    p[0],
                    p[1],
                    if face == second {
                        (p[0] - 1.) * tilt
                    } else {
                        0.
                    },
                )
            });
            let vertices = points.map(|p| t.add_vertex(p));
            let ring = t.add_loop(false);
            for i in 0..4 {
                let id = t.add_edge(
                    vertices[i],
                    vertices[(i + 1) % 4],
                    CurveGeometry::Line {
                        start: points[i],
                        end: points[(i + 1) % 4],
                    },
                    (0., 1.),
                );
                t.loops[ring.0].edges.push(OrientedEdge::forward(id));
            }
            t.faces[face.0].inner_loops.push(ring);
        }
    }
    let shell = t.add_shell(false);
    t.shells[shell.0].faces = alloc::vec![first, second];
    for face in [first, second] {
        let SurfaceGeometry::Plane(p) = t.faces[face.0].surface else {
            panic!()
        };
        crate::exact_planar_pcurve::populate_planar_face_pcurves(
            &mut t, face, p.origin, p.u_axis, p.v_axis, 1e-5,
        )
        .unwrap();
    }
    let mut id = 0;
    let source = DirectBodySource::from_brep(&t, 1e-5, &mut || {
        id += 1;
        alloc::format!("outer-join-{id}")
    })
    .unwrap();
    let edge = source.edges[1].id.clone();
    (source, edge)
}
