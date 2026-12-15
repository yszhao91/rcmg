//! 原约束分支的同一次残差计算；按依赖分片，未改变表达式和变量序。
use super::*;
pub(super) fn one<S: DifferentiableScalar>(
    constraint: &Constraint,
    view: &EntityState<'_, S>,
) -> Result<Vec<S>, ConstraintError> {
    let scalar = |value: S| alloc::vec![value];
    let constant = |value: f32| S::constant(f64::from(value));
    Ok(match constraint {
        Constraint::Angle {
            line_a,
            line_b,
            angle,
            branch,
            plane_normal,
        } => {
            let (a0, a1) = view.line(*line_a)?;
            let (b0, b1) = view.line(*line_b)?;
            scalar(
                branch_angle(
                    a1.sub(a0),
                    b1.sub(b0),
                    XYZ::new(
                        S::constant(f64::from(plane_normal.x)),
                        S::constant(f64::from(plane_normal.y)),
                        S::constant(f64::from(plane_normal.z)),
                    ),
                    *branch,
                ) - constant(*angle),
            )
        }
        Constraint::Parallel { line_a, line_b } => {
            let (a0, a1) = view.line(*line_a)?;
            let (b0, b1) = view.line(*line_b)?;
            normalize(a1.sub(a0))
                .clone()
                .cross((normalize(b1.sub(b0))).clone())
                .into_iter()
                .collect::<Vec<_>>()
        }
        Constraint::Perpendicular { line_a, line_b } => {
            let (a0, a1) = view.line(*line_a)?;
            let (b0, b1) = view.line(*line_b)?;
            scalar(
                normalize(a1.sub(a0))
                    .clone()
                    .dot((normalize(b1.sub(b0))).clone()),
            )
        }
        Constraint::Horizontal { line } => {
            let (start, end) = view.line(*line)?;
            scalar(end.y - start.y)
        }
        Constraint::Vertical { line } => {
            let (start, end) = view.line(*line)?;
            scalar(end.x - start.x)
        }
        Constraint::HorizontalPoints { point_a, point_b } => {
            scalar(view.point(*point_a)?.y - view.point(*point_b)?.y)
        }
        Constraint::VerticalPoints { point_a, point_b } => {
            scalar(view.point(*point_a)?.x - view.point(*point_b)?.x)
        }
        Constraint::EqualAnglePoints {
            a0,
            apex_a,
            a1,
            b0,
            apex_b,
            b1,
            branch_a,
            branch_b,
            plane_normal,
        } => {
            let n = XYZ::new(
                constant(plane_normal.x),
                constant(plane_normal.y),
                constant(plane_normal.z),
            );
            let measure = |origin, start, end, branch| {
                let p = view.point(origin)?;
                let u = view.point(start)?.sub(p.clone());
                let v = view.point(end)?.sub(p);
                if u.clone().length_squared().value() <= 1e-16
                    || v.clone().length_squared().value() <= 1e-16
                {
                    return Err(ConstraintError::InvalidConstraint(
                        "等角约束的射线长度必须大于 1e-8 m",
                    ));
                }
                Ok(branch_angle(u, v, n.clone(), branch))
            };
            scalar(measure(*apex_a, *a0, *a1, *branch_a)? - measure(*apex_b, *b0, *b1, *branch_b)?)
        }
        Constraint::AnglePoints {
            a0,
            a1,
            b0,
            b1,
            angle,
            branch,
            plane_normal,
        } => scalar(
            branch_angle(
                view.point(*a1)?.sub(view.point(*a0)?),
                view.point(*b1)?.sub(view.point(*b0)?),
                XYZ::new(
                    S::constant(f64::from(plane_normal.x)),
                    S::constant(f64::from(plane_normal.y)),
                    S::constant(f64::from(plane_normal.z)),
                ),
                *branch,
            ) - constant(*angle),
        ),
        Constraint::ParallelPoints { a0, a1, b0, b1 } => {
            normalize(view.point(*a1)?.sub(view.point(*a0)?))
                .clone()
                .cross((normalize(view.point(*b1)?.sub(view.point(*b0)?))).clone())
                .into_iter()
                .collect::<Vec<_>>()
        }
        Constraint::PerpendicularPoints { a0, a1, b0, b1 } => scalar(
            normalize(view.point(*a1)?.sub(view.point(*a0)?))
                .clone()
                .dot((normalize(view.point(*b1)?.sub(view.point(*b0)?))).clone()),
        ),
        Constraint::ArcSweepAnglePoints {
            center,
            start,
            end,
            angle,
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
                branch_angle(start.sub(center.clone()), end.sub(center), normal, *branch)
                    - constant(*angle),
            )
        }

        _ => return Err(ConstraintError::InvalidConstraint("约束分片与分派不匹配")),
    })
}
