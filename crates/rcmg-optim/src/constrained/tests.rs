use super::*;
use rcmg_linalg::DenseMatrix;

struct CircleProblem;

impl ConstrainedProblem for CircleProblem {
    fn variable_count(&self) -> usize {
        2
    }
    fn evaluate(&self, x: &[f64]) -> Result<ConstrainedEvaluation, ConstrainedEvaluationError> {
        ConstrainedEvaluation::new(
            (x[0] - 2.0).powi(2) + (x[1] - 1.0).powi(2),
            vec![2.0 * (x[0] - 2.0), 2.0 * (x[1] - 1.0)],
            vec![x[0] * x[0] + x[1] * x[1] - 1.0],
            DenseMatrix::from_rows(&[vec![2.0 * x[0], 2.0 * x[1]]]).unwrap(),
            vec![-x[1]],
            DenseMatrix::from_rows(&[vec![0.0, -1.0]]).unwrap(),
        )
    }
}

#[test]
fn sqp_solves_equality_and_inequality_problem() {
    let result = solve_constrained(
        &CircleProblem,
        &[0.7, 0.7],
        &VariableBounds::unbounded(2),
        &ConstrainedConfig::default(),
    )
    .unwrap();
    assert!(matches!(
        result.termination,
        ConstrainedTermination::Converged | ConstrainedTermination::StepConverged
    ));
    assert!(result.feasibility < 1.0e-6);
}

#[test]
fn augmented_lagrangian_uses_same_problem_contract() {
    let config = ConstrainedConfig {
        method: ConstrainedMethod::AugmentedLagrangian,
        max_iterations: 300,
        ..ConstrainedConfig::default()
    };
    let bounds = VariableBounds {
        lower: vec![0.0, 0.0],
        upper: vec![1.0, 1.0],
    };
    let result = solve_constrained(&CircleProblem, &[0.5, 0.5], &bounds, &config).unwrap();
    assert!(result.feasibility < 1.0e-5);
}
