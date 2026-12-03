//! 真实周期面边界同一seam边两次出现，分别保留原生U参数分支。
use super::batch_fixture::budget;
use crate::*;
use alloc::vec;
use rcmg_core::XYZ;

#[test]
fn one_cylindrical_loop_repeated_seam_edge_preserves_each_pcurve_branch() {
    let mut t = BRepTopology::new();
    let a = t.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let b = t.add_vertex(XYZ::new(1.0, 0.0, 1.0));
    let seam = t.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: t.vertices[a.0].point,
            end: t.vertices[b.0].point,
        },
        (0.0, 1.0),
    );
    let tau = core::f32::consts::TAU;
    let circle = |z| CurveGeometry::CircularArc {
        center: XYZ::new(0.0, 0.0, z),
        normal: XYZ::new(0.0, 0.0, 1.0),
        reference_direction: XYZ::new(1.0, 0.0, 0.0),
        radius: 1.0,
        start_angle: 0.0,
        end_angle: tau,
    };
    let top = t.add_edge(b, b, circle(1.0), (0.0, tau));
    let bottom = t.add_edge(a, a, circle(0.0), (0.0, tau));
    let ring = t.add_loop(true);
    t.loops[ring.0].edges = vec![
        OrientedEdge::forward(seam),
        OrientedEdge::forward(top),
        OrientedEdge::reversed(seam),
        OrientedEdge::reversed(bottom),
    ];
    let face = t.add_face(
        SurfaceGeometry::Cylinder(rcmg_surface::CylindricalSurface::z_axis(1.0)),
        ring,
    );
    for (edge_index, edge_id, origin, direction, range) in [
        (0, seam, [0.0, 0.0], [0.0, 1.0], (0.0, 1.0)),
        (1, top, [0.0, 1.0], [1.0, 0.0], (0.0, tau)),
        (2, seam, [tau, 0.0], [0.0, 1.0], (0.0, 1.0)),
        (3, bottom, [0.0, 0.0], [1.0, 0.0], (0.0, tau)),
    ] {
        t.add_pcurve(BRepPCurve {
            face_id: face,
            loop_id: ring,
            edge_index,
            edge_id,
            curve: ParametricCurve2D::Line { origin, direction },
            parameter_range: range,
        });
    }
    t.validate().unwrap();
    let cuts = [
        EdgeSplitVertexPoint {
            parameter: 0.75,
            vertex: EdgeSplitVertex::New(0),
        },
        EdgeSplitVertexPoint {
            parameter: 0.25,
            vertex: EdgeSplitVertex::New(1),
        },
    ];
    split_brep_edges(
        &mut t,
        &[EdgeSplitRequest {
            edge: seam,
            points: &cuts,
        }],
        &[XYZ::new(1.0, 0.0, 0.75), XYZ::new(1.0, 0.0, 0.25)],
        1e-5,
        budget(),
    )
    .unwrap();
    assert_eq!(
        t.loops[ring.0].edges,
        vec![
            OrientedEdge::forward(seam),
            OrientedEdge::forward(EdgeId(3)),
            OrientedEdge::forward(EdgeId(4)),
            OrientedEdge::forward(top),
            OrientedEdge::reversed(EdgeId(4)),
            OrientedEdge::reversed(EdgeId(3)),
            OrientedEdge::reversed(seam),
            OrientedEdge::reversed(bottom)
        ]
    );
    assert_eq!(t.pcurves.len(), 8);
    for (index, u) in [(0, 0.0), (1, 0.0), (2, 0.0), (4, tau), (5, tau), (6, tau)] {
        let p = t.pcurve(face, ring, index).unwrap();
        assert_eq!(p.curve.evaluate(p.parameter_range.0).unwrap()[0], u);
        assert_eq!(p.parameter_range, t.edges[p.edge_id.0].parameter_range);
    }
    t.validate().unwrap();
}
