//! 商业准入使用的通用精确布尔参数化语料。

use rcmg_cad::api::kernel::boolean::{
    ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation, ExactBrepBooleanResult,
    ExactBrepBooleanStrategy, execute_brep_boolean,
};
use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_cad::{ExactConvexIntersection, convex_solids_from_brep, intersect_convex_solids};
use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

const TOLERANCE: f32 = 1.0e-5;

fn options() -> ExactAnalyticBooleanPipelineOptions {
    ExactAnalyticBooleanPipelineOptions {
        geometric_tolerance: TOLERANCE,
        ..ExactAnalyticBooleanPipelineOptions::default()
    }
}

fn cuboid(origin: [f32; 3], size: [f32; 3]) -> BRepTopology {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(origin[0], origin[1], origin[2]),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .expect("立方体标架应有效");
    ExactPrimitiveFactory::cuboid(frame, size, ExactPrimitiveOptions::default())
        .expect("立方体应构造成功")
}

fn cylinder(origin: [f32; 3], radius: f32, height: f32) -> BRepTopology {
    ExactPrimitiveFactory::cylinder(
        XYZ::new(origin[0], origin[1], origin[2]),
        XYZ::new(0.0, 0.0, 1.0),
        radius,
        height,
        ExactPrimitiveOptions::default(),
    )
    .expect("圆柱体应构造成功")
}

fn assert_commercial_result(
    case: &str,
    result: &ExactBrepBooleanResult,
    expected_strategy: ExactBrepBooleanStrategy,
) {
    let audit = result.audit.as_ref().expect("非空布尔结果必须携带审计证明");
    assert!(
        audit.is_valid(),
        "{case}: 精确实体审计失败: issues={:?}, topology={:?}, diagnostics={:?}",
        audit.issues,
        audit.topology,
        audit.diagnostics
    );
    assert_eq!(
        result.strategy, expected_strategy,
        "{case}: 求值策略不符合预期"
    );
    assert_eq!(result.topology.solids.len(), 1, "{case}: 应保持单一实体");
    assert_eq!(
        result.face_sources.len(),
        result.topology.faces.len(),
        "{case}: 面来源必须完备"
    );
    assert!(
        result
            .topology
            .solids
            .iter()
            .all(|solid| result.topology.shells[solid.outer_shell.0].closed),
        "{case}: 结果外壳必须闭合"
    );
}

#[test]
fn analytic_corpus_covers_30_parameterized_cases() {
    let mut executed = 0;
    for case in 0..10 {
        let radius = 4.0 + case as f32 * 0.12;
        let result = execute_brep_boolean(
            &cylinder([0.0, 0.0, 0.0], radius, 30.0),
            &cylinder([0.0, 0.0, 8.0], radius + 2.0, 12.0),
            ExactBooleanOperation::Union,
            options(),
        )
        .unwrap_or_else(|error| panic!("analytic/shaft/{case}: {error:?}"));
        assert_commercial_result(
            &format!("analytic/shaft/{case}"),
            &result,
            ExactBrepBooleanStrategy::Analytic,
        );
        executed += 1;

        let result = execute_brep_boolean(
            &cuboid([-20.0, -15.0, 0.0], [40.0, 30.0, 6.0]),
            &cylinder(
                [-9.0 + case as f32 * 2.0, 1.5, -2.0],
                1.5 + case as f32 * 0.05,
                10.0,
            ),
            ExactBooleanOperation::Difference,
            options(),
        )
        .unwrap_or_else(|error| panic!("analytic/hole/{case}: {error:?}"));
        assert_commercial_result(
            &format!("analytic/hole/{case}"),
            &result,
            ExactBrepBooleanStrategy::Analytic,
        );
        assert!(
            result
                .topology
                .faces
                .iter()
                .any(|face| !face.inner_loops.is_empty())
        );
        executed += 1;

        let result = execute_brep_boolean(
            &cylinder([0.0, 0.0, 0.0], 8.0, 24.0),
            &cylinder([0.0, 0.0, 3.0 + case as f32 * 0.2], 3.0, 12.0),
            ExactBooleanOperation::Intersection,
            options(),
        )
        .unwrap_or_else(|error| panic!("analytic/intersection/{case}: {error:?}"));
        assert_commercial_result(
            &format!("analytic/intersection/{case}"),
            &result,
            ExactBrepBooleanStrategy::Analytic,
        );
        executed += 1;
    }
    assert_eq!(executed, 30);
}

