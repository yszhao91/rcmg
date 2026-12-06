//! 几何实体与通用最小二乘接口之间的状态适配。

use rcmg_curve::ParametricCurve;

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use core::cell::Cell;
use rcmg_calculus::{
    AutoDiffEvaluation, AutoDiffEvaluationError, Dual64, FiniteDifferenceOptions,
    FiniteDifferenceScheme, SecondOrderAutoDiffEvaluation, SecondOrderDual64,
    finite_difference_jacobian, try_evaluate_value_and_jacobian,
    try_evaluate_value_jacobian_hessians,
};
use rcmg_optim::least_squares::SparseJacobian;

use super::diagnostics::{JacobianDegradationReason, JacobianDiagnostic, JacobianEvaluationSource};
use super::guidance::TransientSolveGoal;
use super::objective::TransientParameterGoal;
use super::scaling::{characteristic_length, extend_scale};
use super::{ConstraintError, analytic_residual, residual};
use crate::constraints::types::{Constraint, EntityId, GeometricEntity};

#[derive(Debug, Clone, Copy, Default)]
struct JacobianStatistics {
    automatic_evaluations: usize,
    finite_difference_evaluations: usize,
    degradation_reason: Option<JacobianDegradationReason>,
    last_row_count: usize,
    last_column_count: usize,
    last_non_zero_count: usize,
    last_row_block_count: usize,
    last_column_block_count: usize,
    last_non_zero_block_count: usize,
}

pub(crate) struct ConstraintProblem {
    entities: Vec<GeometricEntity>,
    pub(super) constraints: Vec<Constraint>,
    full_state: Vec<f64>,
    free_indices: Vec<usize>,
    pub(super) row_partitions: Vec<usize>,
    pub(super) column_partitions: Vec<usize>,
    jacobian_statistics: Cell<JacobianStatistics>,
}

/// 一次区域求解共享的初始数值线性化。
///
/// 参数、尺度与 Jacobian 必须来自同一状态，避免尺度分析、秩分析和优化器
/// 各自重新评估而产生额外开销或数值口径漂移。
pub(crate) struct ConstraintLinearization {
    pub(crate) parameters: Vec<f64>,
    pub(crate) parameter_scales: Vec<f64>,
    pub(crate) residual_scales: Vec<f64>,
    pub(crate) jacobian: SparseJacobian,
}

impl ConstraintProblem {
    /// 构造当前区域唯一的初始线性化快照。
    pub(crate) fn initial_linearization(
        &self,
        finite_difference_step: f64,
    ) -> ConstraintLinearization {
        let parameters = self.initial();
        let parameter_scales = self.parameter_scales();
        let jacobian = self.sparse_jacobian(&parameters, finite_difference_step);
        let residual_scales = self.residual_scales(&parameter_scales, &jacobian);
        ConstraintLinearization {
            parameters,
            parameter_scales,
            residual_scales,
            jacobian,
        }
    }

    pub(crate) fn new(
        entities: Vec<GeometricEntity>,
        constraints: Vec<Constraint>,
        fixed: &[EntityId],
    ) -> Result<Self, ConstraintError> {
        if entities.iter().any(|entity| !entity.is_valid()) {
            return Err(ConstraintError::InvalidConstraint("实体包含非法参数"));
        }
        let full_state = entities
            .iter()
            .flat_map(GeometricEntity::to_params)
            .map(f64::from)
            .collect::<Vec<_>>();
        let mut fixed_flags = vec![false; full_state.len()];
        let mut column_partitions = vec![0];
        let mut cursor = 0;
        for (index, entity) in entities.iter().enumerate() {
            let end = cursor + entity.dof_count();
            let entity_fixed = fixed.contains(&EntityId(index));
            if entity_fixed {
                fixed_flags[cursor..end].fill(true);
            } else {
                let next = column_partitions.last().copied().unwrap_or(0) + entity.dof_count();
                column_partitions.push(next);
            }
            cursor = end;
        }
        let free_indices = fixed_flags
            .iter()
            .enumerate()
            .filter_map(|(index, fixed)| (!fixed).then_some(index))
            .collect();
        let mut row_partitions = vec![0];
        for constraint in &constraints {
            let equations = residual::one(constraint, &entities)?.len();
            if equations > 0 {
                let next = row_partitions.last().copied().unwrap_or(0) + equations;
                row_partitions.push(next);
            }
        }
        Ok(Self {
            entities,
            constraints,
            full_state,
            free_indices,
            row_partitions,
            column_partitions,
            jacobian_statistics: Cell::new(JacobianStatistics::default()),
        })
    }

