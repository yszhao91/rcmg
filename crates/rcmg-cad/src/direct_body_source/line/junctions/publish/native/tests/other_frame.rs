//! 仅候选：挂到native/tests/other_frame.rs；不冒称已执行或本节点现有3项覆盖。
use super::*;
use crate::direct_body_source::{
    DirectBodyPCurveGeometry, DirectBodyPlanarEdgeParameter, DirectBodyPlanarVertexParameter,
    DirectBodyPlaneSupport,
};

#[test]
fn split_new_vertex_uses_original_pcurve_in_another_certified_frame() {
    let mut allocate = allocator();
    let mut old = fixture::source(&mut allocate);
    let support = DirectBodyPlaneSupport {
        id: allocate(),
        plane: crate::direct_body_source::DirectBodyPlane {
            origin: [0.; 3],
            u_axis: [2., 0., 0.],
            v_axis: [0., 1., 0.],
        },
    };
    old.plane_supports.as_mut().unwrap().push(support.clone());
    for (vertex, uv) in [(0, [0., 0.]), (1, [1., 0.])] {
        old.planar_vertex_parameters
            .as_mut()
            .unwrap()
            .push(DirectBodyPlanarVertexParameter {
                vertex_id: old.vertices[vertex].id.clone(),
                plane_id: support.id.clone(),
                uv,
            });
    }
    old.planar_edge_parameters
        .as_mut()
        .unwrap()
        .push(DirectBodyPlanarEdgeParameter {
            edge_id: old.edges[0].id.clone(),
            plane_id: support.id.clone(),
            parameter_range: [0., 1.],
            geometry: DirectBodyPCurveGeometry::Line {
                origin: [0.; 2],
                direction: [1., 0.],
            },
        });
    let frozen = serde_json::to_vec(&old).unwrap();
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
    let points = [EdgeSplitVertexPoint {
        parameter: 0.5,
        vertex: EdgeSplitVertex::Existing(center),
    }];
    let split = rcmg_topo::split_brep_edges(
        &mut topology,
        &[
            EdgeSplitRequest {
                edge: EdgeId(0),
                points: &points,
            },
            EdgeSplitRequest {
                edge: inserted,
                points: &points,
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
    after_split(
        &mut plan,
        &topology,
        &mappings,
        &[
            Some(VertexId(0)),
            Some(VertexId(1)),
            Some(a),
            Some(b),
            Some(center),
        ],
        &[[0., 0.], [2., 0.], pending[0], pending[1], [1., 0.]],
    )
    .unwrap();
    let plan = plan.unwrap();
    let key = crate::direct_body_source::types::native_plane_key;
    let alternate = plan
        .drafts
        .iter()
        .find(|d| key(d.plane) == key(support.plane))
        .unwrap();
    assert_eq!(
        alternate
            .vertices
            .iter()
            .find(|(v, _)| *v == center)
            .unwrap()
            .1,
        [0.5, 0.]
    );
    let working = plan
        .drafts
        .iter()
        .find(|d| key(d.plane) == key(fixture::plane(0.)))
        .unwrap();
    assert_eq!(
        working
            .vertices
            .iter()
            .find(|(v, _)| *v == center)
            .unwrap()
            .1,
        [1., 0.]
    );
    let next = publish(&old, plan, &topology, &mut allocate);
    let center_id = &next.vertices[center.0].id;
    let row = next
        .planar_vertex_parameters
        .as_ref()
        .unwrap()
        .iter()
        .find(|p| &p.vertex_id == center_id && p.plane_id == support.id)
        .unwrap();
    assert_eq!(row.uv.map(f32::to_bits), [0.5f32, 0.].map(f32::to_bits));
    let source_id = &next.edges[0].id;
    let row = next
        .planar_edge_parameters
        .as_ref()
        .unwrap()
        .iter()
        .find(|p| &p.edge_id == source_id && p.plane_id == support.id)
        .unwrap();
    assert_eq!(
        row.parameter_range.map(f32::to_bits),
        [0.0f32, 0.5].map(f32::to_bits)
    );
    assert_eq!(
        row.geometry,
        DirectBodyPCurveGeometry::Line {
            origin: [0.; 2],
            direction: [1., 0.]
        }
    );
    for vertex in &old.vertices {
        let retained = next.vertices.iter().find(|v| v.id == vertex.id).unwrap();
        assert_eq!(
            serde_json::to_vec(vertex).unwrap(),
            serde_json::to_vec(retained).unwrap()
        );
    }
    next.to_brep().unwrap().topology.validate().unwrap();
    assert_eq!(frozen, serde_json::to_vec(&old).unwrap());
}
