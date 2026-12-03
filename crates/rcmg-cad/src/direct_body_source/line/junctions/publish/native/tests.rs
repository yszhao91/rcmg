//! 局部图发布必须保整源native；批切、压实及持久身份仍走原真实消费者。
use super::*;
use alloc::format;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, EdgeSplitRequest, EdgeSplitVertex, EdgeSplitVertexPoint};
#[path = "tests/fixture.rs"]
mod fixture;
#[path = "tests/other_frame.rs"]
mod other_frame;

fn allocator() -> impl FnMut() -> String {
    let mut next = 0;
    move || {
        next += 1;
        format!("native-local-{next}")
    }
}

fn publish(
    old: &DirectBodySource,
    plan: Plan,
    topology: &BRepTopology,
    allocate: &mut impl FnMut() -> String,
) -> DirectBodySource {
    let mut preserved = identity::old_slots(old).unwrap();
    preserved.remove(&(Kind::Edge, 0));
    encode(
        plan,
        old,
        topology,
        &fixture::roots(topology),
        &preserved,
        Budget::default(),
        allocate,
    )
    .unwrap()
}

#[test]
fn local_cross_retains_remote_rows_and_authored_bits() {
    let mut allocate = allocator();
    let old = fixture::source(&mut allocate);
    let mut topology = old.to_brep().unwrap().topology;
    let pending = [[1., -1.], [1., 1.]];
    let mut plan = Some(fixture::plan(&old, pending));
    let a = topology.add_vertex(XYZ::new(1., -1., 0.));
    let b = topology.add_vertex(XYZ::new(1., 1., 0.));
    let center = topology.add_vertex(XYZ::new(1., 0., 0.));
    let inserted = topology.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: topology.vertices[a.0].point,
            end: topology.vertices[b.0].point,
        },
        (0., 1.),
    );
    let point = [EdgeSplitVertexPoint {
        parameter: 0.5,
        vertex: EdgeSplitVertex::Existing(center),
    }];
    let split = rcmg_topo::split_brep_edges(
        &mut topology,
        &[
            EdgeSplitRequest {
                edge: EdgeId(0),
                points: &point,
            },
            EdgeSplitRequest {
                edge: inserted,
                points: &point,
            },
        ],
        &[],
        old.tolerance,
        fixture::split_budget(),
    )
    .unwrap();
    let mappings = split
        .mappings
        .into_iter()
        .map(|m| (m.source, m.split.edges))
        .collect();
    let vertices = [
        Some(VertexId(0)),
        Some(VertexId(1)),
        Some(a),
        Some(b),
        Some(center),
    ];
    let uvs = [[0., 0.], [2., 0.], pending[0], pending[1], [1., 0.]];
    after_split(&mut plan, &topology, &mappings, &vertices, &uvs).unwrap();
    let next = publish(&old, plan.unwrap(), &topology, &mut allocate);
    fixture::unchanged_rows(&old, &next);
    assert_eq!((next.vertices.len(), next.edges.len()), (9, 6));
    let parameters = next.planar_vertex_parameters.as_ref().unwrap();
    let row = parameters
        .iter()
        .find(|p| p.vertex_id == old.vertices[0].id)
        .unwrap();
    assert_eq!(row.uv.map(f32::to_bits), [-0.0f32, -0.0].map(f32::to_bits));
    let row = parameters
        .iter()
        .find(|p| p.vertex_id == next.vertices[center.0].id)
        .unwrap();
    assert_eq!(row.uv.map(f32::to_bits), [1.0f32, 0.0].map(f32::to_bits));
    let row = next
        .planar_edge_parameters
        .as_ref()
        .unwrap()
        .iter()
        .find(|p| p.edge_id == next.edges[0].id)
        .unwrap();
    let crate::direct_body_source::DirectBodyPCurveGeometry::Line { origin, direction } =
        &row.geometry
    else {
        panic!("真实Line子边必须仍是原pcurve");
    };
    assert_eq!(origin.map(f32::to_bits), [-0.0f32, -0.0].map(f32::to_bits));
    assert_eq!(
        direction.map(f32::to_bits),
        [2.0f32, -0.0].map(f32::to_bits)
    );
    assert_eq!(
        row.parameter_range.map(f32::to_bits),
        [0.0f32, 0.5].map(f32::to_bits)
    );
    for edge in &next.edges {
        assert_eq!(
            next.planar_edge_parameters
                .as_ref()
                .unwrap()
                .iter()
                .filter(|p| p.edge_id == edge.id)
                .count(),
            1
        );
    }
    next.to_brep().unwrap().topology.validate().unwrap();
}

