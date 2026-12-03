//! 硬约束、瞬态目标和状态保持组成的统一最小二乘目标。

use alloc::{vec, vec::Vec};
use core::cell::RefCell;
use rcmg_optim::least_squares::{LeastSquaresProblem, SparseJacobian};

use super::diagnostics::JacobianDegradationReason;
use super::problem::ConstraintProblem;
use super::{ConstraintError, analytic_residual};

#[derive(Debug, Clone, Copy)]
pub(crate) struct TransientParameterGoal {
    pub(crate) parameter_index: usize,
    pub(crate) target: f64,
    pub(crate) weight: f64,
}

pub(crate) struct ConstraintLeastSquaresProblem<'a> {
    problem: &'a ConstraintProblem,
    initial_parameters: Option<Vec<f64>>,
    initial_jacobian: RefCell<Option<SparseJacobian>>,
    finite_difference_step: f64,
    transient_goals: &'a [TransientParameterGoal],
    state_preference_weight: f64,
}

impl<'a> ConstraintLeastSquaresProblem<'a> {
    pub(crate) const fn new(
        problem: &'a ConstraintProblem,
        finite_difference_step: f64,
        transient_goals: &'a [TransientParameterGoal],
        state_preference_weight: f64,
    ) -> Self {
        Self {
            problem,
            initial_parameters: None,
            initial_jacobian: RefCell::new(None),
            finite_difference_step,
            transient_goals,
            state_preference_weight,
        }
    }

    /// 接管初始线性化阶段已经生成的参数与硬约束 Jacobian。
    pub(crate) fn with_initial_linearization(
        mut self,
        parameters: Vec<f64>,
        jacobian: SparseJacobian,
    ) -> Self {
        self.initial_parameters = Some(parameters);
        *self.initial_jacobian.borrow_mut() = Some(jacobian);
        self
    }

    fn objective_residual(&self, parameters: &[f64]) -> Vec<f64> {
        let mut values = self.problem.residual(parameters);
        values.extend(self.transient_goals.iter().map(|goal| {
            goal.weight.max(0.0).sqrt() * (parameters[goal.parameter_index] - goal.target)
        }));
        let scale = self.state_preference_weight.max(0.0).sqrt();
        if scale > 0.0 {
            values.extend(
                parameters
                    .iter()
                    .enumerate()
                    .zip(self.problem.initial())
                    .filter(|((index, _), _)| !self.is_targeted(*index))
                    .map(|((_, value), initial)| scale * (value - initial)),
            );
        }
        values
    }

    fn objective_jacobian(&self, parameters: &[f64]) -> SparseJacobian {
        let base = self
            .problem
            .sparse_jacobian(parameters, self.finite_difference_step);
        self.extend_objective_jacobian(base, parameters)
    }

    fn extend_objective_jacobian(
        &self,
        base: SparseJacobian,
        parameters: &[f64],
    ) -> SparseJacobian {
        let matrix = base.as_csr();
        let mut rows = (0..matrix.rows())
            .map(|row| {
                (matrix.row_offsets()[row]..matrix.row_offsets()[row + 1])
                    .map(|entry| (matrix.column_indices()[entry], matrix.values()[entry]))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        let scale = self.state_preference_weight.max(0.0).sqrt();
        if self.transient_goals.is_empty() && scale <= 0.0 {
            return base;
        }
        rows.extend(self.transient_goals.iter().map(|goal| {
            vec![(goal.parameter_index, goal.weight.max(0.0).sqrt())]
        }));
        if scale > 0.0 {
            rows.extend(
                (0..parameters.len())
                    .filter(|index| !self.is_targeted(*index))
                    .map(|column| vec![(column, scale)]),
            );
        }
        let mut row_partitions = self.problem.row_partitions.clone();
        let preference_count = parameters
            .iter()
            .enumerate()
            .filter(|(index, _)| scale > 0.0 && !self.is_targeted(*index))
            .count();
        for _ in 0..self.transient_goals.len() + preference_count {
            let next = row_partitions.last().copied().unwrap_or(0) + 1;
            row_partitions.push(next);
        }
        SparseJacobian::from_rows(parameters.len(), rows)
            .with_variable_block_layout(&row_partitions, &self.problem.column_partitions)
    }

    pub(crate) fn objective_residual_scales(
        &self,
        hard_scales: &[f64],
        parameter_scales: &[f64],
    ) -> Vec<f64> {
        let mut scales = hard_scales.to_vec();
        scales.extend(
            self.transient_goals
                .iter()
                .map(|goal| 1.0 / parameter_scales[goal.parameter_index]),
        );
        if self.state_preference_weight > 0.0 {
            scales.extend(
                parameter_scales
                    .iter()
                    .enumerate()
                    .filter(|(index, _)| !self.is_targeted(*index))
                    .map(|(_, scale)| 1.0 / scale),
            );
        }
        scales
    }

    fn is_targeted(&self, parameter_index: usize) -> bool {
        self.transient_goals
            .iter()
            .any(|goal| goal.parameter_index == parameter_index)
    }
}

impl LeastSquaresProblem for ConstraintLeastSquaresProblem<'_> {
    type Error = ConstraintError;
    type Jacobian = SparseJacobian;

    fn initial_parameters(&self) -> Result<Vec<f64>, Self::Error> {
        Ok(self
            .initial_parameters
            .clone()
            .unwrap_or_else(|| self.problem.initial()))
    }

    fn evaluate_residuals(&self, parameters: &[f64]) -> Result<Vec<f64>, Self::Error> {
        Ok(self.objective_residual(parameters))
    }

    fn evaluate_jacobian(&self, parameters: &[f64]) -> Result<Self::Jacobian, Self::Error> {
        Ok(self.objective_jacobian(parameters))
    }

    fn take_initial_jacobian(
        &self,
        parameters: &[f64],
    ) -> Result<Option<Self::Jacobian>, Self::Error> {
        Ok(self
            .initial_jacobian
            .borrow_mut()
            .take()
            .map(|base| self.extend_objective_jacobian(base, parameters)))
    }

    fn evaluate_residual_hessians(
        &self,
        parameters: &[f64],
    ) -> Result<Option<Vec<rcmg_linalg::sparse::CsrMatrix>>, Self::Error> {
        if self.state_preference_weight > 0.0 || !self.transient_goals.is_empty() {
            return Ok(None);
        }
        if !analytic_residual::supports_all(&self.problem.constraints) {
            self.problem
                .record_degradation(JacobianDegradationReason::UnsupportedConstraint);
            return Ok(None);
        }
        match self.problem.second_order_evaluation(parameters) {
            Ok(evaluation) => Ok(Some(evaluation.hessians)),
            Err(reason) => {
                self.problem.record_degradation(reason);
                Ok(None)
            }
        }
    }
}