    pub(crate) fn initial(&self) -> Vec<f64> {
        self.free_indices
            .iter()
            .map(|index| self.full_state[*index])
            .collect()
    }

    /// 将几何语义瞬态目标映射到本区域的自由参数，不改变固定自由度或结构秩。
    pub(crate) fn transient_parameter_goals(
        &self,
        goals: &[TransientSolveGoal],
        base_weight: f64,
    ) -> Result<Vec<TransientParameterGoal>, ConstraintError> {
        let mut result = Vec::new();
        for goal in goals {
            let TransientSolveGoal::PointPosition {
                point,
                target,
                weight,
            } = goal;
            let entity = self
                .entities
                .get(point.0)
                .ok_or(ConstraintError::InvalidEntity(*point))?;
            if !matches!(entity, GeometricEntity::Point(_)) {
                return Err(ConstraintError::InvalidConstraint(
                    "瞬态点位置目标要求点实体",
                ));
            }
            let full_offset = self
                .entities
                .iter()
                .take(point.0)
                .map(GeometricEntity::dof_count)
                .sum::<usize>();
            for (component, target) in [target.x, target.y, target.z].into_iter().enumerate() {
                let full_index = full_offset + component;
                if let Some(parameter_index) = self
                    .free_indices
                    .iter()
                    .position(|index| *index == full_index)
                {
                    result.push(TransientParameterGoal {
                        parameter_index,
                        target: f64::from(target),
                        weight: base_weight.max(0.0) * f64::from(*weight),
                    });
                }
            }
        }
        Ok(result)
    }
    pub(crate) fn residual(&self, state: &[f64]) -> Vec<f64> {
        if state.len() == self.free_indices.len()
            && analytic_residual::supports_all(&self.constraints)
        {
            let mut full = self.full_state.clone();
            for (value, index) in state.iter().zip(&self.free_indices) {
                full[*index] = *value;
            }
            if let Ok(values) = analytic_residual::all(&self.constraints, &self.entities, &full) {
                return values;
            }
        }
        self.entities_from(state)
            .and_then(|entities| residual::all(&self.constraints, &entities))
            .unwrap_or_else(|_| vec![f64::NAN])
    }

    /// 按区域几何范围与参数物理语义生成无量纲求解所需的参数尺度。
    pub(crate) fn parameter_scales(&self) -> Vec<f64> {
        let length = characteristic_length(&self.entities);
        let mut full_scales = Vec::with_capacity(self.full_state.len());
        for entity in &self.entities {
            match entity {
                GeometricEntity::Point(_) => extend_scale(&mut full_scales, length, 3),
                GeometricEntity::Line { .. } => extend_scale(&mut full_scales, length, 6),
                GeometricEntity::Circle { .. } => extend_scale(&mut full_scales, length, 4),
                GeometricEntity::Arc { .. } => {
                    extend_scale(&mut full_scales, length, 4);
                    extend_scale(&mut full_scales, 1.0, 2);
                }
                GeometricEntity::Curve(curve) => match curve {
                    ParametricCurve::Line { .. } | ParametricCurve::Circle { .. } => {
                        extend_scale(&mut full_scales, length, 6);
                    }
                    ParametricCurve::CircularArc { .. }
                    | ParametricCurve::RationalQuadratic { .. }
                    | ParametricCurve::Ellipse { .. } => {
                        extend_scale(&mut full_scales, length, 9);
                    }
                    ParametricCurve::Parabola { .. }
                    | ParametricCurve::Hyperbola { .. }
                    | ParametricCurve::EllipticArc { .. } => {
                        extend_scale(&mut full_scales, length, 9);
                        extend_scale(&mut full_scales, 1.0, 2);
                    }
                    ParametricCurve::Bezier { control_points }
                    | ParametricCurve::BSpline { control_points, .. } => {
                        extend_scale(&mut full_scales, length, control_points.len() * 3);
                    }
                },
                GeometricEntity::Parameter(parameter) => full_scales.push(
                    f64::from(parameter.maximum - parameter.minimum)
                        .abs()
                        .clamp(1.0e-6, 1.0e6),
                ),
            }
        }
        self.free_indices
            .iter()
            .map(|index| full_scales[*index])
            .collect()
    }

