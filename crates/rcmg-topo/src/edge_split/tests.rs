use rcmg_core::XYZ;

use super::{EdgeSplitError, EdgeSplitPoint, split_brep_edge};
use crate::{BRepTopology, CurveGeometry};

mod batch_budget;
mod batch_failures;
mod batch_fixture;
mod batch_numeric;
mod batch_numeric_contract;
mod batch_seam_occurrences;
mod batch_success;
mod spacing;

fn circular_edge(radius: f32) -> (BRepTopology, crate::EdgeId) {
    let mut topology = BRepTopology::new();
    let start = circle_point(radius, 0.0);
    let end = circle_point(radius, 1.0);
    let start_vertex = topology.add_vertex(start);
    let end_vertex = topology.add_vertex(end);
    let edge = topology.add_edge(
        start_vertex,
        end_vertex,
        CurveGeometry::CircularArc {
            center: XYZ::ZERO,
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius,
            start_angle: 0.0,
            end_angle: 1.0,
        },
        (0.0, 1.0),
    );
    (topology, edge)
}

fn split_point(radius: f32, parameter: f32) -> EdgeSplitPoint {
    EdgeSplitPoint {
        parameter,
        point: circle_point(radius, parameter),
    }
}

fn circle_point(radius: f32, parameter: f32) -> XYZ<f32> {
    XYZ::new(radius * parameter.cos(), radius * parameter.sin(), 0.0)
}

#[test]
fn nearby_parameters_with_distinct_geometry_are_both_preserved() {
    let radius = 1_000.0;
    let tolerance = 1.0e-3;
    let (mut topology, edge) = circular_edge(radius);

    let result = split_brep_edge(
        &mut topology,
        edge,
        &[split_point(radius, 0.25), split_point(radius, 0.2505)],
        tolerance,
    )
    .expect("参数接近但三维可分的切点必须同时保留");

    assert_eq!(result.edges.len(), 3);
    assert_eq!(result.vertices.len(), 2);
}

#[test]
fn exact_parameter_duplicates_are_rejected() {
    let radius = 10.0;
    let (mut topology, edge) = circular_edge(radius);
    let point = split_point(radius, 0.25);

    assert_eq!(
        split_brep_edge(&mut topology, edge, &[point, point], 1.0e-5),
        Err(EdgeSplitError::DuplicateParameter),
    );
}

#[test]
fn geometrically_coincident_floating_parameters_are_rejected() {
    let radius = 1.0;
    let tolerance = 1.0e-5;
    let (mut topology, edge) = circular_edge(radius);

    assert_eq!(
        split_brep_edge(
            &mut topology,
            edge,
            &[split_point(radius, 0.25), split_point(radius, 0.250_000_1),],
            tolerance,
        ),
        Err(EdgeSplitError::DuplicateParameter),
    );
}

#[test]
fn short_angular_range_with_resolved_spatial_extent_can_be_split() {
    let radius = 13.125;
    let range = (0.092_377_74_f32, 0.092_385_985_f32);
    let middle = (range.0 + range.1) * 0.5;
    let mut topology = BRepTopology::new();
    let start = topology.add_vertex(circle_point(radius, range.0));
    let end = topology.add_vertex(circle_point(radius, range.1));
    let edge = topology.add_edge(
        start,
        end,
        CurveGeometry::CircularArc {
            center: XYZ::ZERO,
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius,
            start_angle: 0.0,
            end_angle: core::f32::consts::TAU,
        },
        range,
    );

    let result = split_brep_edge(&mut topology, edge, &[split_point(radius, middle)], 1.0e-5)
        .expect("角参数跨度小但三维可分的圆弧必须允许切分");

    assert_eq!(result.edges.len(), 2);
}
