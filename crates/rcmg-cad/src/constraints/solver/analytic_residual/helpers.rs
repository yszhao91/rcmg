//! 原宿主实体选择及求解器残差策略；不公开第二套数学数据。
use super::*;
pub(super) fn side_distance<S: DifferentiableScalar>(
    point: XYZ<S>,
    start: XYZ<S>,
    end: XYZ<S>,
    side: crate::constraints::DistanceSide,
    normal: rcmg_core::XYZ<f32>,
) -> S {
    if side == crate::constraints::DistanceSide::Unsigned {
        return point_line_distance(point, start, end);
    }
    let direction = normalize(end.sub(start.clone()));
    let normal = XYZ::new(
        S::constant(f64::from(normal.x)),
        S::constant(f64::from(normal.y)),
        S::constant(f64::from(normal.z)),
    );
    let signed = point.sub(start).dot(normal.cross(direction));
    match side {
        crate::constraints::DistanceSide::Left => signed,
        crate::constraints::DistanceSide::Right => -signed,
        crate::constraints::DistanceSide::Unsigned => unreachable!(),
    }
}

pub(super) fn tangent<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    a: crate::constraints::types::EntityId,
    b: crate::constraints::types::EntityId,
    at: Option<crate::constraints::types::EntityId>,
) -> Result<Vec<S>, ConstraintError> {
    let mut result = match (view.entity(a)?, view.entity(b)?) {
        (
            GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. },
            GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. },
        ) => {
            let (ca, ra) = view.circle(a)?;
            let (cb, rb) = view.circle(b)?;
            alloc::vec![distance(ca, cb) - ra - rb]
        }
        (
            GeometricEntity::Line { .. },
            GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. },
        ) => line_circle_tangent(view, a, b)?,
        (
            GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. },
            GeometricEntity::Line { .. },
        ) => line_circle_tangent(view, b, a)?,
        _ => return Err(ConstraintError::InvalidConstraint("不支持的相切实体组合")),
    };
    if let Some(point) = at {
        let value = view.point(point)?;
        result.push(curve_distance(view, a, value.clone())?);
        result.push(curve_distance(view, b, value)?);
    }
    Ok(result)
}

fn line_circle_tangent<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    line: crate::constraints::types::EntityId,
    circle: crate::constraints::types::EntityId,
) -> Result<Vec<S>, ConstraintError> {
    let (start, end) = view.line(line)?;
    let (center, radius) = view.circle(circle)?;
    Ok(alloc::vec![
        point_line_distance(center, start, end) - radius
    ])
}

fn curve_distance<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: crate::constraints::types::EntityId,
    value: XYZ<S>,
) -> Result<S, ConstraintError> {
    match view.entity(id)? {
        GeometricEntity::Line { .. } => {
            let (start, end) = view.line(id)?;
            Ok(point_line_distance(value, start, end))
        }
        GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. } => {
            let (center, radius) = view.circle(id)?;
            Ok(distance(value, center) - radius)
        }
        _ => Err(ConstraintError::InvalidConstraint("实体不是可相切解析曲线")),
    }
}
