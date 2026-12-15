//! 距离、角度、半径和长度等尺寸约束残差。

use alloc::vec::Vec;

use super::model::ConstraintError;
use super::residual_geometry::*;
use super::super::types::{Constraint, ConstraintAxis, GeometricEntity};

pub(super) fn one(
    constraint: &Constraint, entities: &[GeometricEntity],
) -> Result<Vec<f64>, ConstraintError> {
    Ok(match constraint {
        Constraint::Distance { entity_a, entity_b, distance: target } => {
            scalar(distance(point(entities, *entity_a)?, point(entities, *entity_b)?) - target)
        }
        Constraint::DistanceX { entity_a, entity_b, distance } => {
            scalar(point(entities, *entity_b)?.x - point(entities, *entity_a)?.x - distance)
        }
        Constraint::DistanceY { entity_a, entity_b, distance } => {
            scalar(point(entities, *entity_b)?.y - point(entities, *entity_a)?.y - distance)
        }
        Constraint::DistanceZ { entity_a, entity_b, distance } => {
            scalar(point(entities, *entity_b)?.z - point(entities, *entity_a)?.z - distance)
        }
        Constraint::PointLineDistancePoints { point: value, start, end, distance: target, side, plane_normal } => {
            scalar(side_distance(
                point(entities, *value)?, point(entities, *start)?, point(entities, *end)?,
                *side, *plane_normal,
            ) - target)
        }
        Constraint::ParallelDistancePoints { a0, a1, b0, b1, distance: target, side, plane_normal } => {
            let direction_a = normalize(point_direction(entities, *a0, *a1)?);
            let direction_b = normalize(point_direction(entities, *b0, *b1)?);
            let mut values = vector(direction_a.cross(direction_b));
            values.extend(scalar(side_distance(
                point(entities, *b0)?, point(entities, *a0)?, point(entities, *a1)?,
                *side, *plane_normal,
            ) - target));
            values
        }
        Constraint::Angle { line_a, line_b, angle, branch, plane_normal } => scalar(
            branch_angle(
                line_direction(entities, *line_a)?, line_direction(entities, *line_b)?,
                *plane_normal, *branch,
            ) - angle,
        ),
        Constraint::EqualAnglePoints {a0,apex_a,a1,b0,apex_b,b1,branch_a,branch_b,plane_normal} => {
            let measure=|origin,start,end,branch| {
                let u=point_direction(entities,origin,start)?;
                let v=point_direction(entities,origin,end)?;
                if u.length_squared()<=1e-16 || v.length_squared()<=1e-16 {
                    return Err(ConstraintError::InvalidConstraint("等角约束的射线长度必须大于 1e-8 m"));
                }
                Ok(branch_angle(u,v,*plane_normal,branch))
            };
            let a=measure(*apex_a,*a0,*a1,*branch_a)?;
            let b=measure(*apex_b,*b0,*b1,*branch_b)?;
            scalar(a-b)
        }
        Constraint::AnglePoints { a0, a1, b0, b1, angle, branch, plane_normal } => scalar(
            branch_angle(
                point_direction(entities, *a0, *a1)?, point_direction(entities, *b0, *b1)?,
                *plane_normal, *branch,
            ) - angle,
        ),
        Constraint::EqualLength { line_a, line_b } => {
            let (a0, a1) = line_points(entities, *line_a)?;
            let (b0, b1) = line_points(entities, *line_b)?;
            scalar(distance(a0, a1) - distance(b0, b1))
        }
        Constraint::EqualRadius { circle_a, circle_b } => {
            scalar(circle(entities, *circle_a)?.1 - circle(entities, *circle_b)?.1)
        }
        Constraint::EqualDistance { entity_a, entity_b, entity_c, entity_d } => scalar(
            distance(point(entities, *entity_a)?, point(entities, *entity_b)?)
                - distance(point(entities, *entity_c)?, point(entities, *entity_d)?),
        ),
        Constraint::Radius { circle: id, radius } => scalar(circle(entities, *id)?.1 - radius),
        Constraint::Diameter { circle: id, diameter } => scalar(circle(entities, *id)?.1 * 2.0 - diameter),
        Constraint::ArcLength { arc, length } => scalar(arc_length(entities, *arc)? - length),
        Constraint::ArcLengthPoints {
            center,
            start,
            end,
            length,
            branch,
            plane_normal,
        } => {
            let center = point(entities, *center)?;
            let start = point(entities, *start)?;
            let end = point(entities, *end)?;
            let sweep = branch_angle(start - center, end - center, *plane_normal, *branch);
            scalar(distance(center, start) * sweep - length)
        }
        Constraint::ArcSagittaPoints { center, start, end, sagitta_m, branch, plane_normal } => {
            let center = point(entities, *center)?;
            let start = point(entities, *start)?;
            let end = point(entities, *end)?;
            let sweep = branch_angle(start - center, end - center, *plane_normal, *branch);
            scalar(crate::constraints::measurement::sagitta(distance(center, start), sweep) - sagitta_m)
        }
        Constraint::DistanceRelationPoints { entity_a, entity_b, entity_c, entity_d, ratio, offset_m } => scalar(
            distance(point(entities, *entity_a)?, point(entities, *entity_b)?)
                - ratio * distance(point(entities, *entity_c)?, point(entities, *entity_d)?) - offset_m,
        ),
        Constraint::ArcSweepAnglePoints {
            center,
            start,
            end,
            angle,
            branch,
            plane_normal,
        } => scalar(
            branch_angle(
                point(entities, *start)? - point(entities, *center)?,
                point(entities, *end)? - point(entities, *center)?,
                *plane_normal,
                *branch,
            ) - angle,
        ),
        Constraint::LockCoordinate { entity, axis, value } => {
            let reference = point(entities, *entity)?;
            let coordinate = match axis {
                ConstraintAxis::X => reference.x,
                ConstraintAxis::Y => reference.y,
                ConstraintAxis::Z => reference.z,
            };
            scalar(coordinate - value)
        }
        _ => return Err(ConstraintError::InvalidConstraint("约束不属于尺寸残差族")),
    })
}

fn side_distance(
    point: rcmg_core::XYZ<f32>,
    start: rcmg_core::XYZ<f32>,
    end: rcmg_core::XYZ<f32>,
    side: crate::constraints::DistanceSide,
    normal: rcmg_core::XYZ<f32>,
) -> f32 {
    let direction = normalize(end - start);
    let signed = (point - start).dot(normal.normalize().cross(direction));
    match side {
        crate::constraints::DistanceSide::Unsigned => signed.abs(),
        crate::constraints::DistanceSide::Left => signed,
        crate::constraints::DistanceSide::Right => -signed,
    }
}
