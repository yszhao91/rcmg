//! 固定独立几何夹具与逐位/容器身份见证，不调用求交器产生期望值。
use crate::*;
use alloc::{format, string::String, vec, vec::Vec};
use rcmg_core::XYZ;

pub(super) fn budget() -> EdgeSplitBudget {
    EdgeSplitBudget {
        max_input_elements: 1024,
        max_edges: 16,
        max_points: 64,
        max_new_vertices: 64,
        max_loop_occurrences: 128,
        max_pcurves: 128,
    }
}

pub(super) fn point(parameter: f32, slot: usize) -> EdgeSplitVertexPoint {
    EdgeSplitVertexPoint {
        parameter,
        vertex: EdgeSplitVertex::New(slot),
    }
}

pub(super) fn line(topology: &mut BRepTopology, first: XYZ<f32>, last: XYZ<f32>) -> EdgeId {
    let a = topology.add_vertex(first);
    let b = topology.add_vertex(last);
    topology.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: first,
            end: last,
        },
        (0.0, 1.0),
    )
}

pub(super) fn cross() -> BRepTopology {
    let mut t = BRepTopology::new();
    line(&mut t, XYZ::new(0.0, 1.0, 0.0), XYZ::new(2.0, 1.0, 0.0));
    line(&mut t, XYZ::new(1.0, 0.0, 0.0), XYZ::new(1.0, 2.0, 0.0));
    line(&mut t, XYZ::new(10.0, -0.0, 0.0), XYZ::new(11.0, -0.0, 0.0));
    t
}

pub(super) fn two_faces() -> BRepTopology {
    let mut t = BRepTopology::new();
    for p in [
        [-0.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
        [2.0, 2.0, 0.0],
        [0.0, 2.0, 0.0],
        [0.0, -2.0, 0.0],
        [2.0, -2.0, 0.0],
    ] {
        t.add_vertex(XYZ::new(p[0], p[1], p[2]));
    }
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (0, 4), (4, 5), (5, 1)] {
        t.add_edge(
            VertexId(a),
            VertexId(b),
            CurveGeometry::Line {
                start: t.vertices[a].point,
                end: t.vertices[b].point,
            },
            (0.0, 1.0),
        );
    }
    for edges in [
        vec![
            OrientedEdge::forward(EdgeId(0)),
            OrientedEdge::forward(EdgeId(1)),
            OrientedEdge::forward(EdgeId(2)),
            OrientedEdge::forward(EdgeId(3)),
        ],
        vec![
            OrientedEdge::forward(EdgeId(4)),
            OrientedEdge::forward(EdgeId(5)),
            OrientedEdge::forward(EdgeId(6)),
            OrientedEdge::reversed(EdgeId(0)),
        ],
    ] {
        let ring = t.add_loop(true);
        t.loops[ring.0].edges = edges;
        let face = t.add_face(
            SurfaceGeometry::Plane(rcmg_surface::PlaneSurface::new(
                XYZ::ZERO,
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
            )),
            ring,
        );
        for (index, item) in t.loops[ring.0].edges.clone().iter().enumerate() {
            let edge = &t.edges[item.edge_id.0];
            let CurveGeometry::Line { start, end } = edge.curve else {
                unreachable!()
            };
            t.add_pcurve(BRepPCurve {
                face_id: face,
                loop_id: ring,
                edge_index: index,
                edge_id: item.edge_id,
                curve: ParametricCurve2D::Line {
                    origin: [start.x, start.y],
                    direction: [end.x - start.x, end.y - start.y],
                },
                parameter_range: (0.0, 1.0),
            });
        }
    }
    t.validate().unwrap();
    t
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct Witness {
    text: String,
    bits: Vec<u32>,
    storage: Vec<(usize, usize, usize)>,
}

pub(super) fn witness(t: &BRepTopology) -> Witness {
    let mut bits = Vec::new();
    let mut xyz = |p: XYZ<f32>| bits.extend([p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]);
    for v in &t.vertices {
        xyz(v.point);
    }
    for e in &t.edges {
        if let CurveGeometry::Line { start, end } = e.curve {
            xyz(start);
            xyz(end);
        }
    }
    for v in &t.vertices {
        bits.push(v.tolerance.to_bits());
    }
    for e in &t.edges {
        bits.extend([e.parameter_range.0.to_bits(), e.parameter_range.1.to_bits()]);
    }
    for p in &t.pcurves {
        bits.extend([p.parameter_range.0.to_bits(), p.parameter_range.1.to_bits()]);
        if let ParametricCurve2D::Line { origin, direction } = p.curve {
            bits.extend(origin.into_iter().chain(direction).map(f32::to_bits));
        }
    }
    let mut storage = Vec::new();
    macro_rules! take {
        ($v:expr) => {
            storage.push(($v.as_ptr() as usize, $v.len(), $v.capacity()));
        };
    }
    take!(t.vertices);
    take!(t.edges);
    take!(t.loops);
    take!(t.faces);
    take!(t.shells);
    take!(t.solids);
    take!(t.pcurves);
    for ring in &t.loops {
        take!(ring.edges);
    }
    Witness {
        text: format!("{t:?}"),
        bits,
        storage,
    }
}