    /// 依据缩放 Jacobian 的逐行范数统一长度、角度和高阶几何残差量纲。
    pub(crate) fn residual_scales(
        &self,
        parameter_scales: &[f64],
        jacobian: &SparseJacobian,
    ) -> Vec<f64> {
        let jacobian = jacobian
            .as_csr()
            .to_dense()
            .map(|matrix| matrix.to_rows())
            .unwrap_or_else(|_| vec![vec![0.0; parameter_scales.len()]; jacobian.as_csr().rows()]);
        if parameter_scales
            .iter()
            .all(|scale| (*scale - 1.0).abs() <= f64::EPSILON)
        {
            return vec![1.0; jacobian.len()];
        }
        jacobian
            .into_iter()
            .map(|row| {
                let norm = row
                    .iter()
                    .zip(parameter_scales)
                    .map(|(value, scale)| (value * scale).powi(2))
                    .sum::<f64>()
                    .sqrt();
                if norm.is_finite() && norm > 1.0e-12 {
                    (1.0 / norm).clamp(1.0e-12, 1.0e12)
                } else {
                    1.0
                }
            })
            .collect()
    }

    pub(crate) fn jacobian(&self, state: &[f64], finite_difference_step: f64) -> Vec<Vec<f64>> {
        if analytic_residual::supports_all(&self.constraints)
            && let Ok(report) = self.automatic_evaluation(state)
            && let Ok(matrix) = report.jacobian.to_dense()
        {
            return matrix.to_rows();
        }
        self.finite_difference(state, finite_difference_step)
    }

    /// 求解热路径保持自动微分产生的 CSR，不经过稠密矩阵中转。
    pub(crate) fn sparse_jacobian(
        &self,
        state: &[f64],
        finite_difference_step: f64,
    ) -> SparseJacobian {
        if analytic_residual::supports_all(&self.constraints) {
            match self.automatic_evaluation(state) {
                Ok(report) => {
                    let jacobian = SparseJacobian::from_csr(report.jacobian)
                        .with_variable_block_layout(&self.row_partitions, &self.column_partitions);
                    self.record_jacobian(&jacobian, true, None);
                    return jacobian;
                }
                Err(reason) => self.record_degradation(reason),
            }
        } else {
            self.record_degradation(JacobianDegradationReason::UnsupportedConstraint);
        }
        let dense = self.finite_difference(state, finite_difference_step);
        let jacobian = SparseJacobian::from_dense(&dense, 1.0e-14)
            .with_variable_block_layout(&self.row_partitions, &self.column_partitions);
        self.record_jacobian(&jacobian, false, None);
        jacobian
    }

    fn automatic_evaluation(
        &self,
        state: &[f64],
    ) -> Result<AutoDiffEvaluation, JacobianDegradationReason> {
        try_evaluate_value_and_jacobian(state, |variables: &[Dual64]| {
            let mut full = self
                .full_state
                .iter()
                .map(|value| Dual64::constant(*value))
                .collect::<Vec<_>>();
            for (value, index) in variables.iter().zip(&self.free_indices) {
                full[*index] = value.clone();
            }
            analytic_residual::all(&self.constraints, &self.entities, &full)
        })
        .map_err(|error| match error {
            AutoDiffEvaluationError::Evaluation(_) => {
                JacobianDegradationReason::ResidualEvaluationFailure
            }
            AutoDiffEvaluationError::AutoDiff(_) => {
                JacobianDegradationReason::AutomaticDifferentiationFailure
            }
        })
    }

    /// 使用与一阶 Jacobian 完全相同的残差表达式生成逐残差稀疏 Hessian。
    pub(super) fn second_order_evaluation(
        &self,
        state: &[f64],
    ) -> Result<SecondOrderAutoDiffEvaluation, JacobianDegradationReason> {
        try_evaluate_value_jacobian_hessians(state, |variables: &[SecondOrderDual64]| {
            let mut full = self
                .full_state
                .iter()
                .map(|value| SecondOrderDual64::constant(*value))
                .collect::<Vec<_>>();
            for (value, index) in variables.iter().zip(&self.free_indices) {
                full[*index] = value.clone();
            }
            analytic_residual::all(&self.constraints, &self.entities, &full)
        })
        .map_err(|_| JacobianDegradationReason::AutomaticDifferentiationFailure)
    }

    fn finite_difference(&self, state: &[f64], finite_difference_step: f64) -> Vec<Vec<f64>> {
        let residual_count = self.residual(state).len();
        let options = FiniteDifferenceOptions {
            absolute_step: finite_difference_step.max(1.0e-7),
            relative_step: 1.0e-5,
            scheme: FiniteDifferenceScheme::Central,
        };
        finite_difference_jacobian(state, |sample| self.residual(sample), options)
            .map(|report| report.jacobian.to_rows())
            .unwrap_or_else(|_| vec![vec![f64::NAN; state.len()]; residual_count])
    }

