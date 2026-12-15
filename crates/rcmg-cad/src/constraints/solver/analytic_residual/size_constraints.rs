//! 原约束分支的同一次残差计算；按依赖分片，未改变表达式和变量序。
use super::*;
pub(super) fn one<S: DifferentiableScalar>(
    constraint: &Constraint,
    view: &EntityState<'_, S>,
) -> Result<Vec<S>, ConstraintError> {
    let scalar = |value: S| alloc::vec![value];
    let constant = |value: f32| S::constant(f64::from(value));
    Ok(match constraint {
        Constraint::EqualLength { line_a, line_b } => {
            let (a0, a1) = view.line(*line_a)?;
            let (b0, b1) = view.line(*line_b)?;
            scalar(distance(a0, a1) - distance(b0, b1))
        }
        Constraint::EqualRadius { circle_a, circle_b } => {
            scalar(view.circle(*circle_a)?.1 - view.circle(*circle_b)?.1)
        }
        Constraint::Radius { circle, radius } => {
            scalar(view.circle(*circle)?.1 - constant(*radius))
        }
        Constraint::Diameter { circle, diameter } => {
            scalar(view.circle(*circle)?.1 * S::constant(2.0) - constant(*diameter))
        }
        Constraint::ArcLength { arc, length } => {
            let (radius, start, end) = view.arc(*arc)?;
            scalar(radius * (end - start).abs_value() - constant(*length))
        }
        Constraint::LockCoordinate {
            entity,
            axis,
            value,
        } => {
            let point = view.point(*entity)?;
            let coordinate = match axis {
                ConstraintAxis::X => point.x,
                ConstraintAxis::Y => point.y,
                ConstraintAxis::Z => point.z,
            };
            scalar(coordinate - constant(*value))
        }
        Constraint::Fixed { .. } => Vec::new(),
        Constraint::ArcSagittaPoints { center, start, end, sagitta_m, branch, plane_normal } => {
            let center = view.point(*center)?;
            let start = view.point(*start)?;
            let end = view.point(*end)?;
            let normal = XYZ::new(constant(plane_normal.x),constant(plane_normal.y),constant(plane_normal.z));
            let radius = distance(center.clone(),start.clone());
            let sweep = branch_angle(start.sub(center.clone()), end.sub(center), normal, *branch);
            let sin = (sweep * constant(0.25)).sin();
            scalar(radius * (constant(2.) * sin.clone() * sin) - constant(*sagitta_m))
        }
        Constraint::ArcLengthPoints {
            center,
            start,
            end,
            length,
            branch,
            plane_normal,
        } => {
            let center = view.point(*center)?;
            let start = view.point(*start)?;
            let end = view.point(*end)?;
            let normal = XYZ::new(
                S::constant(f64::from(plane_normal.x)),
                S::constant(f64::from(plane_normal.y)),
                S::constant(f64::from(plane_normal.z)),
            );
            scalar(
                distance(center.clone(), start.clone())
                    * branch_angle(start.sub(center.clone()), end.sub(center), normal, *branch)
                    - constant(*length),
            )
        }

        _ => return Err(ConstraintError::InvalidConstraint("约束分片与分派不匹配")),
    })
}
