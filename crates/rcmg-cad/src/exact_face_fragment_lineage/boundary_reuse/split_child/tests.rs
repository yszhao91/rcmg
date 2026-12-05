//! 子边范围与端点认证的原合同及实际故障回归。
use super::*;

#[test]
fn certified_outside_endpoint_is_actually_migrated_into_the_new_child_range() {
    let mut topology = BRepTopology::new();
    let child = (-0.07694678, -0.038474318);
    let requested = (child.0, -0.03847339);
    let curve = rcmg_topo::CurveGeometry::CircularArc {
        center: XYZ::ZERO,
        normal: XYZ::Z,
        reference_direction: XYZ::X,
        radius: 43.125,
        start_angle: child.0,
        end_angle: 0.0,
    };
    let a = topology.add_vertex(rcmg_topo::evaluate_curve(&curve, child.0));
    let b = topology.add_vertex(rcmg_topo::evaluate_curve(&curve, child.1));
    // 既有作者顶点预算，使用与产品相同的世界m；不增加操作请求预算。
    topology.vertices[a.0].tolerance = 1e-4;
    topology.vertices[b.0].tolerance = 1e-4;
    let edge = topology.add_edge(a, b, curve, child);
    let resolution = resolve(&topology, edge, requested, &[edge], 1e-5).unwrap();
    assert_eq!(resolution, SplitChildResolution::EndpointAdjusted(edge));
    let mapped = resolution.remapped_range(requested, child);
    assert_eq!(mapped, child);
    assert_eq!(
        super::super::partial_edge_split_plan::parameter_endpoint(
            &topology.edges[edge.0],
            mapped.1,
            1e-5
        )
        .unwrap(),
        Some(b)
    );
    let partial = (-0.06, requested.1);
    let resolution = resolve(&topology, edge, partial, &[edge], 1e-5).unwrap();
    assert_eq!(
        resolution.remapped_range(partial, child),
        (partial.0, child.1)
    );
    assert!(resolve(&topology, edge, (-0.06, -0.038), &[edge], 1e-5).is_err());
}

#[test]
fn endpoint_certificate_recovers_a_split_absorbed_by_vertex_tolerance() {
    let requested = [XYZ::new(8.0e-6, 0.0, 0.0), XYZ::new(1.0e-5, 0.0, 0.0)];
    let candidate = [
        EndpointCertificate {
            point: XYZ::ZERO,
            vertex_tolerance: 1.0e-5,
        },
        EndpointCertificate {
            point: XYZ::new(1.0e-5, 0.0, 0.0),
            vertex_tolerance: 0.0,
        },
    ];

    assert!(endpoints_match(requested, candidate, 1.0e-6));
    let without_vertex_budget = [
        EndpointCertificate {
            vertex_tolerance: 0.0,
            ..candidate[0]
        },
        candidate[1],
    ];
    assert!(!endpoints_match(requested, without_vertex_budget, 1.0e-6));
}

#[test]
fn nonzero_requested_interval_selects_its_unique_parameter_child() {
    let requested = (3.1049266, 3.1108067);
    let children = [
        (1.5707964, 3.1017094),
        (3.1017094, 3.1031194),
        (3.1031194, 3.1046581),
        (3.1046581, core::f32::consts::PI),
    ];

    let containing = children
        .into_iter()
        .filter(|child| contains_range(*child, requested))
        .collect::<Vec<_>>();
    assert_eq!(containing, vec![(3.1046581, core::f32::consts::PI)]);
    assert!(contains_range(
        (core::f32::consts::PI, 3.1046581),
        (requested.1, requested.0),
    ));
}

#[test]
fn containing_child_migration_preserves_the_planned_mapping_subrange() {
    let requested = (3.1049266, 3.1108067);
    let child = (3.1046581, core::f32::consts::PI);

    assert_eq!(
        SplitChildResolution::Containing(EdgeId(14)).remapped_range(requested, child),
        requested,
    );
    assert_eq!(
        SplitChildResolution::Exact(EdgeId(14)).remapped_range(requested, child),
        child,
    );
}

#[test]
fn parameter_roundoff_slack_accepts_only_the_adjacent_child_boundary() {
    assert!(parameter_roundoff_equivalent(2.9635708, 2.963571));
    assert!(!parameter_roundoff_equivalent(2.9637837, 2.963571));
}
