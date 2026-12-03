//! 商业准入使用的布尔与圆角生命周期契约。

use rcmg_cad::api::kernel::boolean::{
    ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation, execute_brep_boolean,
};
use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_cad::exact_standard_feature_kernels::register_standard_exact_feature_kernels;
use rcmg_cad::{
    ExactBlendContinuity, ExactFeatureDefinition, ExactFeatureError, ExactFeatureKernelResult,
    ExactFeatureRegistry, ExactFilletCornerMode, ExactFilletDefinition, ExactRadiusLaw,
    ExactResolvedSubshape, ExactSolidAuditOptions, ExactSubshapeKind, ExactSubshapeReference,
    audit_exact_solid,
};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, FaceId};

const TOLERANCE: f32 = 1.0e-5;

fn frame(origin: [f32; 3]) -> ExactPrimitiveFrame {
    ExactPrimitiveFrame::from_xy(
        XYZ::new(origin[0], origin[1], origin[2]),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .expect("测试标架应有效")
}

fn cuboid(origin: [f32; 3], size: [f32; 3]) -> BRepTopology {
    ExactPrimitiveFactory::cuboid(frame(origin), size, ExactPrimitiveOptions::default())
        .expect("测试长方体应有效")
}

fn cylinder(origin: [f32; 3], radius: f32, height: f32) -> BRepTopology {
    ExactPrimitiveFactory::cylinder(
        XYZ::new(origin[0], origin[1], origin[2]),
        XYZ::new(0.0, 0.0, 1.0),
        radius,
        height,
        ExactPrimitiveOptions::default(),
    )
    .expect("测试圆柱应有效")
}

fn assert_solid(topology: &BRepTopology) {
    let audit = audit_exact_solid(
        topology,
        ExactSolidAuditOptions {
            tolerance: TOLERANCE,
            expected_solid_count: Some(1),
            ..ExactSolidAuditOptions::default()
        },
    );
    assert!(audit.is_valid(), "严格实体审计失败: {audit:#?}");
}

fn face_vertices(topology: &BRepTopology, face_id: FaceId) -> Vec<XYZ<f32>> {
    topology.loops[topology.faces[face_id.0].outer_loop.0]
        .edges
        .iter()
        .map(|occurrence| {
            let edge = &topology.edges[occurrence.edge_id.0];
            let vertex = match occurrence.orientation {
                EdgeOrientation::Forward => edge.start_vertex,
                EdgeOrientation::Reversed => edge.end_vertex,
            };
            topology.vertices[vertex.0].point
        })
        .collect()
}

#[test]
fn boolean_failure_is_atomic_and_surviving_reference_crosses_rebuilds() {
    let target = cuboid([-20.0, -15.0, 0.0], [40.0, 30.0, 6.0]);
    let mut invalid_tool = cylinder([-8.0, 0.0, -2.0], 2.5, 10.0);
    invalid_tool.shells[0].faces.push(FaceId(usize::MAX));
    let target_before = format!("{target:#?}");
    let tool_before = format!("{invalid_tool:#?}");
    execute_brep_boolean(
        &target,
        &invalid_tool,
        ExactBooleanOperation::Difference,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .expect_err("无效刀具体必须被拒绝");
    assert_eq!(format!("{target:#?}"), target_before);
    assert_eq!(format!("{invalid_tool:#?}"), tool_before);
    assert_solid(&target);

    let first = execute_brep_boolean(
        &target,
        &cylinder([-8.0, 0.0, -2.0], 2.5, 10.0),
        ExactBooleanOperation::Difference,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .expect("第一次通孔应成功");
    assert_solid(&first.topology);
    let stable_face = first
        .topology
        .faces
        .iter()
        .find(|face| {
            face_vertices(&first.topology, face.id)
                .iter()
                .all(|point| (point.x + 20.0).abs() <= TOLERANCE)
        })
        .map(|face| face.id)
        .expect("应找到不受通孔影响的左侧面");
    let reference = ExactSubshapeReference::face(&first.topology, stable_face, TOLERANCE)
        .expect("应创建稳定面引用");

    let second = execute_brep_boolean(
        &first.topology,
        &cylinder([8.0, 0.0, -2.0], 2.0, 10.0),
        ExactBooleanOperation::Difference,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .expect("第二次通孔应成功");
    assert_solid(&second.topology);
    assert!(matches!(
        reference.resolve(&second.topology),
        Ok(ExactResolvedSubshape::Face(_))
    ));
}

fn registry() -> ExactFeatureRegistry {
    let mut registry = ExactFeatureRegistry::new();
    register_standard_exact_feature_kernels(&mut registry, TOLERANCE)
        .expect("标准特征内核应注册成功");
    registry
}

fn vertical_edges(topology: &BRepTopology, height: f32) -> Vec<EdgeId> {
    topology
        .edges
        .iter()
        .filter(|edge| matches!(edge.curve, CurveGeometry::Line { .. }))
        .filter(|edge| {
            let start = topology.vertices[edge.start_vertex.0].point;
            let end = topology.vertices[edge.end_vertex.0].point;
            let delta = end - start;
            delta.x.abs() <= TOLERANCE
                && delta.y.abs() <= TOLERANCE
                && (delta.z.abs() - height).abs() <= TOLERANCE
        })
        .map(|edge| edge.id)
        .collect()
}

fn fillet(topology: &BRepTopology, edge: EdgeId, radius: f32) -> ExactFeatureDefinition {
    ExactFeatureDefinition::Fillet(ExactFilletDefinition {
        edges: vec![
            ExactSubshapeReference::edge(topology, edge, TOLERANCE).expect("应创建稳定边引用"),
        ],
        radius: ExactRadiusLaw::Constant(radius),
        continuity: ExactBlendContinuity::TangentG1,
        corner_mode: ExactFilletCornerMode::RollingBall,
        tangent_propagation: false,
    })
}

fn assert_result_references(input: &BRepTopology, result: &ExactFeatureKernelResult) {
    for reference in &result.deleted {
        reference
            .resolve(input)
            .expect("删除引用必须可在源拓扑解析");
    }
    for evolution in &result.modified {
        evolution
            .source
            .resolve(input)
            .expect("修改源引用必须可在源拓扑解析");
        for reference in &evolution.results {
            reference
                .resolve(&result.topology)
                .expect("修改结果引用必须可在结果拓扑解析");
        }
    }
    for reference in &result.generated {
        reference
            .resolve(&result.topology)
            .expect("生成引用必须可在结果拓扑解析");
    }
}

#[test]
fn fillet_generated_reference_survives_a_disjoint_followup_feature() {
    let input = cuboid([0.0, 0.0, 0.0], [40.0, 28.0, 10.0]);
    let edges = vertical_edges(&input, 10.0);
    assert_eq!(edges.len(), 4);
    let first = registry()
        .execute(&input, &fillet(&input, edges[0], 1.0))
        .expect("第一次圆角应成功");
    assert_result_references(&input, &first);
    assert_solid(&first.topology);
    let generated_face = first
        .generated
        .iter()
        .find(|reference| reference.kind == ExactSubshapeKind::Face)
        .copied()
        .expect("圆角必须报告生成面");

    let second = registry()
        .execute(&first.topology, &fillet(&first.topology, edges[2], 0.8))
        .expect("不相邻棱边上的第二次圆角应成功");
    assert_result_references(&first.topology, &second);
    assert_solid(&second.topology);
    assert!(matches!(
        generated_face.resolve(&second.topology),
        Ok(ExactResolvedSubshape::Face(_))
    ));
}

#[test]
fn fillet_failure_diagnostic_is_stable_actionable_and_atomic() {
    let input = cuboid([0.0, 0.0, 0.0], [30.0, 20.0, 8.0]);
    let edge = vertical_edges(&input, 8.0)[0];
    let definition = fillet(&input, edge, 50.0);
    let before = format!("{input:#?}");
    let first = registry()
        .execute(&input, &definition)
        .expect_err("超限圆角必须失败");
    let second = registry()
        .execute(&input, &definition)
        .expect_err("重复超限圆角必须失败");
    assert_eq!(first, second, "相同输入必须返回确定性诊断");
    assert_eq!(format!("{input:#?}"), before, "失败不得修改源拓扑");
    match first {
        ExactFeatureError::Kernel { code, message } => {
            assert_eq!(code, "FILLET_RADIUS_LIMIT");
            assert!(message.contains("切距"));
            assert!(message.contains("可用距离"));
        }
        error => panic!("应返回稳定内核诊断，实际为 {error:?}"),
    }
}
