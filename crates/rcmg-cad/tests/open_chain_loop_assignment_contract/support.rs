//! 正方形每边16个单位段，孔为解析矩形；UV与XY数值相同，均为夹具本地单位。

use rcmg_cad::{
    ExactAnalyticSurface, ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine,
    ExactLoopAssignmentError, FaceIntersectionChain, IntersectionComponentKind,
    IntersectionFaceRef, IntersectionMaterializeOptions, IntersectionOperand,
    build_face_intersection_chain, plan_open_chain_second_inner_loops,
};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, FaceId, LoopId, OrientedEdge, ParametricCurve2D,
    SurfaceGeometry, VertexId,
};

pub const DISJOINT_HOLES: [[[f32; 2]; 2]; 2] =
    [[[10.0, 3.0], [12.0, 5.0]], [[3.0, 10.0], [5.0, 12.0]]];

#[derive(Clone)]
pub struct Fixture {
    pub topology: BRepTopology,
    pub graph: ExactIntersectionGraph,
    pub chain: FaceIntersectionChain,
    pub start: VertexId,
    pub end: VertexId,
}

impl Fixture {
    pub fn new(holes: [[[f32; 2]; 2]; 2], reversed: bool) -> Self {
        let mut topology = BRepTopology::new();
        let outer = topology.add_loop(true);
        let face_id = topology.add_face(SurfaceGeometry::Plane(PlaneSurface::xy()), outer);
        let mut boundary = Vec::with_capacity(64);
        for side in 0..4 {
            for step in 0..16 {
                let step = step as f32;
                boundary.push(match side {
                    0 => [step, 0.0],
                    1 => [16.0, step],
                    2 => [16.0 - step, 16.0],
                    3 => [0.0, 16.0 - step],
                    _ => unreachable!(),
                });
            }
        }
        append_ring(&mut topology, face_id, outer, &boundary);
        for [low, high] in holes {
            let loop_id = topology.add_loop(false);
            topology.faces[face_id.0].inner_loops.push(loop_id);
            // 内环CW，所有真实边均有对应p-curve和独立原来源。
            append_ring(
                &mut topology,
                face_id,
                loop_id,
                &[low, [low[0], high[1]], high, [high[0], low[1]]],
            );
        }
        topology.validate().unwrap();
        let (start, end) = if reversed {
            (VertexId(32), VertexId(0))
        } else {
            (VertexId(0), VertexId(32))
        };
        let from = topology.vertices[start.0].point;
        let to = topology.vertices[end.0].point;
        let face = IntersectionFaceRef {
            operand: IntersectionOperand::Target,
            face_id,
        };
        let mut graph = ExactIntersectionGraph::new(1.0e-6).unwrap();
        let edge = graph
            .add_segment(
                ExactIntersectionCurve3::Line(ExactLine {
                    origin: from,
                    direction: to - from,
                }),
                (0.0, 1.0),
                face,
                IntersectionFaceRef {
                    operand: IntersectionOperand::Tool(0),
                    face_id: FaceId(0),
                },
                String::from("open-diagonal-original-boundary"),
            )
            .unwrap();
        let chain = build_face_intersection_chain(&graph, face, &[edge]).unwrap();
        assert_eq!(chain.kind, IntersectionComponentKind::OpenChain);
        Self {
            topology,
            graph,
            chain,
            start,
            end,
        }
    }

    pub fn plan(
        &self,
        options: IntersectionMaterializeOptions,
    ) -> Result<Vec<LoopId>, ExactLoopAssignmentError> {
        plan_open_chain_second_inner_loops(
            &self.topology,
            &self.graph,
            &self.chain,
            ExactAnalyticSurface::Plane(PlaneSurface::xy()),
            self.start,
            self.end,
            options,
        )
    }
}

fn append_ring(topology: &mut BRepTopology, face: FaceId, ring: LoopId, points: &[[f32; 2]]) {
    let vertices = points
        .iter()
        .map(|p| topology.add_vertex(XYZ::new(p[0], p[1], 0.0)))
        .collect::<Vec<_>>();
    for (index, &start) in points.iter().enumerate() {
        let next = (index + 1) % points.len();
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
        topology.loops[ring.0]
            .edges
            .push(OrientedEdge::forward(edge_id));
        topology.add_pcurve(BRepPCurve {
            face_id: face,
            loop_id: ring,
            edge_index: index,
            edge_id,
            curve: ParametricCurve2D::Line {
                origin: start,
                direction: [end[0] - start[0], end[1] - start[1]],
            },
            parameter_range: (0.0, 1.0),
        });
    }
}
