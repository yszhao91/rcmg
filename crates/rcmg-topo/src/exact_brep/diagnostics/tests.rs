//! 世界短边、原生角参数及已有退化元数据的独立结构情景。
use super::*;
use crate::{BRepTopology, CurveGeometry, EdgeId, OrientedEdge, SurfaceGeometry, evaluate_curve};
use alloc::vec;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

fn square_with_declared_point() -> (BRepTopology, EdgeId) {
    let mut topology = BRepTopology::new();
    let points = [XYZ::ZERO, XYZ::X, XYZ::new(1.0, 1.0, 0.0), XYZ::Y];
    let vertices = points.map(|point| topology.add_vertex(point));
    let outer = topology.add_loop(true);
    for at in 0..4 {
        let next = (at + 1) % 4;
        let edge = topology.add_edge(
            vertices[at],
            vertices[next],
            CurveGeometry::Line {
                start: points[at],
                end: points[next],
            },
            (0.0, 1.0),
        );
        topology.loops[outer.0]
            .edges
            .push(OrientedEdge::forward(edge));
    }
    let face = topology.add_face(SurfaceGeometry::Plane(PlaneSurface::xy()), outer);
    let point = topology.add_edge(
        vertices[0],
        vertices[0],
        CurveGeometry::Line {
            start: points[0],
            end: points[0],
        },
        (0.0, 1.0),
    );
    topology.edges[point.0].degenerate = true;
    let inner = topology.add_loop(false);
    topology.loops[inner.0].edges = vec![OrientedEdge::forward(point)];
    topology.faces[face.0].inner_loops.push(inner);
    (topology, point)
}

#[test]
fn declared_point_is_retained_metadata_not_an_open_physical_edge_or_invalid_geometry() {
    let (topology, point) = square_with_declared_point();
    let report = diagnose_exact_brep(&topology, 1e-5).unwrap();
    assert!(report.topology_valid);
    assert!(!report.solid_ready, "单张无壳面不能成为有效实体");
    assert_eq!(report.boundary_edges, vec![0, 1, 2, 3]);
    assert!(report.degenerate_edges.is_empty());
    assert_eq!(report.declared_degenerate_edges, vec![point.0]);
    assert!(
        !report.parameterization_complete,
        "未提供pcurve不能因退化记录而变完整"
    );
}

#[test]
fn native_angle_smaller_than_world_tolerance_can_still_have_a_resolvable_metric_span() {
    let mut topology = BRepTopology::new();
    let curve = CurveGeometry::CircularArc {
        center: XYZ::ZERO,
        normal: XYZ::Z,
        reference_direction: XYZ::X,
        radius: 43.125,
        start_angle: 0.0,
        end_angle: 1e-6,
    };
    let a = topology.add_vertex(evaluate_curve(&curve, 0.0));
    let b = topology.add_vertex(evaluate_curve(&curve, 1e-6));
    assert!((topology.vertices[b.0].point - topology.vertices[a.0].point).length() > 1e-5);
    topology.add_edge(a, b, curve, (0.0, 1e-6));
    let report = diagnose_exact_brep(&topology, 1e-5).unwrap();
    assert!(report.degenerate_edges.is_empty(), "rad不能拿m门槛拒绝");
}

#[test]
fn declared_flag_does_not_hide_invalid_ranges_or_a_failed_reference_index() {
    let (mut topology, point) = square_with_declared_point();
    topology.edges[point.0].parameter_range = (1.0, 1.0);
    let report = diagnose_exact_brep(&topology, 1e-5).unwrap();
    assert!(!report.topology_valid);
    assert_eq!(report.degenerate_edges, vec![point.0]);
    topology.edges[point.0].parameter_range = (0.0, 1.0);
    topology.loops[0].edges[0].edge_id = EdgeId(9999);
    let report = diagnose_exact_brep(&topology, 1e-5).unwrap();
    assert!(!report.topology_valid);
    assert!(report.invalid_reference_count > 0);
}
