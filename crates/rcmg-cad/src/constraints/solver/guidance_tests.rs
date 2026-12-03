use super::{
    ConstraintSolveWorkspace, ConstraintSolver, DOFStatus, TransientSolveGoal,
};
use crate::constraints::{Constraint, GeometricEntity};
use rcmg_core::XYZ;

#[test]
fn transient_goal_moves_only_its_disconnected_underconstrained_region() {
    let mut solver = ConstraintSolver::new();
    let moving = solver.add_entity(GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)));
    let untouched = solver.add_entity(GeometricEntity::Point(XYZ::new(20.0, 0.0, 0.0)));
    let goal = TransientSolveGoal::point_position(moving, XYZ::new(4.0, 3.0, 0.0));
    let result = solver
        .solve_guided_affected_with_workspace(
            &[moving],
            &[goal],
            &mut ConstraintSolveWorkspace::default(),
        )
        .expect("瞬态目标必须可以求解孤立欠约束点");

    assert!(result.converged);
    assert_eq!(result.region_count, 1);
    assert!(matches!(result.dof_status, DOFStatus::UnderConstrained(_)));
    assert!(
        result.transient_goal_residuals[0].residual < 1.0e-4,
        "目标未命中: position={:?}, residual={}, termination={:?}",
        point_position(&solver, moving),
        result.transient_goal_residuals[0].residual,
        result.termination,
    );
    assert_eq!(point_position(&solver, untouched), XYZ::new(20.0, 0.0, 0.0));
}

#[test]
fn fixed_point_preserves_hard_state_and_reports_unreached_goal() {
    let mut solver = ConstraintSolver::new();
    let point = solver.add_entity(GeometricEntity::Point(XYZ::new(1.0, 2.0, 0.0)));
    solver.fix_entity(point);
    let goal = TransientSolveGoal::point_position(point, XYZ::new(8.0, 2.0, 0.0));
    let result = solver
        .solve_guided_affected_with_workspace(
            &[point],
            &[goal],
            &mut ConstraintSolveWorkspace::default(),
        )
        .expect("完全约束点应保持有效求解并报告目标未命中");

    assert!(result.converged);
    assert_eq!(result.dof_status, DOFStatus::FullyConstrained);
    assert!((result.transient_goal_residuals[0].residual - 7.0).abs() < 1.0e-5);
    assert_eq!(point_position(&solver, point), XYZ::new(1.0, 2.0, 0.0));
}

#[test]
fn transient_goal_uses_remaining_dof_without_breaking_distance_constraint() {
    let mut solver = ConstraintSolver::new();
    let anchor = solver.add_entity(GeometricEntity::Point(XYZ::new(0.0, 0.0, 0.0)));
    let endpoint = solver.add_entity(GeometricEntity::Point(XYZ::new(5.0, 0.0, 0.0)));
    solver.fix_entity(anchor);
    solver
        .add_constraint(Constraint::Distance {
            entity_a: anchor,
            entity_b: endpoint,
            distance: 5.0,
        })
        .expect("定长杆约束有效");
    let goal = TransientSolveGoal::point_position(endpoint, XYZ::new(3.0, 4.0, 0.0));
    let result = solver
        .solve_guided_affected_with_workspace(
            &[endpoint],
            &[goal],
            &mut ConstraintSolveWorkspace::default(),
        )
        .expect("瞬态目标必须沿定长约束剩余自由度移动");

    assert!(
        result.converged,
        "硬约束残差={}, 目标残差={}, position={:?}, termination={:?}",
        result.residual,
        result.transient_goal_residuals[0].residual,
        point_position(&solver, endpoint),
        result.termination,
    );
    assert!(result.residual < 1.0e-5);
    assert!(result.transient_goal_residuals[0].residual < 1.0e-4);
    let solved = point_position(&solver, endpoint);
    assert!((solved.x - 3.0).abs() < 1.0e-4 && (solved.y - 4.0).abs() < 1.0e-4);
}

fn point_position(solver: &ConstraintSolver, id: crate::constraints::EntityId) -> XYZ<f32> {
    match solver.get_entity(id) {
        Some(GeometricEntity::Point(point)) => *point,
        _ => panic!("测试实体必须是点"),
    }
}
