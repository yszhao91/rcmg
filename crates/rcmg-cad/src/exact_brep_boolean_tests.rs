//! 精确布尔统一结果门禁验收。

use super::*;
use crate::exact_primitives::{ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions};
use rcmg_core::XYZ;
use rcmg_topo::EdgeOrientation;

pub(super) fn cuboid_result() -> ExactBrepBooleanResult {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(-5.0, -4.0, -3.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .expect("标准正交坐标架必须有效");
    let mut topology =
        ExactPrimitiveFactory::cuboid(frame, [10.0, 8.0, 6.0], ExactPrimitiveOptions::default())
            .expect("长方体必须可构造");
    let face_sources = (0..topology.faces.len())
        .map(|index| {
            vec![ExactBrepFaceSource {
                operand: BooleanOperandSide::Target,
                face: FaceId(index),
            }]
        })
        .collect();
    topology.add_vertex(XYZ::new(100.0, 100.0, 100.0));
    ExactBrepBooleanResult {
        topology,
        face_sources,
        retained: crate::exact_brep_boolean::ExactBrepBooleanRetained::default(),
        strategy: ExactBrepBooleanStrategy::ConvexPlanar,
        audit: None,
    }
}

#[test]
fn result_gate_compacts_orphans_and_preserves_face_lineage() {
    let candidate = cuboid_result();
    let vertex_count = candidate.topology.vertices.len();
    let expected_lineage = candidate.face_sources.clone();

    let result = finalize_boolean_result(candidate, 1.0e-6).expect("有效候选必须通过门禁");

    assert_eq!(result.topology.vertices.len(), vertex_count - 1);
    assert_eq!(result.face_sources, expected_lineage);
    assert!(result.audit.as_ref().is_some_and(|audit| audit.is_valid()));
}

#[test]
fn result_gate_rejects_orientation_damage() {
    let mut candidate = cuboid_result();
    let boundary = candidate.topology.faces[0].outer_loop;
    let occurrence = &mut candidate.topology.loops[boundary.0].edges[0];
    occurrence.orientation = match occurrence.orientation {
        EdgeOrientation::Forward => EdgeOrientation::Reversed,
        EdgeOrientation::Reversed => EdgeOrientation::Forward,
    };

    let error =
        finalize_boolean_result(candidate, 1.0e-6).expect_err("方向不一致的候选不得离开布尔内核");
    assert!(matches!(
        error,
        ExactBrepBooleanError::InvalidResult {
            stage: "solid_audit",
            ..
        }
    ));
}
