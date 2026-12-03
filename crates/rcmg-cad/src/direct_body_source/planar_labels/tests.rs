//! 同一原图、多来源代表换序和镜像Frame；不拿coverage自己的DSU作独立oracle。
use super::*;
use crate::constraints::ParametricCurve;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::planar_arrangement::{
    PlanarArrangementCache, PlanarArrangementOptions, PlanarConnectionError,
    PlanarConnectionPolicy, PlanarCurveInput, PlanarLineInput,
};
use rcmg_topo::{CurveGeometry, FaceOrientation, OrientedEdge, SurfaceGeometry};
fn rectangle(points: [[f32; 2]; 4]) -> BRepTopology {
    let mut t = BRepTopology::new();
    for p in points {
        t.add_vertex(XYZ::new(p[0], p[1], 0.));
    }
    let ring = t.add_loop(true);
    for (at, p) in points.iter().enumerate() {
        let a = XYZ::new(p[0], p[1], 0.);
        let next = points[(at + 1) % points.len()];
        let b = XYZ::new(next[0], next[1], 0.);
        let e = t.add_edge(
            VertexId(at),
            VertexId((at + 1) % 4),
            CurveGeometry::Line { start: a, end: b },
            (0., 1.),
        );
        t.loops[ring.0].edges.push(OrientedEdge::forward(e));
    }
    t.add_face(
        SurfaceGeometry::Plane(PlaneSurface {
            origin: XYZ::new(0., 0., 0.),
            u_axis: XYZ::new(1., 0., 0.),
            v_axis: XYZ::new(0., 1., 0.),
        }),
        ring,
    );
    t
}
#[derive(Clone)]
struct Keys(BTreeMap<usize, [Option<usize>; 2]>);
impl PlanarConnectionPolicy<usize, ParametricCurve> for Keys {
    type EndpointKey = usize;
    const CERTIFIED_LINES: bool = true;
    fn max_ports(&self) -> usize {
        1024
    }
    fn project_line(
        &self,
        id: &usize,
        c: &ParametricCurve,
    ) -> Result<PlanarLineInput<usize>, PlanarConnectionError> {
        let ParametricCurve::Line { start, end } = c else {
            return Err(PlanarConnectionError::Uncertified);
        };
        Ok(PlanarLineInput {
            points: [[start.x, start.y], [end.x, end.y]],
            endpoint_keys: self.0[id],
        })
    }
}
#[test]
fn operand_wall_uses_true_source_not_shared_representative_under_mirror_and_reversed_sense() {
    for swapped in [false, true] {
        for mirror in [false, true] {
            for reversed in [false, true] {
                let mut old = rectangle([[0., 0.], [2., 0.], [2., 1.], [0., 1.]]);
                let mut new = rectangle([[0., 0.], [1., 0.], [1., 0.25], [0., 0.25]]);
                if reversed {
                    old.faces[0].orientation = FaceOrientation::Reversed;
                    new.faces[0].orientation = FaceOrientation::Reversed;
                }
                let uv = |t: &BRepTopology, v: VertexId| {
                    [
                        t.vertices[v.0].point.x,
                        t.vertices[v.0].point.y * if mirror { -1. } else { 1. },
                    ]
                };
                let mut inputs = Vec::new();
                let mut keys = BTreeMap::new();
                let offsets = if swapped { [4, 0] } else { [0, 4] };
                for (slot, t) in [&old, &new].into_iter().enumerate() {
                    for e in &t.edges {
                        let a = uv(t, e.start_vertex);
                        let b = uv(t, e.end_vertex);
                        let key = |v: VertexId| if slot == 0 || v.0 == 0 { v.0 } else { v.0 + 4 };
                        let id = offsets[slot] + e.id.0;
                        keys.insert(id, [Some(key(e.start_vertex)), Some(key(e.end_vertex))]);
                        inputs.push(PlanarCurveInput {
                            source_id: id,
                            curve: ParametricCurve::Line {
                                start: XYZ::new(a[0], a[1], 0.),
                                end: XYZ::new(b[0], b[1], 0.),
                            },
                        });
                    }
                }
                let cache = PlanarArrangementCache::build_with_connections(
                    inputs,
                    PlanarArrangementOptions::default(),
                    Keys(keys),
                );
                let graph = cache.arrangement();
                assert_eq!(
                    (graph.nodes.len(), graph.half_edges.len(), graph.faces.len()),
                    (7, 16, 2)
                );
                assert_eq!(graph.open_components, 1);
                assert!(
                    graph
                        .nodes
                        .iter()
                        .all(|n| matches!(n.outgoing.len(), 2 | 3))
                );
                assert_eq!(
                    graph.nodes.iter().filter(|n| n.outgoing.len() == 3).count(),
                    2
                );
                assert_eq!(graph.diagnostics.len(), 1);
                let diagnostic = &graph.diagnostics[0];
                assert_eq!(
                    diagnostic.code,
                    rcmg_topo::planar_arrangement::PlanarDiagnosticCode::OpenComponent
                );
                assert_eq!(
                    diagnostic.severity,
                    rcmg_topo::planar_arrangement::PlanarDiagnosticSeverity::Warning
                );
                let (labels, signs) = Projection::new(
                    &new,
                    &[FaceId(0)],
                    4096,
                    |e| Ok(offsets[1] + e.0),
                    |v| Ok(uv(&new, v)),
                )
                .unwrap();
                assert_eq!(signs, [!mirror]);
                let seeds = labels.seeds(graph, 4096).unwrap();
                assert_eq!(seeds.walls, (offsets[1]..offsets[1] + 4).collect());
                let owners = labels.owners(graph, 4096).unwrap();
                let material = graph
                    .faces
                    .iter()
                    .zip(owners)
                    .filter_map(|(face, owner)| owner.map(|_| face.signed_area))
                    .sum::<f32>();
                assert_eq!(material, 0.25);
            }
        }
    }
}
