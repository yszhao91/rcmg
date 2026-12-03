use alloc::{vec, vec::Vec};
use approx::assert_abs_diff_eq;
use rcmg_linalg::DenseMatrix;

use super::*;

#[derive(Clone)]
struct CircleDrag {
    initial: Vec<f64>,
    target: [f64; 2],
}

impl HierarchicalLeastSquaresProblem for CircleDrag {
    type Error = HierarchicalEvaluationError;

    fn initial_parameters(&self) -> Result<Vec<f64>, Self::Error> {
        Ok(self.initial.clone())
    }

    fn variable_count(&self) -> usize {
        2
    }

    fn level_count(&self) -> usize {
        3
    }

    fn evaluate_level(
        &self,
        level: usize,
        parameters: &[f64],
    ) -> Result<HierarchicalEvaluation, Self::Error> {
        match level {
            0 => HierarchicalEvaluation::new(
                vec![parameters[0] * parameters[0] + parameters[1] * parameters[1] - 25.0],
                DenseMatrix::from_rows(&[vec![2.0 * parameters[0], 2.0 * parameters[1]]]).unwrap(),
            ),
            1 => HierarchicalEvaluation::new(
                vec![
                    parameters[0] - self.target[0],
                    parameters[1] - self.target[1],
                ],
                DenseMatrix::from_rows(&[vec![1.0, 0.0], vec![0.0, 1.0]]).unwrap(),
            ),
            _ => HierarchicalEvaluation::new(
                vec![
                    parameters[0] - self.initial[0],
                    parameters[1] - self.initial[1],
                ],
                DenseMatrix::from_rows(&[vec![1.0, 0.0], vec![0.0, 1.0]]).unwrap(),
            ),
        }
    }
}

#[test]
fn target_moves_on_exact_nonlinear_feasible_manifold() {
    let result = solve_hierarchical(
        &CircleDrag {
            initial: vec![5.0, 0.0],
            target: [3.0, 4.0],
        },
        &HierarchicalConfig::default(),
    )
    .unwrap();
    assert!(result.level_residual_norms[0] <= 1.0e-8);
    assert_abs_diff_eq!(result.parameters[0], 3.0, epsilon = 1.0e-6);
    assert_abs_diff_eq!(result.parameters[1], 4.0, epsilon = 1.0e-6);
}

struct FixedTarget;

impl HierarchicalLeastSquaresProblem for FixedTarget {
    type Error = HierarchicalEvaluationError;

    fn initial_parameters(&self) -> Result<Vec<f64>, Self::Error> {
        Ok(vec![0.0, 0.0])
    }

    fn variable_count(&self) -> usize {
        2
    }

    fn level_count(&self) -> usize {
        2
    }

    fn evaluate_level(
        &self,
        level: usize,
        parameters: &[f64],
    ) -> Result<HierarchicalEvaluation, Self::Error> {
        if level == 0 {
            HierarchicalEvaluation::new(
                parameters.to_vec(),
                DenseMatrix::from_rows(&[vec![1.0, 0.0], vec![0.0, 1.0]]).unwrap(),
            )
        } else {
            HierarchicalEvaluation::new(
                vec![parameters[0] - 8.0, parameters[1] + 6.0],
                DenseMatrix::from_rows(&[vec![1.0, 0.0], vec![0.0, 1.0]]).unwrap(),
            )
        }
    }
}

#[test]
fn impossible_target_never_breaks_primary_constraints() {
    let result = solve_hierarchical(&FixedTarget, &HierarchicalConfig::default()).unwrap();
    assert_eq!(result.termination, HierarchicalTermination::StepConverged);
    assert_abs_diff_eq!(result.parameters[0], 0.0, epsilon = 1.0e-12);
    assert_abs_diff_eq!(result.parameters[1], 0.0, epsilon = 1.0e-12);
    assert_abs_diff_eq!(result.level_residual_norms[1], 10.0, epsilon = 1.0e-12);
}

#[test]
fn consecutive_targets_preserve_the_same_circle_branch() {
    let mut current = vec![5.0, 0.0];
    for target in [[4.9, 1.0], [4.0, 3.0], [3.0, 4.0]] {
        let result = solve_hierarchical(
            &CircleDrag {
                initial: current,
                target,
            },
            &HierarchicalConfig::default(),
        )
        .unwrap();
        current = result.parameters;
        assert!(current[1] >= 0.0);
        assert_abs_diff_eq!(
            current[0] * current[0] + current[1] * current[1],
            25.0,
            epsilon = 1.0e-7
        );
    }
}
