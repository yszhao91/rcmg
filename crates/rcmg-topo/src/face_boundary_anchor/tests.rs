use super::locate_face_boundary_point;
use crate::{
    BRepTopology, CurveGeometry, EdgeProjectionOptions, FaceBoundaryAnchorError, OrientedEdge,
    SurfaceGeometry,
};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

#[test]
fn co_located_boundary_vertices_form_one_nearest_anchor_cluster() {
    let mut topology = BRepTopology::new();
    let first_start = topology.add_vertex(XYZ::ZERO);
    let second_start = topology.add_vertex(XYZ::ZERO);
    let first_end = topology.add_vertex(XYZ::new(1.0, 0.0, 0.0));
    let second_end = topology.add_vertex(XYZ::new(0.0, 1.0, 0.0));
    let farther_start = topology.add_vertex(XYZ::new(2.0e-4, 0.0, 0.0));
    let farther_end = topology.add_vertex(XYZ::new(1.0, 2.0e-4, 0.0));
    let first = topology.add_edge(
        first_start,
        first_end,
        CurveGeometry::Line {
            start: XYZ::ZERO,
            end: XYZ::new(1.0, 0.0, 0.0),
        },
        (0.0, 1.0),
    );
    let second = topology.add_edge(
        second_start,
        second_end,
        CurveGeometry::Line {
            start: XYZ::ZERO,
            end: XYZ::new(0.0, 1.0, 0.0),
        },
        (0.0, 1.0),
    );
    let farther = topology.add_edge(
        farther_start,
        farther_end,
        CurveGeometry::Line {
            start: XYZ::new(2.0e-4, 0.0, 0.0),
            end: XYZ::new(1.0, 2.0e-4, 0.0),
        },
        (0.0, 1.0),
    );
    let boundary = topology.add_loop(true);
    topology.loops[boundary.0].edges.extend([
        OrientedEdge::forward(first),
        OrientedEdge::forward(second),
        OrientedEdge::forward(farther),
    ]);
    let face = topology.add_face(
        SurfaceGeometry::Plane(PlaneSurface::new(
            XYZ::ZERO,
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        )),
        boundary,
    );
    let options = EdgeProjectionOptions {
        geometric_tolerance: 1.0e-3,
        ..EdgeProjectionOptions::default()
    };

    let location = locate_face_boundary_point(&topology, face, XYZ::ZERO, options).unwrap();

    assert_eq!(location.edge_id, first);
    assert_eq!(location.point, XYZ::ZERO);
}

#[test]
fn overlapping_smooth_edge_interiors_form_one_anchor_location() {
    let (topology, face, first) = two_line_face(
        (XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0)),
        (XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0)),
    );

    let location = locate_face_boundary_point(
        &topology,
        face,
        XYZ::new(0.5, 0.0, 0.0),
        EdgeProjectionOptions::default(),
    )
    .expect("同一光滑边界位置不应因分片边 ID 不同而歧义");

    assert_eq!(location.edge_id, first);
}

#[test]
fn crossing_edge_interiors_remain_ambiguous() {
    let (topology, face, _) = two_line_face(
        (XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0)),
        (XYZ::new(0.5, -1.0, 0.0), XYZ::new(0.5, 1.0, 0.0)),
    );

    let error = locate_face_boundary_point(
        &topology,
        face,
        XYZ::new(0.5, 0.0, 0.0),
        EdgeProjectionOptions::default(),
    )
    .expect_err("横截边界必须保持歧义");

    assert_eq!(error, FaceBoundaryAnchorError::AmbiguousBoundary);
}

#[test]
fn accumulated_vertex_certificates_merge_a_quantized_corner() {
    let mut topology = BRepTopology::new();
    let first_start = topology.add_vertex(XYZ::new(-1.0, 0.0, 0.0));
    let first_end = topology.add_vertex(XYZ::new(0.499_98, 0.0, 0.0));
    let second_start = topology.add_vertex(XYZ::new(0.500_02, 0.0, 0.0));
    let second_end = topology.add_vertex(XYZ::new(0.5, 1.0, 0.0));
    topology.vertices[first_end.0].tolerance = 5.0e-5;
    topology.vertices[second_start.0].tolerance = 5.0e-5;
    let first = topology.add_edge(
        first_start,
        first_end,
        CurveGeometry::Line {
            start: XYZ::new(-1.0, 0.0, 0.0),
            end: XYZ::new(0.499_98, 0.0, 0.0),
        },
        (0.0, 1.0),
    );
    let second = topology.add_edge(
        second_start,
        second_end,
        CurveGeometry::Line {
            start: XYZ::new(0.500_02, 0.0, 0.0),
            end: XYZ::new(0.5, 1.0, 0.0),
        },
        (0.0, 1.0),
    );
    let boundary = topology.add_loop(true);
    topology.loops[boundary.0]
        .edges
        .extend([OrientedEdge::forward(first), OrientedEdge::forward(second)]);
    let face = topology.add_face(
        SurfaceGeometry::Plane(PlaneSurface::new(
            XYZ::ZERO,
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        )),
        boundary,
    );
    let options = EdgeProjectionOptions {
        geometric_tolerance: 3.0e-5,
        ..EdgeProjectionOptions::default()
    };

    locate_face_boundary_point(&topology, face, XYZ::new(0.5, 0.0, 0.0), options)
        .expect("重叠的端点误差证书应形成一个拓扑角点");
}

fn two_line_face(
    first_points: (XYZ<f32>, XYZ<f32>),
    second_points: (XYZ<f32>, XYZ<f32>),
) -> (BRepTopology, crate::FaceId, crate::EdgeId) {
    let mut topology = BRepTopology::new();
    let first_start = topology.add_vertex(first_points.0);
    let first_end = topology.add_vertex(first_points.1);
    let second_start = topology.add_vertex(second_points.0);
    let second_end = topology.add_vertex(second_points.1);
    let first = topology.add_edge(
        first_start,
        first_end,
        CurveGeometry::Line {
            start: first_points.0,
            end: first_points.1,
        },
        (0.0, 1.0),
    );
    let second = topology.add_edge(
        second_start,
        second_end,
        CurveGeometry::Line {
            start: second_points.0,
            end: second_points.1,
        },
        (0.0, 1.0),
    );
    let boundary = topology.add_loop(true);
    topology.loops[boundary.0]
        .edges
        .extend([OrientedEdge::forward(first), OrientedEdge::forward(second)]);
    let face = topology.add_face(
        SurfaceGeometry::Plane(PlaneSurface::new(
            XYZ::ZERO,
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        )),
        boundary,
    );
    (topology, face, first)
}
