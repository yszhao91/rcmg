//! 一次批量快照的准备；冻结NURBS只借用系数，活动控制点按查询投影。
use super::{
    ConstraintError, DifferentiableScalar, EntityId, EntityState, FrozenNurbsView, GeometricEntity,
    ParametricCurve, Vec,
};

impl<'a, S: DifferentiableScalar> EntityState<'a, S> {
    pub fn new(entities: &'a [GeometricEntity], state: &'a [S]) -> Result<Self, ConstraintError> {
        let mut offsets = Vec::with_capacity(entities.len());
        let mut offset = 0usize;
        for entity in entities {
            offsets.push(offset);
            offset = offset
                .checked_add(entity.dof_count())
                .ok_or(ConstraintError::InvalidInput("解析约束状态容量溢出"))?;
        }
        if offset != state.len() {
            return Err(ConstraintError::InvalidInput("解析约束状态维数不匹配"));
        }
        let mut curves = Vec::with_capacity(entities.len());
        let mut nurbs = Vec::with_capacity(entities.len());
        for (index, entity) in entities.iter().enumerate() {
            let mut prepared = None;
            let projected = match entity {
                GeometricEntity::Curve(ParametricCurve::BSpline {
                    degree,
                    control_points,
                    knots,
                    weights,
                    closed,
                }) => {
                    prepared = Some(
                        FrozenNurbsView::new(
                            control_points.len(),
                            *degree,
                            knots,
                            weights,
                            *closed,
                        )
                        .map_err(ConstraintError::CurveLayout)?,
                    );
                    None
                }
                GeometricEntity::Curve(source) => {
                    Some(crate::constraints::types::project_curve_state(
                        source,
                        &state[offsets[index]..offsets[index] + entity.dof_count()],
                    ))
                }
                _ => None,
            };
            curves.push(projected);
            nurbs.push(prepared);
        }
        Ok(Self {
            entities,
            state,
            offsets,
            curves,
            nurbs,
        })
    }

    pub fn projected_curve(&self, id: EntityId) -> Result<&ParametricCurve<S>, ConstraintError> {
        self.curves
            .get(id.0)
            .ok_or(ConstraintError::InvalidEntity(id))?
            .as_ref()
            .ok_or(ConstraintError::InvalidConstraint("实体不是完整投影曲线"))
    }
    pub fn frozen_nurbs(
        &self,
        id: EntityId,
    ) -> Result<Option<&FrozenNurbsView<'a, f32>>, ConstraintError> {
        Ok(self
            .nurbs
            .get(id.0)
            .ok_or(ConstraintError::InvalidEntity(id))?
            .as_ref())
    }
}
