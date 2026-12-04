//! 不依赖产品名称的通用实体特征链回归。

use rcmg_cad::api::kernel::boolean::{
    ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation, ExactBrepBooleanStrategy,
    execute_brep_boolean,
};
use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, EdgeOrientation, FaceId};

fn cuboid(origin: [f32; 3], size: [f32; 3]) -> BRepTopology {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(origin[0], origin[1], origin[2]),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .unwrap();
    ExactPrimitiveFactory::cuboid(frame, size, ExactPrimitiveOptions::default()).unwrap()
}

fn cylinder(origin: [f32; 3], radius: f32, height: f32) -> BRepTopology {
    ExactPrimitiveFactory::cylinder(
        XYZ::new(origin[0], origin[1], origin[2]),
        XYZ::new(0.0, 0.0, 1.0),
        radius,
        height,
        ExactPrimitiveOptions::default(),
    )
    .unwrap()
}

#[test]
fn automatic_merge_and_author_partition_policy_share_geometry_and_audit() {
    use rcmg_cad::api::analysis::measurement::{
        ExactMassPropertiesOptions, compute_exact_mass_properties,
    };
    use rcmg_cad::api::kernel::boolean::execute_brep_boolean_preserving_partitions;
    let target = cuboid([0.; 3], [2., 2., 1.]);
    let tool = cuboid([0.8, 0.3, -1.], [0.2, 1.2, 3.]);
    let old = format!("{target:?}{tool:?}");
    let normalized = execute_brep_boolean(
        &target,
        &tool,
        ExactBooleanOperation::Difference,
        Default::default(),
    )
    .unwrap();
    let preserved = execute_brep_boolean_preserving_partitions(
        &target,
        &tool,
        ExactBooleanOperation::Difference,
        Default::default(),
    )
    .unwrap();
    assert_eq!(format!("{target:?}{tool:?}"), old);
    assert_eq!(normalized.topology.faces.len(), 10);
    assert!(preserved.topology.faces.len() > normalized.topology.faces.len());
    assert!(
        normalized
            .topology
            .planar_partition_edges()
            .iter()
            .all(|v| !v)
    );
    assert!(
        preserved
            .topology
            .planar_partition_edges()
            .iter()
            .any(|v| *v)
    );
    for result in [&normalized, &preserved] {
        assert!(result.audit.as_ref().unwrap().is_valid());
        let mass =
            compute_exact_mass_properties(&result.topology, ExactMassPropertiesOptions::default())
                .unwrap();
        assert!((mass.volume - 3.76).abs() < 1e-5);
        assert!(result.face_sources.iter().all(|row| !row.is_empty()));
    }
}

