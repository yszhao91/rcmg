//! 原约束分支的同一次残差计算；按依赖分片，未改变表达式和变量序。
use super::*;
pub(super) fn one<S: DifferentiableScalar>(
    constraint: &Constraint,
    view: &EntityState<'_, S>,
) -> Result<Vec<S>, ConstraintError> {
    let scalar = |value: S| alloc::vec![value];
    Ok(match constraint {
        Constraint::Tangent {
            curve_a,
            curve_b,
            point,
        } => tangent(view, *curve_a, *curve_b, *point)?,
        Constraint::CircleTangent {
            circle_a,
            circle_b,
            mode,
        } => {
            let (a, ra) = view.circle(*circle_a)?;
            let (b, rb) = view.circle(*circle_b)?;
            let target = match mode {
                TangentMode::External => ra + rb,
                TangentMode::Internal => (ra - rb).abs_value(),
            };
            scalar(distance(a, b) - target)
        }
        Constraint::TangentLineCirclePoints {
            line_start,
            line_end,
            center,
            rim,
            plane_normal,
            side,
        } => {
            let start = view.point(*line_start)?;
            let direction = normalize(view.point(*line_end)?.sub(start.clone()));
            let normal = XYZ::new(
                S::constant(f64::from(plane_normal.x)),
                S::constant(f64::from(plane_normal.y)),
                S::constant(f64::from(plane_normal.z)),
            );
            let lateral = normalize(normal.clone().cross((direction).clone()));
            let signed = view
                .point(*center)?
                .sub(start)
                .clone()
                .dot((lateral).clone());
            scalar(
                signed
                    - S::constant(f64::from(side.signum()))
                        * distance(view.point(*center)?, view.point(*rim)?),
            )
        }
        Constraint::TangentCirclesPoints {
            center_a,
            rim_a,
            center_b,
            rim_b,
            mode,
        } => {
            let ca = view.point(*center_a)?;
            let cb = view.point(*center_b)?;
            let ra = distance(ca.clone(), view.point(*rim_a)?);
            let rb = distance(cb.clone(), view.point(*rim_b)?);
            let target = match mode {
                TangentMode::External => ra + rb,
                TangentMode::Internal => (ra - rb).abs_value(),
            };
            scalar(distance(ca, cb) - target)
        }

        _ => return Err(ConstraintError::InvalidConstraint("约束分片与分派不匹配")),
    })
}
