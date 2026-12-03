//! v4原生关联的公开Codec规格：重开事实、原有向trim与旧版本无隐式迁移。
#![cfg(feature = "std")]
use rcmg_cad::api::modeling::direct::*;
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, ExactTopologyEntity, VertexId};
#[path = "direct_native_parameters/rejection.rs"]
mod rejection;

fn plane() -> DirectBodyPlane {
    DirectBodyPlane {
        origin: [3., 5., 7.],
        u_axis: [2., 0., 1.],
        v_axis: [0.25, 1., 0.5],
    }
}
fn xyz(p: [f32; 3]) -> XYZ<f32> {
    XYZ::new(p[0], p[1], p[2])
}
fn evaluate(p: DirectBodyPlane, uv: [f32; 2]) -> XYZ<f32> {
    xyz(p.origin) + xyz(p.u_axis) * uv[0] + xyz(p.v_axis) * uv[1]
}
fn allocator() -> impl FnMut() -> String {
    let mut serial = 0;
    move || {
        serial += 1;
        format!("native-{serial}")
    }
}
fn empty(version: u32) -> DirectBodySource {
    let mut source =
        DirectBodySource::from_brep_with_roots(&BRepTopology::new(), 1e-5, &[], &mut allocator())
            .unwrap();
    source.version = version;
    if version == 3 || version == 4 {
        source.analytic_curves = Some(Vec::new());
    }
    if version == 4 {
        source.plane_supports = Some(Vec::new());
        source.planar_vertex_parameters = Some(Vec::new());
        source.planar_edge_parameters = Some(Vec::new());
    }
    source
}
fn native_line(range: [f32; 2]) -> DirectBodySource {
    let frame = plane();
    let origin = [0.3, 0.7];
    let direction = [0.5, 0.25];
    let start = evaluate(frame, origin);
    let end = evaluate(frame, [origin[0] + direction[0], origin[1] + direction[1]]);
    let world = |t| start + (end - start) * t;
    let uv = |t| [origin[0] + direction[0] * t, origin[1] + direction[1] * t];
    let mut topology = BRepTopology::new();
    let a = topology.add_vertex(world(range[0]));
    let b = topology.add_vertex(world(range[1]));
    let edge = topology.add_edge(
        a,
        b,
        CurveGeometry::Line { start, end },
        (range[0], range[1]),
    );
    let mut source = DirectBodySource::from_brep_with_roots(
        &topology,
        1e-5,
        &[ExactTopologyEntity::Edge(edge)],
        &mut allocator(),
    )
    .unwrap();
    source.version = NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION;
    source.analytic_curves = Some(Vec::new());
    source.plane_supports = Some(vec![DirectBodyPlaneSupport {
        id: "native-plane".into(),
        plane: frame,
    }]);
    source.planar_vertex_parameters = Some(
        [a, b]
            .into_iter()
            .zip(range)
            .map(|(id, t)| DirectBodyPlanarVertexParameter {
                vertex_id: source.vertices[id.0].id.clone(),
                plane_id: "native-plane".into(),
                uv: uv(t),
            })
            .collect(),
    );
    source.planar_edge_parameters = Some(vec![DirectBodyPlanarEdgeParameter {
        edge_id: source.edges[edge.0].id.clone(),
        plane_id: "native-plane".into(),
        geometry: DirectBodyPCurveGeometry::Line { origin, direction },
        parameter_range: range,
    }]);
    source
}