    pub(super) fn record_degradation(&self, reason: JacobianDegradationReason) {
        let mut statistics = self.jacobian_statistics.get();
        statistics.degradation_reason = Some(reason);
        self.jacobian_statistics.set(statistics);
    }

    fn record_jacobian(
        &self,
        jacobian: &SparseJacobian,
        automatic: bool,
        degradation_reason: Option<JacobianDegradationReason>,
    ) {
        let mut statistics = self.jacobian_statistics.get();
        if automatic {
            statistics.automatic_evaluations += 1;
        } else {
            statistics.finite_difference_evaluations += 1;
        }
        statistics.degradation_reason = degradation_reason.or(statistics.degradation_reason);
        statistics.last_row_count = jacobian.as_csr().rows();
        statistics.last_column_count = jacobian.as_csr().columns();
        statistics.last_non_zero_count = jacobian.non_zero_count();
        if let Some(blocks) = jacobian.variable_blocks() {
            statistics.last_row_block_count = blocks.row_block_count();
            statistics.last_column_block_count = blocks.column_block_count();
            statistics.last_non_zero_block_count = blocks.nonzero_block_count();
        }
        self.jacobian_statistics.set(statistics);
    }

    pub(crate) fn jacobian_diagnostic(&self, region_id: usize) -> JacobianDiagnostic {
        let statistics = self.jacobian_statistics.get();
        let preferred_source = if analytic_residual::supports_all(&self.constraints) {
            JacobianEvaluationSource::SparseAutomaticDifferentiation
        } else {
            JacobianEvaluationSource::CentralFiniteDifference
        };
        let effective_source = match (
            statistics.automatic_evaluations > 0,
            statistics.finite_difference_evaluations > 0,
        ) {
            (true, true) => JacobianEvaluationSource::Mixed,
            (true, false) => JacobianEvaluationSource::SparseAutomaticDifferentiation,
            (false, true) => JacobianEvaluationSource::CentralFiniteDifference,
            (false, false) => preferred_source,
        };
        JacobianDiagnostic {
            region_id,
            preferred_source,
            effective_source,
            degradation_reason: statistics.degradation_reason,
            automatic_evaluations: statistics.automatic_evaluations,
            finite_difference_evaluations: statistics.finite_difference_evaluations,
            last_row_count: statistics.last_row_count,
            last_column_count: statistics.last_column_count,
            last_non_zero_count: statistics.last_non_zero_count,
            last_row_block_count: statistics.last_row_block_count,
            last_column_block_count: statistics.last_column_block_count,
            last_non_zero_block_count: statistics.last_non_zero_block_count,
            sparse_symbolic_analyses: 0,
            sparse_symbolic_reuses: 0,
            block_plan_analyses: 0,
            block_plan_reuses: 0,
            block_schur_solves: 0,
            block_schur_fallbacks: 0,
        }
    }

    pub(crate) fn apply(
        &self,
        state: &[f64],
        target: &mut [GeometricEntity],
    ) -> Result<(), ConstraintError> {
        let solved = self.entities_from(state)?;
        if solved.len() != target.len() {
            return Err(ConstraintError::InvalidInput("实体数量不匹配"));
        }
        target.clone_from_slice(&solved);
        Ok(())
    }

    pub(crate) fn free_parameter_count(&self) -> usize {
        self.free_indices.len()
    }

    /// 返回每条约束按统一残差顺序产生的方程行数。
    pub(crate) fn constraint_equation_counts(&self) -> Result<Vec<usize>, ConstraintError> {
        let entities = self.entities_from(&self.initial())?;
        self.constraints
            .iter()
            .map(|constraint| residual::one(constraint, &entities).map(|values| values.len()))
            .collect()
    }

    fn entities_from(&self, state: &[f64]) -> Result<Vec<GeometricEntity>, ConstraintError> {
        if state.len() != self.free_indices.len() {
            return Err(ConstraintError::InvalidInput("自由参数数量不匹配"));
        }
        let mut full = self.full_state.clone();
        for (value, index) in state.iter().zip(&self.free_indices) {
            full[*index] = *value;
        }
        let mut entities = self.entities.clone();
        let mut cursor = 0;
        for entity in &mut entities {
            let end = cursor + entity.dof_count();
            let values = full[cursor..end]
                .iter()
                .map(|value| *value as f32)
                .collect::<Vec<_>>();
            entity.from_params(&values);
            cursor = end;
        }
        Ok(entities)
    }
}