#[test]
fn coplanar_tangent_tolerance_corpus_covers_30_cases() {
    let mut executed = 0;
    for case in 0..10 {
        let shift = 2.0 + case as f32 * 0.35;
        let result = execute_brep_boolean(
            &cuboid([0.0, 0.0, 0.0], [20.0, 16.0, 8.0]),
            &cuboid([shift, 3.0, 0.0], [20.0, 10.0, 8.0]),
            ExactBooleanOperation::Union,
            options(),
        )
        .unwrap_or_else(|error| panic!("coplanar/union/{case}: {error:?}"));
        assert_commercial_result(
            &format!("coplanar/union/{case}"),
            &result,
            ExactBrepBooleanStrategy::ConvexPlanar,
        );
        executed += 1;

        let cut_y = -6.0 + case as f32 * 0.4;
        let result = execute_brep_boolean(
            &cuboid([-10.0, -10.0, 0.0], [20.0, 20.0, 8.0]),
            &cuboid([0.0, cut_y, 0.0], [18.0, 8.0, 8.0]),
            ExactBooleanOperation::Difference,
            options(),
        )
        .unwrap_or_else(|error| panic!("coplanar/difference/{case}: {error:?}"));
        assert_commercial_result(
            &format!("coplanar/difference/{case}"),
            &result,
            ExactBrepBooleanStrategy::ConvexPlanar,
        );
        executed += 1;

        let target = cuboid([0.0, 0.0, 0.0], [10.0, 10.0, 10.0]);
        if case < 5 {
            let penetration = TOLERANCE * (0.5 + case as f32 * 0.25);
            let tool = cuboid([10.0 - penetration, 1.0, 1.0], [5.0, 8.0, 8.0]);
            let target_cell = convex_solids_from_brep(&target, "target", TOLERANCE).unwrap();
            let tool_cell = convex_solids_from_brep(&tool, "tool", TOLERANCE).unwrap();
            assert!(matches!(
                intersect_convex_solids(&target_cell[0], &tool_cell[0], TOLERANCE),
                Ok(ExactConvexIntersection::LowerDimensional)
            ));
        } else {
            let penetration = TOLERANCE * (2.5 + (case - 5) as f32 * 0.5);
            let result = execute_brep_boolean(
                &target,
                &cuboid([10.0 - penetration, 1.0, 1.0], [5.0, 8.0, 8.0]),
                ExactBooleanOperation::Union,
                options(),
            )
            .unwrap_or_else(|error| panic!("tolerance/thin-overlap/{case}: {error:?}"));
            assert_commercial_result(
                &format!("tolerance/thin-overlap/{case}"),
                &result,
                ExactBrepBooleanStrategy::ConvexPlanar,
            );
        }
        executed += 1;
    }
    assert_eq!(executed, 30);
}

#[test]
fn chained_feature_corpus_covers_20_cases() {
    let mut executed = 0;
    for case in 0..10 {
        let mut plate = cuboid([-24.0, -16.0, 0.0], [48.0, 32.0, 6.0]);
        for (step_index, x) in [-12.0 + case as f32 * 0.1, 12.0 - case as f32 * 0.1]
            .into_iter()
            .enumerate()
        {
            let step = execute_brep_boolean(
                &plate,
                &cylinder([x, 0.0, -2.0], 2.0, 10.0),
                ExactBooleanOperation::Difference,
                options(),
            )
            .unwrap_or_else(|error| panic!("chain/plate/{case}: {error:?}"));
            assert_commercial_result(
                &format!("chain/plate/{case}/{step_index}"),
                &step,
                ExactBrepBooleanStrategy::Analytic,
            );
            plate = step.topology;
        }
        plate.validate().unwrap();
        assert_eq!(plate.solids.len(), 1);
        assert_eq!(
            plate
                .faces
                .iter()
                .filter(|face| !face.inner_loops.is_empty())
                .count(),
            2
        );
        executed += 1;

        let mut shaft = cylinder([0.0, 0.0, 0.0], 4.0, 36.0);
        for (step_index, (z, radius)) in [(7.0, 6.0), (22.0, 5.5 + case as f32 * 0.03)]
            .into_iter()
            .enumerate()
        {
            let step = execute_brep_boolean(
                &shaft,
                &cylinder([0.0, 0.0, z], radius, 6.0),
                ExactBooleanOperation::Union,
                options(),
            )
            .unwrap_or_else(|error| panic!("chain/shaft/{case}: {error:?}"));
            assert_commercial_result(
                &format!("chain/shaft/{case}/{step_index}"),
                &step,
                ExactBrepBooleanStrategy::Analytic,
            );
            shaft = step.topology;
        }
        shaft.validate().unwrap();
        assert_eq!(shaft.solids.len(), 1);
        executed += 1;
    }
    assert_eq!(executed, 20);
}

#[test]
fn offset_hole_case_allows_counterpart_graph_refinement() {
    let case = 5;
    let result = execute_brep_boolean(
        &cuboid([-20.0, -15.0, 0.0], [40.0, 30.0, 6.0]),
        &cylinder(
            [-9.0 + case as f32 * 2.0, 1.5, -2.0],
            1.5 + case as f32 * 0.05,
            10.0,
        ),
        ExactBooleanOperation::Difference,
        options(),
    )
    .expect("偏置圆孔应允许另一操作数先细化共享交线图");
    assert_commercial_result(
        "analytic/hole/5/refinement-order",
        &result,
        ExactBrepBooleanStrategy::Analytic,
    );
    assert!(
        result
            .topology
            .faces
            .iter()
            .any(|face| !face.inner_loops.is_empty())
    );
}
