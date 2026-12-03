//! 固定dyadic拓扑夹具；不实现求交或区域预期算法。
use crate::*;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
pub(super) fn plane(z: f32) -> SurfaceGeometry {
    SurfaceGeometry::Plane(PlaneSurface {
        origin: XYZ::new(0., 0., z),
        u_axis: XYZ::new(1., 0., 0.),
        v_axis: XYZ::new(0., 1., 0.),
    })
}
pub(super) fn square(
    t: &mut BRepTopology,
    a: [f32; 2],
    size: f32,
    z: f32,
) -> Vec<FaceSplitOccurrence> {
    let p = [
        [a[0], a[1]],
        [a[0] + size, a[1]],
        [a[0] + size, a[1] + size],
        [a[0], a[1] + size],
    ];
    let v = p.map(|q| t.add_vertex(XYZ::new(q[0], q[1], z)));
    (0..4)
        .map(|at| {
            let next = (at + 1) % 4;
            let a = t.vertices[v[at].0].point;
            let b = t.vertices[v[next].0].point;
            let direction = [(p[next][0] - p[at][0]) / 4., (p[next][1] - p[at][1]) / 4.];
            let e = t.add_edge(
                v[at],
                v[next],
                CurveGeometry::Line {
                    start: a - (b - a) * 0.5,
                    end: a - (b - a) * 0.25,
                },
                (2., 6.),
            );
            FaceSplitOccurrence {
                edge: OrientedEdge::forward(e),
                pcurve: ParametricCurve2D::Line {
                    origin: [p[at][0] - 2. * direction[0], p[at][1] - 2. * direction[1]],
                    direction,
                },
                parameter_range: (2., 6.),
            }
        })
        .collect()
}
pub(super) fn add_face(t: &mut BRepTopology, ring: &[FaceSplitOccurrence], z: f32) -> FaceId {
    let l = t.add_loop(true);
    t.loops[l.0].edges = ring.iter().map(|u| u.edge).collect();
    let f = t.add_face(plane(z), l);
    for (at, u) in ring.iter().enumerate() {
        t.add_pcurve(BRepPCurve {
            face_id: f,
            loop_id: l,
            edge_index: at,
            edge_id: u.edge.edge_id,
            curve: u.pcurve.clone(),
            parameter_range: u.parameter_range,
        });
    }
    f
}
pub(super) fn reversed(ring: &[FaceSplitOccurrence]) -> Vec<FaceSplitOccurrence> {
    ring.iter()
        .rev()
        .cloned()
        .map(|mut u| {
            u.edge.orientation = match u.edge.orientation {
                EdgeOrientation::Forward => EdgeOrientation::Reversed,
                EdgeOrientation::Reversed => EdgeOrientation::Forward,
            };
            u
        })
        .collect()
}
