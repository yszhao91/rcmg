//! 原约束分支的同一次残差计算；按依赖分片，未改变表达式和变量序。
use super::*;
pub(super) fn one<S: DifferentiableScalar>(
    constraint: &Constraint,
    view: &EntityState<'_, S>,
) -> Result<Vec<S>, ConstraintError> {
    let scalar = |value: S| alloc::vec![value];
    let constant = |value: f32| S::constant(f64::from(value));
    Ok(match constraint {
        Constraint::Distance {
            entity_a,
            entity_b,
            distance: target,
        } => scalar(distance(view.point(*entity_a)?, view.point(*entity_b)?) - constant(*target)),
        Constraint::DistanceX {
            entity_a,
            entity_b,
            distance: target,
        } => scalar(view.point(*entity_b)?.x - view.point(*entity_a)?.x - constant(*target)),
        Constraint::DistanceY {
            entity_a,
            entity_b,
            distance: target,
        } => scalar(view.point(*entity_b)?.y - view.point(*entity_a)?.y - constant(*target)),
        Constraint::DistanceZ {
            entity_a,
            entity_b,
            distance: target,
        } => scalar(view.point(*entity_b)?.z - view.point(*entity_a)?.z - constant(*target)),
        Constraint::PointLineDistancePoints {
            point,
            start,
            end,
            distance: target,
            side,
            plane_normal,
        } => scalar(
            side_distance(
                view.point(*point)?,
                view.point(*start)?,
                view.point(*end)?,
                *side,
                *plane_normal,
            ) - constant(*target),
        ),
        Constraint::ParallelDistancePoints {
            a0,
            a1,
            b0,
            b1,
            distance: target,
            side,
            plane_normal,
        } => {
            let first = normalize(view.point(*a1)?.sub(view.point(*a0)?));
            let second = normalize(view.point(*b1)?.sub(view.point(*b0)?));
            let mut values = first
                .clone()
                .cross((second).clone())
                .into_iter()
                .collect::<Vec<_>>();
            values.push(
                side_distance(
                    view.point(*b0)?,
                    view.point(*a0)?,
                    view.point(*a1)?,
                    *side,
                    *plane_normal,
                ) - constant(*target),
            );
            values
        }
        Constraint::DistanceRelationPoints { entity_a, entity_b, entity_c, entity_d, ratio, offset_m } => scalar(
            distance(view.point(*entity_a)?, view.point(*entity_b)?)
                - constant(*ratio) * distance(view.point(*entity_c)?, view.point(*entity_d)?)
                - constant(*offset_m),
        ),
        Constraint::EqualDistance {
            entity_a,
            entity_b,
            entity_c,
            entity_d,
        } => scalar(
            distance(view.point(*entity_a)?, view.point(*entity_b)?)
                - distance(view.point(*entity_c)?, view.point(*entity_d)?),
        ),

        _ => return Err(ConstraintError::InvalidConstraint("约束分片与分派不匹配")),
    })
}
