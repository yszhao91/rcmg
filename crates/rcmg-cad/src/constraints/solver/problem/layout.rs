//! 区域变量布局与回写。额外列紧随实体的原参数，按需分配，固定实体始终只读。
use super::super::scaling::{characteristic_length, extend_scale};
use super::*;
use rcmg_curve::ParametricCurve;
impl ConstraintProblem {
    pub(crate) fn scalar_count(&self) -> usize {
        self.full_state.len()
    }
    pub(crate) fn new(
        entities: Vec<GeometricEntity>,
        constraints: Vec<Constraint>,
        fixed: &[EntityId],
    ) -> Result<Self, ConstraintError> {
        if entities.iter().any(|entity| !entity.is_valid()) {
            return Err(ConstraintError::InvalidConstraint("实体包含非法参数"));
        }
        let shapes = Shape::layout(entities.len(), &constraints, fixed);
        let mut full_state = Vec::new();
        let mut free_indices = Vec::new();
        let mut column_partitions = vec![0];
        for (i, (entity, shape)) in entities.iter().zip(&shapes).enumerate() {
            let first = full_state.len();
            full_state.extend(entity.to_params().into_iter().map(f64::from));
            shape
                .append(entity, &mut full_state)
                .ok_or(ConstraintError::InvalidEntity(EntityId(i)))?;
            if !fixed.contains(&EntityId(i)) {
                free_indices.extend(first..full_state.len());
                column_partitions.push(free_indices.len());
            }
        }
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
            shapes,
            free_indices,
            row_partitions,
            column_partitions,
            jacobian_statistics: Cell::new(JacobianStatistics::default()),
        })
    }

    /// 按区域几何范围与参数物理语义生成无量纲求解所需的参数尺度。
    pub(crate) fn parameter_scales(&self) -> Vec<f64> {
        let length = characteristic_length(&self.entities);
        let mut full_scales = Vec::with_capacity(self.full_state.len());
        for (entity, shape) in self.entities.iter().zip(&self.shapes) {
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
            extend_scale(&mut full_scales, 1., shape.count());
        }
        self.free_indices
            .iter()
            .map(|index| full_scales[*index])
            .collect()
    }

    pub(super) fn entities_from(
        &self,
        state: &[f64],
    ) -> Result<Vec<GeometricEntity>, ConstraintError> {
        if state.len() != self.free_indices.len() {
            return Err(ConstraintError::InvalidInput("自由参数数量不匹配"));
        }
        let mut full = self.full_state.clone();
        for (value, index) in state.iter().zip(&self.free_indices) {
            full[*index] = *value;
        }
        let mut entities = self.entities.clone();
        let mut cursor = 0;
        for (entity, shape) in entities.iter_mut().zip(&self.shapes) {
            let base = entity.dof_count();
            let end = cursor + base + shape.count();
            let values = full[cursor..end]
                .iter()
                .map(|value| *value as f32)
                .collect::<Vec<_>>();
            entity.from_params(&values[..base]);
            if shape.count() > 0 {
                shape.apply(entity, &values[base..]);
                if !entity.is_valid() {
                    return Err(ConstraintError::InvalidConstraint("求解后的曲线形状无效"));
                }
            }
            cursor = end;
        }
        Ok(entities)
    }
}
