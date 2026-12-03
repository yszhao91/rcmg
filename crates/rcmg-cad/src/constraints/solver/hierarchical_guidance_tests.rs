//! 连续机构拖拽对严格分层求解的集成验证。

use rcmg_core::XYZ;

use crate::constraints::{Constraint, ConstraintSolver, GeometricEntity};

use super::{ConstraintSolveWorkspace, TransientSolveGoal};

#[test]
fn continuous_four_bar_drag_preserves_lengths_and_branch() {
    let ground_a = XYZ::new(0.0, 0.0, 0.0);
    let ground_d = XYZ::new(6.0, 0.0, 0.0);
    let initial_c = crank_point(ground_d, 120.0);
    let initial_b = upper_circle_intersection(ground_a, 3.0, initial_c, 4.0);
    let mut solver = ConstraintSolver::new();
    let a = solver.add_entity(GeometricEntity::Point(ground_a));
    let b = solver.add_entity(GeometricEntity::Point(initial_b));
    let c = solver.add_entity(GeometricEntity::Point(initial_c));
    let d = solver.add_entity(GeometricEntity::Point(ground_d));
    solver.fix_entity(a);
    solver.fix_entity(d);
    for constraint in [
        Constraint::Distance {
            entity_a: a,
            entity_b: b,
            distance: 3.0,
        },
        Constraint::Distance {
            entity_a: b,
            entity_b: c,
            distance: 4.0,
        },
        Constraint::Distance {
            entity_a: c,
            entity_b: d,
            distance: 3.0,
        },
    ] {
        solver.add_constraint(constraint).unwrap();
    }

    let mut workspace = ConstraintSolveWorkspace::default();
    for angle in [116.0, 112.0, 108.0, 104.0, 100.0] {
        let target = crank_point(ground_d, angle);
        let result = solver
            .solve_guided_affected_with_workspace(
                &[c],
                &[TransientSolveGoal::point_position(c, target)],
                &mut workspace,
            )
            .unwrap();
        assert!(result.converged, "angle={angle}, result={result:?}");
        assert!(result.residual <= 1.0e-6, "angle={angle}");
        assert!(result.transient_goal_residuals[0].residual <= 1.0e-4);
        let point_b = point(&solver, b);
        let point_c = point(&solver, c);
        assert!(point_b.y > 0.0, "四杆机构不应跨越装配分支: {point_b:?}");
        assert_distance(ground_a, point_b, 3.0);
        assert_distance(point_b, point_c, 4.0);
        assert_distance(point_c, ground_d, 3.0);
        assert_distance(point_c, target, 0.0);
    }
}

fn crank_point(center: XYZ<f32>, degrees: f32) -> XYZ<f32> {
    let angle = degrees.to_radians();
    XYZ::new(
        center.x + 3.0 * angle.cos(),
        center.y + 3.0 * angle.sin(),
        0.0,
    )
}

fn upper_circle_intersection(
    first: XYZ<f32>,
    first_radius: f32,
    second: XYZ<f32>,
    second_radius: f32,
) -> XYZ<f32> {
    let delta = second - first;
    let distance = delta.length();
    let along =
        (first_radius.powi(2) - second_radius.powi(2) + distance.powi(2)) / (2.0 * distance);
    let height = (first_radius.powi(2) - along.powi(2)).max(0.0).sqrt();
    let direction = delta / distance;
    XYZ::new(
        first.x + along * direction.x - height * direction.y,
        first.y + along * direction.y + height * direction.x,
        0.0,
    )
}

fn point(solver: &ConstraintSolver, id: crate::constraints::EntityId) -> XYZ<f32> {
    match solver.get_entity(id) {
        Some(GeometricEntity::Point(point)) => *point,
        value => panic!("期望点实体，实际为 {value:?}"),
    }
}

fn assert_distance(first: XYZ<f32>, second: XYZ<f32>, expected: f32) {
    let error = ((first - second).length() - expected).abs();
    assert!(error <= 1.0e-4, "距离误差 {error}");
}
