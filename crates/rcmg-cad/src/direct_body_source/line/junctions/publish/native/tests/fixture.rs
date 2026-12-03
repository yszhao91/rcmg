//! 原生发布夹具：完整双Plane源及唯一公共批切，不实现求交或身份推断。
use super::*;
use crate::direct_body_source::*;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, EdgeSplitBudget, ExactTopologyEntity as Entity};

pub(super) fn plane(z: f32) -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [0., 0., z],
        u_axis: [1., 0., 0.],
        v_axis: [0., 1., 0.],
    }
}

pub(super) fn source(allocate: &mut impl FnMut() -> String) -> DirectBodySource {
    let mut topology = BRepTopology::new();
    for points in [
        [[0., 0., 0.], [2., 0., 0.]],
        [[100., -1., 0.], [100., 1., 0.]],
        [[0., -1., 5.], [0., 1., 5.]],
    ] {
        let [a, b] = points.map(|p| XYZ::new(p[0], p[1], p[2]));
        let vertices = [topology.add_vertex(a), topology.add_vertex(b)];
        topology.add_edge(
            vertices[0],
            vertices[1],
            CurveGeometry::Line { start: a, end: b },
            (0., 1.),
        );
    }
    let mut source =
        DirectBodySource::from_brep_with_roots(&topology, 1e-5, &roots(&topology), allocate)
            .unwrap();
    source.version = NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION;
    source.analytic_curves = Some(Vec::new());
    let supports = [0., 5.].map(|z| DirectBodyPlaneSupport {
        id: allocate(),
        plane: plane(z),
    });
    source.planar_vertex_parameters = Some(
        source
            .vertices
            .iter()
            .enumerate()
            .map(|(at, v)| DirectBodyPlanarVertexParameter {
                vertex_id: v.id.clone(),
                plane_id: supports[usize::from(v.position[2] == 5.)].id.clone(),
                uv: if at == 0 {
                    [-0., -0.]
                } else {
                    [v.position[0], v.position[1]]
                },
            })
            .collect(),
    );
    source.planar_edge_parameters = Some(
        topology
            .edges
            .iter()
            .enumerate()
            .map(|(at, edge)| {
                let a = topology.vertices[edge.start_vertex.0].point;
                let b = topology.vertices[edge.end_vertex.0].point;
                DirectBodyPlanarEdgeParameter {
                    edge_id: source.edges[at].id.clone(),
                    plane_id: supports[usize::from(a.z == 5.)].id.clone(),
                    parameter_range: [0., 1.],
                    geometry: DirectBodyPCurveGeometry::Line {
                        origin: if at == 0 { [-0., -0.] } else { [a.x, a.y] },
                        direction: if at == 0 {
                            [2., -0.]
                        } else {
                            [b.x - a.x, b.y - a.y]
                        },
                    },
                }
            })
            .collect(),
    );
    source.plane_supports = Some(supports.to_vec());
    source.to_brep().unwrap();
    source
}

pub(super) fn roots(topology: &BRepTopology) -> Vec<Entity> {
    (0..topology.edges.len())
        .map(|at| Entity::Edge(EdgeId(at)))
        .collect()
}

pub(super) fn plan(source: &DirectBodySource, pending: [[f32; 2]; 2]) -> Plan {
    let topology = source.to_brep().unwrap().topology;
    // 局部K只有原边0；远处同Plane边1和其它Plane边2没有进入当前图。
    Plan {
        drafts: native_plan::retained(source, &topology, &identity::old_slots(source).unwrap())
            .unwrap(),
        plane: plane(0.),
        curves: BTreeMap::from([
            (
                EdgeId(0),
                ParametricCurve2D::Line {
                    origin: [0., 0.],
                    direction: [2., 0.],
                },
            ),
            (
                EdgeId(topology.edges.len()),
                ParametricCurve2D::Line {
                    origin: pending[0],
                    direction: core::array::from_fn(|i| pending[1][i] - pending[0][i]),
                },
            ),
        ]),
    }
}

pub(super) fn split_budget() -> EdgeSplitBudget {
    EdgeSplitBudget {
        max_input_elements: 1000,
        max_edges: 4,
        max_points: 8,
        max_new_vertices: 8,
        max_loop_occurrences: 1000,
        max_pcurves: 1000,
    }
}

pub(super) fn unchanged_rows(old: &DirectBodySource, new: &DirectBodySource) {
    // 不比较表的全局排列；稳定键对应行的全部字段必须逐字节保真。
    for vertex in &old.vertices {
        let next = new
            .vertices
            .iter()
            .find(|next| next.id == vertex.id)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(vertex).unwrap(),
            serde_json::to_vec(next).unwrap()
        );
    }
    for edge in old.edges.iter().skip(1) {
        let next = new.edges.iter().find(|next| next.id == edge.id).unwrap();
        assert_eq!(
            serde_json::to_vec(edge).unwrap(),
            serde_json::to_vec(next).unwrap()
        );
    }
    for support in old.plane_supports.as_ref().unwrap() {
        let next = new
            .plane_supports
            .as_ref()
            .unwrap()
            .iter()
            .find(|n| n.id == support.id)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(support).unwrap(),
            serde_json::to_vec(next).unwrap()
        );
    }
    for row in old.planar_vertex_parameters.as_ref().unwrap() {
        let next = new
            .planar_vertex_parameters
            .as_ref()
            .unwrap()
            .iter()
            .find(|n| n.vertex_id == row.vertex_id && n.plane_id == row.plane_id)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(row).unwrap(),
            serde_json::to_vec(next).unwrap()
        );
    }
    for row in old.planar_edge_parameters.as_ref().unwrap().iter().skip(1) {
        let next = new
            .planar_edge_parameters
            .as_ref()
            .unwrap()
            .iter()
            .find(|n| n.edge_id == row.edge_id && n.plane_id == row.plane_id)
            .unwrap();
        assert_eq!(
            serde_json::to_vec(row).unwrap(),
            serde_json::to_vec(next).unwrap()
        );
    }
}
