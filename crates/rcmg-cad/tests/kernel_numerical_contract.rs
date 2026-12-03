//! 尺度、近退化与非法容差的显式数值合同。

use rcmg_cad::assembly::*;

fn chain(component_count: usize, spacing: f32) -> Assembly {
    let mut assembly = Assembly::new(format!("scale-{spacing:e}"));
    let part_id = PartId::new(1);
    assembly.add_part_to_library(part_id, PartReference::external("part.step"));
    let components: Vec<_> = (0..component_count)
        .map(|index| {
            assembly
                .add_component(format!("part-{index}"), part_id)
                .expect("测试组件必须可创建")
        })
        .collect();
    assembly.fix_component(components[0]).unwrap();
    for pair in components.windows(2) {
        assembly
            .add_mate(MateConstraint::new_distance(
                MateEntity::planar_face(pair[0], 1),
                MateEntity::planar_face(pair[1], 1),
                spacing,
                Alignment::Aligned,
            ))
            .expect("链式距离配合必须可创建");
    }
    assembly
}

#[test]
fn chain_solver_reports_achievable_tolerance_across_coordinate_scales() {
    for spacing in [1.0e-4, 1.0, 1.0e3, 1.0e6] {
        let result = chain(64, spacing).solve().expect("有限尺度装配必须可求解");
        assert!(result.converged, "尺度 {spacing:e} 未收敛: {result:#?}");
        assert!(result.max_residual.is_finite());
        assert!(result.tolerance.coordinate_scale.is_finite());
        assert!(result.tolerance.numerical_floor.is_finite());
        assert!(result.tolerance.effective.is_finite());
        assert!(result.max_residual <= result.tolerance.effective);
        assert!(result.tolerance.effective >= result.tolerance.requested_absolute);
        assert!(result.iterations <= 2, "链式传播退化为全局反复松弛");
    }
}

#[test]
fn invalid_requested_tolerances_are_rejected_without_iteration() {
    for tolerance in [f32::NAN, f32::INFINITY, 0.0, -1.0] {
        let mut assembly = chain(2, 1.0);
        let solver = AssemblySolver::new().with_params(SolverParams {
            tolerance,
            ..SolverParams::default()
        });
        assert!(
            solver.solve(&mut assembly).is_err(),
            "非法容差 {tolerance:?} 不得进入迭代"
        );
    }
}

#[test]
fn near_degenerate_scale_never_produces_nan_or_fake_precision() {
    let result = chain(8, 1.0e-8)
        .solve()
        .expect("近退化但有限的装配应返回结构化结果");
    assert!(result.max_residual.is_finite());
    assert!(result.tolerance.effective.is_finite());
    assert!(result.max_residual <= result.tolerance.effective);
}
