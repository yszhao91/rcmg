//! 重合、相切、方向、对称和点在线上等几何关系残差。

use alloc::{vec, vec::Vec};

use super::model::ConstraintError;
use super::residual_geometry::*;
use super::super::types::{Constraint, EntityId, GeometricEntity, TangentMode};

pub(super) fn one(
    constraint: &Constraint, entities: &[GeometricEntity],
) -> Result<Vec<f64>, ConstraintError> {
    Ok(match constraint {
        Constraint::Parallel { line_a, line_b } => vector(
            normalize(line_direction(entities, *line_a)?)
                .cross(normalize(line_direction(entities, *line_b)?)),
        ),
        Constraint::Perpendicular { line_a, line_b } => scalar(
            normalize(line_direction(entities, *line_a)?)
                .dot(normalize(line_direction(entities, *line_b)?)),
        ),
        Constraint::Coincident { point_a, point_b } => {
            vector(point(entities, *point_a)? - point(entities, *point_b)?)
        }
        Constraint::Tangent { curve_a, curve_b, point: tangent_point } => {
            tangent(entities, *curve_a, *curve_b, *tangent_point)?
        }
        Constraint::CircleTangent { circle_a, circle_b, mode } => {
            let (a, radius_a) = circle(entities, *circle_a)?;
            let (b, radius_b) = circle(entities, *circle_b)?;
            let target = match mode {
                TangentMode::External => radius_a + radius_b,
                TangentMode::Internal => (radius_a - radius_b).abs(),
            };
            scalar(distance(a, b) - target)
        }
        Constraint::Horizontal { line } => scalar(line_direction(entities, *line)?.y),
        Constraint::Vertical { line } => scalar(line_direction(entities, *line)?.x),
        Constraint::HorizontalPoints { point_a, point_b } => {
            scalar(point(entities, *point_a)?.y - point(entities, *point_b)?.y)
        }
        Constraint::VerticalPoints { point_a, point_b } => {
            scalar(point(entities, *point_a)?.x - point(entities, *point_b)?.x)
        }
        Constraint::Collinear { point_a, point_b, point_c } => vector(
            (point(entities, *point_b)? - point(entities, *point_a)?)
                .cross(point(entities, *point_c)? - point(entities, *point_a)?),
        ),
        Constraint::Symmetric { entity_a, entity_b, axis } => {
            let (start, end) = line_points(entities, *axis)?;
            vector(reflect(point(entities, *entity_a)?, start, end) - point(entities, *entity_b)?)
        }
        Constraint::Fixed { .. } => Vec::new(),
        Constraint::PointOnLine { point: point_id, line } => {
            let (start, end) = line_points(entities, *line)?;
            vector((point(entities, *point_id)? - start).cross(normalize(end - start)))
        }
        Constraint::PointOnCircle { point: point_id, circle: circle_id } => {
            let (center, radius) = circle(entities, *circle_id)?;
            scalar(distance(point(entities, *point_id)?, center) - radius)
        }
        Constraint::Midpoint { point: point_id, line } => {
            let (start, end) = line_points(entities, *line)?;
            vector(point(entities, *point_id)? - (start + end) * 0.5)
        }
        Constraint::Concentric { circle_a, circle_b } => {
            vector(circle(entities, *circle_a)?.0 - circle(entities, *circle_b)?.0)
        }
        Constraint::ParallelPoints { a0, a1, b0, b1 } => vector(
            normalize(point_direction(entities, *a0, *a1)?)
                .cross(normalize(point_direction(entities, *b0, *b1)?)),
        ),
        Constraint::PerpendicularPoints { a0, a1, b0, b1 } => scalar(
            normalize(point_direction(entities, *a0, *a1)?)
                .dot(normalize(point_direction(entities, *b0, *b1)?)),
        ),
        Constraint::PointOnLinePoints { point: value, start, end } => vector(
            (point(entities, *value)? - point(entities, *start)?)
                .cross(normalize(point_direction(entities, *start, *end)?)),
        ),
        Constraint::PointOnRayPoints { point: value, origin, through } => {
            let offset = point(entities, *value)? - point(entities, *origin)?;
            let direction = normalize(point_direction(entities, *origin, *through)?);
            let mut values = vector(offset.cross(direction));
            values.extend(scalar((-offset.dot(direction)).max(0.0)));
            values
        }
        Constraint::PointOnCirclePoints { point: value, center, rim } => scalar(
            distance(point(entities, *value)?, point(entities, *center)?)
                - distance(point(entities, *rim)?, point(entities, *center)?),
        ),
        Constraint::MidpointPoints { point: value, start, end } => vector(
            point(entities, *value)?
                - (point(entities, *start)? + point(entities, *end)?) * 0.5,
        ),
        Constraint::SymmetricPoints { a, b, axis_start, axis_end } => vector(
            reflect(
                point(entities, *a)?, point(entities, *axis_start)?, point(entities, *axis_end)?,
            ) - point(entities, *b)?,
        ),
        Constraint::PlanarSymmetricPoints { a, b, axis_start, axis_end, plane_normal } => {
            let origin = point(entities, *axis_start)?;
            let direction = normalize(point(entities, *axis_end)? - origin);
            let normal = normalize(*plane_normal);
            let lateral = normalize(normal.cross(direction));
            let offset_a = point(entities, *a)? - origin;
            let offset_b = point(entities, *b)? - origin;
            vec![
                f64::from(offset_a.dot(direction) - offset_b.dot(direction)),
                f64::from(offset_a.dot(lateral) + offset_b.dot(lateral)),
            ]
        }
        Constraint::TangentLineCirclePoints {
            line_start, line_end, center, rim, plane_normal, side,
        } => {
            let start = point(entities, *line_start)?;
            let direction = normalize(point(entities, *line_end)? - start);
            let lateral = normalize(plane_normal.cross(direction));
            let signed_distance = (point(entities, *center)? - start).dot(lateral);
            scalar(signed_distance
                - side.signum() * distance(point(entities, *center)?, point(entities, *rim)?))
        }
        Constraint::TangentCirclesPoints { center_a, rim_a, center_b, rim_b, mode } => {
            let center_a = point(entities, *center_a)?;
            let center_b = point(entities, *center_b)?;
            let radius_a = distance(center_a, point(entities, *rim_a)?);
            let radius_b = distance(center_b, point(entities, *rim_b)?);
            let target = match mode {
                TangentMode::External => radius_a + radius_b,
                TangentMode::Internal => (radius_a - radius_b).abs(),
            };
            scalar(distance(center_a, center_b) - target)
        }
        _ => return Err(ConstraintError::InvalidConstraint("约束不属于几何关系残差族")),
    })
}

