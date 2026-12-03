//! 开放交线端点在有界数值误差带内锚定并物化的契约。

use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_cad::{
    ExactAnalyticSurface, ExactIntersectionCurve3, ExactIntersectionGraph, ExactLine,
    IntersectionFaceRef, IntersectionMaterializeOptions, IntersectionOperand,
    materialize_open_chain_on_face,
};
use rcmg_core::XYZ;
use rcmg_topo::SurfaceGeometry;

#[test]
fn open_chain_endpoints_use_bounded_boundary_recovery_and_shared_vertices() {
    let frame =
        ExactPrimitiveFrame::from_xy(XYZ::ZERO, XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.0, 1.0, 0.0))
            .unwrap();
    let mut topology =
        ExactPrimitiveFactory::cuboid(frame, [10.0, 10.0, 1.0], ExactPrimitiveOptions::default())
            .unwrap();
    let face_id = topology
        .faces
        .iter()
        .find(|face| match face.surface {
            SurfaceGeometry::Plane(plane) => {
                (plane.origin.z - 1.0).abs() <= 1.0e-6
                    && plane.u_axis.cross(plane.v_axis).normalize().z.abs() > 0.9
            }
            _ => false,
        })
        .map(|face| face.id)
        .expect("立方体必须包含顶面");
    let surface = ExactAnalyticSurface::from_geometry(&topology.faces[face_id.0].surface).unwrap();
    let start = XYZ::new(32.0e-6, 5.0, 1.0);
    let end = XYZ::new(10.0 - 32.0e-6, 5.0, 1.0);
    let mut graph = ExactIntersectionGraph::new(1.0e-6).unwrap();
    let face = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id,
    };
    let edge = graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine {
                origin: start,
                direction: end - start,
            }),
            (0.0, 1.0),
            face,
            IntersectionFaceRef {
                operand: IntersectionOperand::Tool(0),
                face_id: rcmg_topo::FaceId(0),
            },
            String::from("bounded-open-chain"),
        )
        .unwrap();

    let result = materialize_open_chain_on_face(
        &mut topology,
        &graph,
        &[edge],
        face,
        surface,
        &[],
        IntersectionMaterializeOptions::default(),
    )
    .unwrap();

    assert!(result.start_anchor.boundary.distance > 1.0e-6);
    assert!(result.start_anchor.boundary.distance < 64.0e-6);
    assert!(result.end_anchor.boundary.distance > 1.0e-6);
    assert!(result.end_anchor.boundary.distance < 64.0e-6);
    for anchor in [result.start_anchor, result.end_anchor] {
        let vertex = &topology.vertices[anchor.vertex_id.0];
        assert_eq!(anchor.point, vertex.point);
        assert!(vertex.tolerance >= anchor.boundary.distance);
    }
    topology.validate().unwrap();
}
