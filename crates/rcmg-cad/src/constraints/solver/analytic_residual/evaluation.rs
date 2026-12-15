//! 原批量残差调用与支持入口；不含公共数学内核。
use super::*;
pub(in crate::constraints::solver) fn supports_all(constraints: &[Constraint]) -> bool {
    let _ = constraints;
    true
}

pub(in crate::constraints::solver) fn all<S: DifferentiableScalar>(
    constraints: &[Constraint],
    entities: &[GeometricEntity],
    state: &[S],
    shapes: &[crate::constraints::types::Shape],
) -> Result<Vec<S>, ConstraintError> {
    let view = EntityState::new(entities, state, shapes)?;
    let mut result = Vec::new();
    for constraint in constraints {
        result.extend(one(constraint, &view)?);
    }
    Ok(result)
}