#[test]
fn v4_oblique_native_facts_survive_wire_and_keep_original_native_trim() {
    for range in [[0., 1.], [-1., 2.]] {
        let source = native_line(range);
        let original = serde_json::to_value(&source).unwrap();
        let reopened: DirectBodySource = serde_json::from_value(original.clone()).unwrap();
        assert_eq!(serde_json::to_value(&reopened).unwrap(), original);
        let decoded = reopened.to_brep().unwrap();
        let parameters = &decoded.native_parameters;
        let handle = parameters.plane_index(plane()).unwrap();
        assert_eq!(parameters.plane_id(handle), Some("native-plane"));
        for (at, row) in source
            .planar_vertex_parameters
            .as_ref()
            .unwrap()
            .iter()
            .enumerate()
        {
            assert_eq!(parameters.vertex_uv(handle, VertexId(at)), Some(row.uv));
        }
        assert_eq!(
            decoded.topology.edges[0].parameter_range,
            (range[0], range[1])
        );
        assert_eq!(
            parameters.edge_planes(EdgeId(0)).collect::<Vec<_>>(),
            vec![handle]
        );
        assert_eq!(parameters.edges_on_plane(handle).count(), 1);
        let curve = parameters.edge_curve(handle, EdgeId(0)).unwrap();
        let DirectBodyPCurveGeometry::Line { origin, direction } =
            source.planar_edge_parameters.as_ref().unwrap()[0].geometry
        else {
            unreachable!()
        };
        assert_eq!(
            curve,
            &rcmg_topo::ParametricCurve2D::Line { origin, direction }
        );
        assert_eq!(native_parameter_entry_count(&source).unwrap(), 4);
        let mut other = plane();
        other.origin[0] = other.origin[0].next_up();
        assert_eq!(parameters.plane_index(other), None);
    }
}

#[test]
fn legacy_read_save_does_not_upgrade_or_add_native_fields_and_v4_empty_is_explicit() {
    let source = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut allocator(),
    )
    .unwrap();
    for version in [1, 2, 3] {
        let mut old = source.clone();
        old.version = version;
        if version == 1 {
            old.roots = None;
        }
        if version == 3 {
            old.analytic_curves = Some(Vec::new());
        }
        let raw = serde_json::to_value(&old).unwrap();
        for key in [
            "plane_supports",
            "planar_vertex_parameters",
            "planar_edge_parameters",
        ] {
            assert!(raw.get(key).is_none());
        }
        let decoded = old.to_brep().unwrap();
        assert_eq!(decoded.native_parameters.plane_index(plane()), None);
        assert_eq!(serde_json::to_value(&old).unwrap(), raw);
    }
    let source = empty(4);
    source.to_brep().unwrap();
    assert_eq!(source.upgraded_to_current().unwrap(), source);
    for key in [
        "plane_supports",
        "planar_vertex_parameters",
        "planar_edge_parameters",
    ] {
        assert_eq!(
            serde_json::to_value(&source).unwrap()[key],
            serde_json::json!([])
        );
    }
}

#[test]
fn explicit_version_capabilities_do_not_admit_unknown_future_formats() {
    for (version, expected) in [
        (1, (false, false, false)),
        (2, (true, false, false)),
        (3, (true, true, false)),
        (4, (true, true, true)),
    ] {
        let c = direct_body_source_version_capabilities(version).unwrap();
        assert_eq!(
            (c.explicit_roots, c.analytic_curves, c.native_parameters),
            expected
        );
    }
    assert!(matches!(
        direct_body_source_version_capabilities(5),
        Err(DirectBodySourceError::UnsupportedVersion(5))
    ));
}

#[test]
fn v4_keeps_original_v3_analytic_family_without_forging_native_line_associations() {
    let mut source = create_planar_circle(
        PlanarCircleRequest {
            plane: DirectBodyPlane {
                origin: [0.; 3],
                u_axis: [1., 0., 0.],
                v_axis: [0., 1., 0.],
            },
            center: [0., 0.],
            radius: 2.,
            tolerance: 1e-5,
        },
        &mut allocator(),
    )
    .unwrap();
    assert_eq!(source.version, ANALYTIC_DIRECT_BODY_SOURCE_VERSION);
    let old_curves = source.analytic_curves.clone();
    let old_edges = source.edges.clone();
    source.version = NATIVE_PARAMETER_DIRECT_BODY_SOURCE_VERSION;
    source.plane_supports = Some(Vec::new());
    source.planar_vertex_parameters = Some(Vec::new());
    source.planar_edge_parameters = Some(Vec::new());
    let decoded = source.to_brep().unwrap();
    assert!(
        decoded
            .topology
            .edges
            .iter()
            .all(|e| matches!(e.curve, CurveGeometry::CircularArc { .. }))
    );
    assert_eq!(source.analytic_curves, old_curves);
    assert_eq!(source.edges, old_edges);
    assert_eq!(decoded.native_parameters.edge_planes(EdgeId(0)).count(), 0);
}
