use rcmg_core::XYZ;

use crate::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeOrientation, ExactSolidCompactionError,
    FaceOrientation, OrientedEdge, ParametricCurve2D, SurfaceGeometry, VertexId,
    compact_exact_solid_brep,
};

fn line(start: XYZ<f32>, end: XYZ<f32>) -> CurveGeometry {
    CurveGeometry::Line { start, end }
}

fn topology_with_orphans() -> BRepTopology {
    let mut topology = BRepTopology::new();
    let start = topology.add_vertex(XYZ::new(0.0, 0.0, 0.0));
    let end = topology.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let orphan = topology.add_vertex(XYZ::new(2.0, 0.0, 0.0));
    topology.vertices[start.0].tolerance = 0.125;

    let edge = topology.add_edge(
        start,
        end,
        line(
            topology.vertices[start.0].point,
            topology.vertices[end.0].point,
        ),
        (0.0, 1.0),
    );
    topology.edges[edge.0].degenerate = true;
    let orphan_edge = topology.add_edge(
        end,
        orphan,
        line(
            topology.vertices[end.0].point,
            topology.vertices[orphan.0].point,
        ),
        (0.0, 1.0),
    );

    let boundary = topology.add_loop(true);
    topology.loops[boundary.0].add_edge(OrientedEdge::forward(edge));
    let orphan_loop = topology.add_loop(true);
    topology.loops[orphan_loop.0].add_edge(OrientedEdge::reversed(orphan_edge));

    let surface = SurfaceGeometry::CurveExtrusion {
        profile: line(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)),
        direction: XYZ::new(0.0, 0.0, 1.0),
    };
    let face = topology.add_face(surface.clone(), boundary);
    topology.faces[face.0].orientation = FaceOrientation::Reversed;
    let orphan_face = topology.add_face(surface, orphan_loop);
    let shell = topology.add_shell(true);
    topology.shells[shell.0].add_face(face);
    let orphan_shell = topology.add_shell(false);
    topology.shells[orphan_shell.0].add_face(orphan_face);
    topology.add_solid(shell);

    topology.add_pcurve(BRepPCurve {
        face_id: face,
        loop_id: boundary,
        edge_index: 0,
        edge_id: edge,
        curve: ParametricCurve2D::Line {
            origin: [0.0, 0.0],
            direction: [1.0, 0.0],
        },
        parameter_range: (0.0, 1.0),
    });
    topology.add_pcurve(BRepPCurve {
        face_id: orphan_face,
        loop_id: orphan_loop,
        edge_index: 0,
        edge_id: orphan_edge,
        curve: ParametricCurve2D::Line {
            origin: [0.0, 0.0],
            direction: [1.0, 0.0],
        },
        parameter_range: (0.0, 1.0),
    });
    topology
}

#[test]
fn compact_exact_solid_keeps_owned_closure_and_reports_every_removed_layer() {
    let mut topology = topology_with_orphans();
    let report = compact_exact_solid_brep(&mut topology).expect("压实应成功");

    assert_eq!(topology.vertices.len(), 2);
    assert_eq!(topology.edges.len(), 1);
    assert_eq!(topology.loops.len(), 1);
    assert_eq!(topology.faces.len(), 1);
    assert_eq!(topology.shells.len(), 1);
    assert_eq!(topology.solids.len(), 1);
    assert_eq!(topology.pcurves.len(), 1);
    assert_eq!(report.removed_vertices, 1);
    assert_eq!(report.removed_edges, 1);
    assert_eq!(report.removed_loops, 1);
    assert_eq!(report.removed_faces, 1);
    assert_eq!(report.removed_shells, 1);
    assert_eq!(report.removed_pcurves, 1);
    assert_eq!(report.map.solids, vec![Some(0)]);
    assert_eq!(report.map.vertices[2], None);
    assert_eq!(topology.vertices[0].tolerance, 0.125);
    assert!(topology.edges[0].degenerate);
    assert_eq!(topology.faces[0].orientation, FaceOrientation::Reversed);
    assert_eq!(
        topology.loops[0].edges[0].orientation,
        EdgeOrientation::Forward
    );
    topology.validate().expect("压实结果引用必须有效");
}

#[test]
fn compact_exact_solid_rejects_missing_root_without_mutation() {
    let mut topology = BRepTopology::new();
    topology.add_vertex(XYZ::new(1.0, 2.0, 3.0));

    let error = compact_exact_solid_brep(&mut topology).expect_err("缺少实体必须失败");

    assert_eq!(error, ExactSolidCompactionError::MissingSolid);
    assert_eq!(topology.vertices.len(), 1);
}

#[test]
fn compact_exact_solid_rejects_invalid_source_without_mutation() {
    let mut topology = topology_with_orphans();
    topology.edges[0].end_vertex = VertexId(999);
    let counts = (
        topology.vertices.len(),
        topology.edges.len(),
        topology.loops.len(),
        topology.faces.len(),
    );

    let error = compact_exact_solid_brep(&mut topology).expect_err("越界引用必须失败");

    assert!(matches!(error, ExactSolidCompactionError::InvalidSource(_)));
    assert_eq!(
        (
            topology.vertices.len(),
            topology.edges.len(),
            topology.loops.len(),
            topology.faces.len(),
        ),
        counts
    );
    assert_eq!(topology.edges[0].end_vertex, VertexId(999));
}
