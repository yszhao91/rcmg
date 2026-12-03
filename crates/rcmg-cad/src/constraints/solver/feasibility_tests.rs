//! 优化停止条件与 CAD 工程可行性合同的回归测试。

use super::*;
use crate::constraints::{Constraint, GeometricEntity};
use rcmg_core::XYZ;

#[test]
fn engineering_feasibility_is_independent_from_optimizer_stop_tolerance() {
    let params = SolverParams {
        tolerance: 1.0e-8,
        feasibility_tolerance: 1.0e-3,
        state_preference_weight: 1.0e-5,
        ..SolverParams::default()
    };
    let mut solver = ConstraintSolver::new().with_params(params.clone());
    let start = solver.add_entity(GeometricEntity::Point(XYZ::new(-20.0, 12.5, 0.0)));
    let end = solver.add_entity(GeometricEntity::Point(XYZ::new(19.75, 12.5, 0.0)));
    solver
        .add_constraint(Constraint::Distance {
            entity_a: start,
            entity_b: end,
            distance: 80.0,
        })
        .unwrap();

    let result = solver.solve().unwrap();

    assert!(result.converged, "工程可行解不应因优化停止原因被回滚: {result:#?}");
    assert!(result.residual <= params.feasibility_tolerance);
    assert!(params.accepts_residual(result.residual.into()));
    assert!(!params.accepts_residual(f64::NAN));
}

#[test]
fn conflict_analysis_uses_the_same_default_feasibility_contract() {
    assert_eq!(
        ConflictAnalysisOptions::default().tolerance,
        DEFAULT_FEASIBILITY_TOLERANCE
    );
}