#[test]
fn compact_retires_pending_alias_with_same_native_map() {
    let mut allocate = allocator();
    let old = fixture::source(&mut allocate);
    let mut topology = old.to_brep().unwrap().topology;
    let pending = [[0.5, 0.], [1.5, 0.]];
    let mut plan = Some(fixture::plan(&old, pending));
    let a = topology.add_vertex(XYZ::new(0.5, 0., 0.));
    let b = topology.add_vertex(XYZ::new(1.5, 0., 0.));
    let retired = topology.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: topology.vertices[a.0].point,
            end: topology.vertices[b.0].point,
        },
        (0., 1.),
    );
    let points = [
        EdgeSplitVertexPoint {
            parameter: 0.25,
            vertex: EdgeSplitVertex::Existing(a),
        },
        EdgeSplitVertexPoint {
            parameter: 0.75,
            vertex: EdgeSplitVertex::Existing(b),
        },
    ];
    let split = rcmg_topo::split_brep_edges(
        &mut topology,
        &[EdgeSplitRequest {
            edge: EdgeId(0),
            points: &points,
        }],
        &[],
        old.tolerance,
        fixture::split_budget(),
    )
    .unwrap();
    let mappings = split
        .mappings
        .into_iter()
        .map(|m| (m.source, m.split.edges))
        .collect();
    after_split(
        &mut plan,
        &topology,
        &mappings,
        &[Some(VertexId(0)), Some(VertexId(1)), Some(a), Some(b)],
        &[[0., 0.], [2., 0.], pending[0], pending[1]],
    )
    .unwrap();
    let roots = fixture::roots(&topology)
        .into_iter()
        .filter(|entity| *entity != rcmg_topo::ExactTopologyEntity::Edge(retired))
        .collect::<Vec<_>>();
    let compact = rcmg_topo::compact_exact_brep_from_seeds(
        &mut topology,
        &roots,
        rcmg_topo::exact_validation::ExactBRepRootPolicy::AllowClosedShellRoots,
        1000,
    )
    .unwrap();
    assert_eq!(compact.map.edges[retired.0], None);
    let mut plan = plan.unwrap();
    native_plan::remap(&mut plan.drafts, &compact.map);
    let mut preserved = identity::old_slots(&old).unwrap();
    preserved.remove(&(Kind::Edge, 0));
    let preserved = identity::remap_preserved(&preserved, &compact.map).unwrap();
    let next = encode(
        plan,
        &old,
        &topology,
        &fixture::roots(&topology),
        &preserved,
        Budget::default(),
        &mut allocate,
    )
    .unwrap();
    fixture::unchanged_rows(&old, &next);
    assert_eq!((next.vertices.len(), next.edges.len()), (8, 5));
    assert_eq!(next.planar_edge_parameters.as_ref().unwrap().len(), 5);
    next.to_brep().unwrap().topology.validate().unwrap();
}

#[test]
fn missing_local_witness_or_mismatched_node_tables_reject_before_ids() {
    let mut allocate = allocator();
    let old = fixture::source(&mut allocate);
    let mut topology = old.to_brep().unwrap().topology;
    let pending = [[1., -1.], [1., 1.]];
    let a = topology.add_vertex(XYZ::new(1., -1., 0.));
    let b = topology.add_vertex(XYZ::new(1., 1., 0.));
    topology.add_edge(
        a,
        b,
        CurveGeometry::Line {
            start: topology.vertices[a.0].point,
            end: topology.vertices[b.0].point,
        },
        (0., 1.),
    );
    let before = serde_json::to_vec(&old).unwrap();
    for (vertices, uvs) in [
        (vec![Some(a)], vec![pending[0], pending[1]]),
        (vec![Some(a)], vec![pending[0]]),
        (vec![Some(a), None], vec![pending[0], pending[1]]),
        (vec![Some(a), Some(a)], vec![pending[0], pending[1]]),
        (vec![Some(a), Some(b)], vec![pending[0], [f32::NAN, 1.]]),
    ] {
        let mut plan = Some(fixture::plan(&old, pending));
        let mut calls = 0;
        let result = after_split(&mut plan, &topology, &SourceEdges::new(), &vertices, &uvs)
            .and_then(|_| {
                encode(
                    plan.unwrap(),
                    &old,
                    &topology,
                    &fixture::roots(&topology),
                    &identity::old_slots(&old).unwrap(),
                    Budget::default(),
                    &mut || {
                        calls += 1;
                        format!("unexpected-{calls}")
                    },
                )
                .map(|_| ())
            });
        assert!(result.is_err());
        assert_eq!(calls, 0);
        assert_eq!(before, serde_json::to_vec(&old).unwrap());
    }
}
