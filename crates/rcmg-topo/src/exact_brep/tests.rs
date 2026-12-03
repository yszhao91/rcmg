//! 原exact_brep的九项测试。

use super::*;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

#[test]
fn test_brep_vertex_creation() {
    let vertex = BRepVertex::new(VertexId(0), XYZ::new(1.0, 2.0, 3.0));
    assert_eq!(vertex.id, VertexId(0));
    assert_eq!(vertex.point.x, 1.0);
    assert_eq!(vertex.point.y, 2.0);
    assert_eq!(vertex.point.z, 3.0);
}

#[test]
fn test_brep_topology_add_vertex() {
    let mut topo = BRepTopology::new();
    let v1 = topo.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let v2 = topo.add_vertex(XYZ::new(1.0, 0.0, 0.0));

    assert_eq!(v1, VertexId(0));
    assert_eq!(v2, VertexId(1));
    assert_eq!(topo.vertices.len(), 2);
}

#[test]
fn test_brep_loop_creation() {
    let loop_item = BRepLoop::new(LoopId(0), true);
    assert_eq!(loop_item.id, LoopId(0));
    assert!(loop_item.is_outer);
    assert!(loop_item.edges.is_empty());
}

#[test]
fn test_brep_shell_creation() {
    let shell = BRepShell::new(ShellId(0), true);
    assert_eq!(shell.id, ShellId(0));
    assert!(shell.is_closed());
    assert!(shell.faces.is_empty());
}

#[test]
fn test_brep_solid_creation() {
    let solid = BRepSolid::new(ShellId(0));
    assert_eq!(solid.outer_shell, ShellId(0));
    assert!(solid.inner_shells.is_empty());
}

#[test]
fn test_brep_topology_validation() {
    let topo = BRepTopology::new();
    assert!(topo.validate().is_ok());
}

#[test]
fn test_brep_statistics() {
    let mut topo = BRepTopology::new();
    topo.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    topo.add_vertex(XYZ::new(1.0, 0.0, 0.0));

    let stats = topo.statistics();
    assert_eq!(stats.num_vertices, 2);
    assert_eq!(stats.num_edges, 0);
    assert_eq!(stats.num_faces, 0);
}

#[test]
fn test_oriented_edge() {
    let forward = OrientedEdge::forward(EdgeId(0));
    assert_eq!(forward.orientation, EdgeOrientation::Forward);

    let reversed = OrientedEdge::reversed(EdgeId(0));
    assert_eq!(reversed.orientation, EdgeOrientation::Reversed);
}

#[test]
fn test_face_orientation() {
    let plane = PlaneSurface::new(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    );

    let mut face = BRepFace::new(FaceId(0), SurfaceGeometry::Plane(plane), LoopId(0));

    assert_eq!(face.orientation, FaceOrientation::Forward);
    face.reverse_orientation();
    assert_eq!(face.orientation, FaceOrientation::Reversed);
}