fn tangent(
    entities: &[GeometricEntity], first: EntityId, second: EntityId, at: Option<EntityId>,
) -> Result<Vec<f64>, ConstraintError> {
    let mut result = match (entities.get(first.0), entities.get(second.0)) {
        (Some(GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. }),
            Some(GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. })) => {
            let (center_a, radius_a) = circle(entities, first)?;
            let (center_b, radius_b) = circle(entities, second)?;
            vec![f64::from(distance(center_a, center_b) - radius_a - radius_b)]
        }
        (Some(GeometricEntity::Line { .. }),
            Some(GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. })) => {
            line_circle_tangent(entities, first, second)?
        }
        (Some(GeometricEntity::Circle { .. } | GeometricEntity::Arc { .. }),
            Some(GeometricEntity::Line { .. })) => line_circle_tangent(entities, second, first)?,
        _ => return Err(ConstraintError::InvalidConstraint("不支持的相切实体组合")),
    };
    if let Some(point_id) = at {
        let value = point(entities, point_id)?;
        result.push(f64::from(curve_distance(entities, first, value)?));
        result.push(f64::from(curve_distance(entities, second, value)?));
    }
    Ok(result)
}

fn line_circle_tangent(
    entities: &[GeometricEntity], line: EntityId, circle_id: EntityId,
) -> Result<Vec<f64>, ConstraintError> {
    let (start, end) = line_points(entities, line)?;
    let (center, radius) = circle(entities, circle_id)?;
    Ok(vec![f64::from(point_line_distance(center, start, end) - radius)])
}
