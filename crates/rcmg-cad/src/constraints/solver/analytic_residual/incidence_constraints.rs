//! 原约束分支的同一次残差计算；按依赖分片，未改变表达式和变量序。
use super::*;
pub(super) fn one<S: DifferentiableScalar>(
    constraint: &Constraint,
    view: &EntityState<'_, S>,
) -> Result<Vec<S>, ConstraintError> {
    let scalar = |value: S| alloc::vec![value];
    Ok(match constraint {
        Constraint::Coincident { point_a, point_b } => view
            .point(*point_a)?
            .sub(view.point(*point_b)?)
            .into_iter()
            .collect::<Vec<_>>(),
        Constraint::Collinear {
            point_a,
            point_b,
            point_c,
        } => view
            .point(*point_b)?
            .sub(view.point(*point_a)?)
            .clone()
            .cross((view.point(*point_c)?.sub(view.point(*point_a)?)).clone())
            .into_iter()
            .collect::<Vec<_>>(),
        Constraint::Symmetric {
            entity_a,
            entity_b,
            axis,
        } => {
            let (start, end) = view.line(*axis)?;
            reflect(view.point(*entity_a)?, start, end)
                .sub(view.point(*entity_b)?)
                .into_iter()
                .collect::<Vec<_>>()
        }
        Constraint::PointOnLine { point, line } => {
            let (start, end) = view.line(*line)?;
            view.point(*point)?
                .sub(start.clone())
                .clone()
                .cross((normalize(end.sub(start))).clone())
                .into_iter()
                .collect::<Vec<_>>()
        }
        Constraint::PointOnCircle { point, circle } => {
            let (center, radius) = view.circle(*circle)?;
            scalar(distance(view.point(*point)?, center) - radius)
        }
        Constraint::Midpoint { point, line } => {
            let (start, end) = view.line(*line)?;
            view.point(*point)?
                .sub(start.add(end).mul(S::constant(0.5)))
                .into_iter()
                .collect::<Vec<_>>()
        }
        Constraint::Concentric { circle_a, circle_b } => view
            .circle(*circle_a)?
            .0
            .sub(view.circle(*circle_b)?.0)
            .into_iter()
            .collect::<Vec<_>>(),
        Constraint::PointOnLinePoints { point, start, end } => view
            .point(*point)?
            .sub(view.point(*start)?)
            .clone()
            .cross((normalize(view.point(*end)?.sub(view.point(*start)?))).clone())
            .into_iter()
            .collect::<Vec<_>>(),
        Constraint::PointOnRayPoints {
            point,
            origin,
            through,
        } => {
            let offset = view.point(*point)?.sub(view.point(*origin)?);
            let direction = normalize(view.point(*through)?.sub(view.point(*origin)?));
            let mut values = offset
                .clone()
                .cross((direction).clone())
                .into_iter()
                .collect::<Vec<_>>();
            let behind = -offset.clone().dot((direction).clone());
            values.push(if behind.value() > 0.0 {
                behind
            } else {
                S::constant(0.0)
            });
            values
        }
        Constraint::PointOnCirclePoints { point, center, rim } => scalar(
            distance(view.point(*point)?, view.point(*center)?)
                - distance(view.point(*rim)?, view.point(*center)?),
        ),
        Constraint::MidpointPoints { point, start, end } => view
            .point(*point)?
            .sub(
                view.point(*start)?
                    .add(view.point(*end)?)
                    .mul(S::constant(0.5)),
            )
            .into_iter()
            .collect::<Vec<_>>(),
        Constraint::SymmetricPoints {
            a,
            b,
            axis_start,
            axis_end,
        } => reflect(
            view.point(*a)?,
            view.point(*axis_start)?,
            view.point(*axis_end)?,
        )
        .sub(view.point(*b)?)
        .into_iter()
        .collect::<Vec<_>>(),
        Constraint::PlanarSymmetricPoints {
            a,
            b,
            axis_start,
            axis_end,
            plane_normal,
        } => {
            let origin = view.point(*axis_start)?;
            let direction = normalize(view.point(*axis_end)?.sub(origin.clone()));
            let normal = XYZ::new(
                S::constant(f64::from(plane_normal.x)),
                S::constant(f64::from(plane_normal.y)),
                S::constant(f64::from(plane_normal.z)),
            );
            let lateral = normalize(normal.clone().cross((direction).clone()));
            let offset_a = view.point(*a)?.sub(origin.clone());
            let offset_b = view.point(*b)?.sub(origin);
            alloc::vec![
                offset_a.clone().dot((direction).clone())
                    - offset_b.clone().dot((direction).clone()),
                offset_a.clone().dot((lateral).clone()) + offset_b.clone().dot((lateral).clone())
            ]
        }

        _ => return Err(ConstraintError::InvalidConstraint("约束分片与分派不匹配")),
    })
}
