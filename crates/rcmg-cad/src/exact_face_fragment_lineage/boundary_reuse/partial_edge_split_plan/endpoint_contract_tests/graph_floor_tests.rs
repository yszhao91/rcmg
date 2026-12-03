//! 原图累计数值预算的尺度限制显式保留；不以夹具正例冒称微小图段已支持。
use super::*;

#[test]
fn original_sub_floor_segment_is_explicitly_rejected_by_graph_admission() {
    let mut graph = ExactIntersectionGraph::new(2f32.powi(-40)).unwrap();
    let face = IntersectionFaceRef {
        operand: IntersectionOperand::Target,
        face_id: FaceId(0),
    };
    let error = graph
        .add_segment(
            ExactIntersectionCurve3::Line(ExactLine {
                origin: XYZ::new(0., 0., 0.),
                direction: XYZ::new(2f32.powi(-24), 0., 0.),
            }),
            (0., 1.),
            face,
            IntersectionFaceRef {
                operand: IntersectionOperand::Tool(0),
                ..face
            },
            "原短段仍受既有8ULP累计预算下限约束".into(),
        )
        .unwrap_err();
    assert_eq!(error, crate::IntersectionGraphError::DegenerateSegment);
}