#[test]
fn overlapping_boxes_preserve_exact_planar_path() {
    let result = execute_brep_boolean(
        &cuboid([0.0; 3], [10.0; 3]),
        &cuboid([5.0, 3.0, 2.0], [10.0; 3]),
        ExactBooleanOperation::Union,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .unwrap();
    assert_eq!(result.strategy, ExactBrepBooleanStrategy::ConvexPlanar);
    result.topology.validate().unwrap();
    assert_eq!(result.face_sources.len(), result.topology.faces.len());
    assert!(
        result
            .face_sources
            .iter()
            .all(|sources| !sources.is_empty())
    );
}

#[test]
fn planar_difference_regularizes_connected_c_shape_into_one_solid() {
    let result = execute_brep_boolean(
        &cuboid([-10.0, -10.0, 0.0], [20.0, 20.0, 10.0]),
        &cuboid([0.0, -5.0, 0.0], [20.0, 10.0, 10.0]),
        ExactBooleanOperation::Difference,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .unwrap();

    assert_eq!(result.strategy, ExactBrepBooleanStrategy::ConvexPlanar);
    assert_eq!(result.topology.solids.len(), 1);
    assert_eq!(result.topology.shells.len(), 1);
    result.topology.validate().unwrap();
    assert_closed_manifold(&result.topology);

    let coplanar_x_zero = result.topology.faces.iter().filter(|face| {
        face_vertices(&result.topology, face.id)
            .iter()
            .all(|point| point.x.abs() <= 1.0e-5)
    });
    let mut count = 0;
    for face in coplanar_x_zero {
        count += 1;
        let points = face_vertices(&result.topology, face.id);
        assert!(points.iter().all(|point| point.y >= -5.0 - 1.0e-5));
        assert!(points.iter().all(|point| point.y <= 5.0 + 1.0e-5));
    }
    assert_eq!(count, 1, "x=0 仅应保留刀具形成的外露切口面");
}

#[test]
fn coaxial_overlapping_cylinders_form_a_stepped_shaft() {
    let target = cylinder([0.0; 3], 5.0, 30.0);
    let tool = cylinder([0.0, 0.0, 10.0], 8.0, 10.0);
    let result = execute_brep_boolean(
        &target,
        &tool,
        ExactBooleanOperation::Union,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .unwrap();
    assert_eq!(result.strategy, ExactBrepBooleanStrategy::Analytic);
    assert_eq!(result.topology.solids.len(), 1);
    result.topology.validate().unwrap();
    assert!(
        result
            .face_sources
            .iter()
            .all(|sources| !sources.is_empty())
    );
}

#[test]
fn through_hole_in_plate_retains_closed_solid() {
    let result = execute_brep_boolean(
        &cuboid([-20.0, -15.0, 0.0], [40.0, 30.0, 5.0]),
        &cylinder([2.0, 3.0, -5.0], 3.0, 15.0),
        ExactBooleanOperation::Difference,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .unwrap();
    assert_eq!(result.strategy, ExactBrepBooleanStrategy::Analytic);
    assert_eq!(result.topology.solids.len(), 1);
    result.topology.validate().unwrap();
    assert!(
        result
            .topology
            .faces
            .iter()
            .any(|face| !face.inner_loops.is_empty())
    );
    assert!(
        result
            .face_sources
            .iter()
            .all(|sources| !sources.is_empty())
    );
}

#[test]
fn trimmed_line_projection_preserves_native_parameter() {
    let mut topology = BRepTopology::new();
    let start = XYZ::new(0.0, 5.0, 0.0);
    let end = XYZ::new(0.0, 5.0, 30.0);
    let a = topology.add_vertex(start);
    let b = topology.add_vertex(end);
    let edge = topology.add_edge(
        a,
        b,
        rcmg_topo::CurveGeometry::Line { start, end },
        (0.0, 1.0),
    );
    let split = rcmg_topo::split_brep_edge(
        &mut topology,
        edge,
        &[rcmg_topo::EdgeSplitPoint {
            parameter: 1.0 / 3.0,
            point: XYZ::new(0.0, 5.0, 10.0),
        }],
        1.0e-6,
    )
    .unwrap();
    let result = rcmg_topo::project_point_to_brep_edge(
        &topology,
        split.edges[1],
        XYZ::new(0.0, 5.0, 20.0),
        rcmg_topo::EdgeProjectionOptions::default(),
    )
    .unwrap();
    assert!(
        result.distance <= 1.0e-6,
        "projection residual: {}",
        result.distance
    );
}

fn assert_closed_manifold(topology: &BRepTopology) {
    let solid = &topology.solids[0];
    let shell = &topology.shells[solid.outer_shell.0];
    assert!(shell.closed);
    let mut edge_uses = std::collections::BTreeMap::new();
    for face_id in &shell.faces {
        let face = &topology.faces[face_id.0];
        for loop_id in std::iter::once(&face.outer_loop).chain(&face.inner_loops) {
            for edge in &topology.loops[loop_id.0].edges {
                edge_uses
                    .entry(edge.edge_id)
                    .or_insert_with(Vec::new)
                    .push(edge.orientation);
            }
        }
    }
    assert!(edge_uses.values().all(|uses| {
        uses.len() == 2
            && uses.contains(&EdgeOrientation::Forward)
            && uses.contains(&EdgeOrientation::Reversed)
    }));
}

fn face_vertices(topology: &BRepTopology, face_id: FaceId) -> Vec<XYZ<f32>> {
    topology.loops[topology.faces[face_id.0].outer_loop.0]
        .edges
        .iter()
        .map(|oriented| {
            let edge = &topology.edges[oriented.edge_id.0];
            let vertex = match oriented.orientation {
                EdgeOrientation::Forward => edge.start_vertex,
                EdgeOrientation::Reversed => edge.end_vertex,
            };
            topology.vertices[vertex.0].point
        })
        .collect()
}
