//! 原可微曲线计算/投影叶；保原输入、分支及单位策略，数学迁移未签收。
use super::*;
pub(super) fn domain<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: EntityId,
) -> Result<(S, S), ConstraintError> {
    let offset = view.entity_offset(id)?;
    Ok(match curve(view, id)? {
        ParametricCurve::Line { .. }
        | ParametricCurve::CircularArc { .. }
        | ParametricCurve::EllipticArc { .. }
        | ParametricCurve::RationalQuadratic { .. }
        | ParametricCurve::Bezier { .. } => (S::constant(0.0), S::constant(1.0)),
        ParametricCurve::Circle { .. } | ParametricCurve::Ellipse { .. } => {
            (S::constant(0.0), S::constant(TAU))
        }
        ParametricCurve::Parabola { .. } | ParametricCurve::Hyperbola { .. } => {
            (view.value(offset + 9)?, view.value(offset + 10)?)
        }
        ParametricCurve::BSpline {
            degree,
            control_points,
            knots,
            ..
        } => (
            S::constant(f64::from(knots[*degree])),
            S::constant(f64::from(knots[control_points.len()])),
        ),
    })
}

pub(super) fn normalized_parameter<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: EntityId,
    value: S,
) -> Result<S, ConstraintError> {
    let (start, end) = domain(view, id)?;
    let periodic = matches!(
        curve(view, id)?,
        ParametricCurve::Circle { .. }
            | ParametricCurve::Ellipse { .. }
            | ParametricCurve::BSpline { closed: true, .. }
    );
    if periodic {
        let numeric =
            start.value() + (value.value() - start.value()).rem_euclid(end.value() - start.value());
        let original = value.value();
        Ok(value + S::constant(numeric - original))
    } else if value.value() < start.value() {
        Ok(start)
    } else if value.value() > end.value() {
        Ok(end)
    } else {
        Ok(value)
    }
}

pub(super) fn curve<'a, S: DifferentiableScalar>(
    view: &'a EntityState<'_, S>,
    id: EntityId,
) -> Result<&'a ParametricCurve, ConstraintError> {
    match view.entity(id)? {
        GeometricEntity::Curve(curve) => Ok(curve),
        _ => Err(ConstraintError::InvalidConstraint("实体不是参数曲线")),
    }
}
