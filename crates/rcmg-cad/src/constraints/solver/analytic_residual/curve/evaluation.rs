//! 原可微曲线计算/投影叶；保原输入、分支及单位策略，数学迁移未签收。
use super::*;
pub(super) fn point_at<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: EntityId,
    parameter: S,
) -> Result<XYZ<S>, ConstraintError> {
    let offset = view.entity_offset(id)?;
    let curve = curve(view, id)?;
    let parameter = normalized_parameter(view, id, parameter)?;
    Ok(match curve {
        ParametricCurve::Line { .. } => lerp(
            view.vector_at(offset)?,
            view.vector_at(offset + 3)?,
            parameter,
        ),
        ParametricCurve::Circle { normal, .. } => circular_point(
            view.vector_at(offset)?,
            view.vector_at(offset + 3)?,
            constant_vector(normal),
            parameter,
        ),
        ParametricCurve::CircularArc {
            normal, clockwise, ..
        } => {
            let center = view.vector_at(offset)?;
            let start = view.vector_at(offset + 3)?;
            let end = view.vector_at(offset + 6)?;
            let span = circular_span(
                center.clone(),
                start.clone(),
                end,
                constant_vector(normal),
                *clockwise,
            );
            circular_point(center, start, constant_vector(normal), span * parameter)
        }
        ParametricCurve::Parabola { .. } => view
            .vector_at(offset)?
            .add(
                view.vector_at(offset + 3)?
                    .mul(parameter.clone() * parameter.clone()),
            )
            .add(view.vector_at(offset + 6)?.mul(parameter)),
        ParametricCurve::Hyperbola { branch, .. } => view
            .vector_at(offset)?
            .add(
                view.vector_at(offset + 3)?
                    .mul(S::constant(f64::from(*branch)) * parameter.clone().cosh()),
            )
            .add(view.vector_at(offset + 6)?.mul(parameter.sinh())),
        ParametricCurve::RationalQuadratic { weight, .. } => rational_quadratic(
            view.vector_at(offset)?,
            view.vector_at(offset + 3)?,
            view.vector_at(offset + 6)?,
            f64::from(*weight),
            parameter,
        ),
        ParametricCurve::Ellipse { .. } => view
            .vector_at(offset)?
            .add(view.vector_at(offset + 3)?.mul(parameter.clone().cos()))
            .add(view.vector_at(offset + 6)?.mul(parameter.sin())),
        ParametricCurve::EllipticArc { clockwise, .. } => {
            let start = view.value(offset + 9)?;
            let end = view.value(offset + 10)?;
            let angle = start.clone() + directed_span(start, end, *clockwise) * parameter;
            view.vector_at(offset)?
                .add(view.vector_at(offset + 3)?.mul(angle.clone().cos()))
                .add(view.vector_at(offset + 6)?.mul(angle.sin()))
        }
        ParametricCurve::Bezier { control_points } => {
            let points = (0..control_points.len())
                .map(|index| view.vector_at(offset + index * 3))
                .collect::<Result<Vec<_>, _>>()?;
            de_casteljau(points, parameter)
        }
        ParametricCurve::BSpline {
            degree,
            control_points,
            knots,
            weights,
            ..
        } => rational_bspline(
            *degree,
            control_points.len(),
            |index| view.vector_at(offset + index * 3),
            knots,
            weights,
            parameter,
        )?,
    })
}

pub(super) fn lerp<S: DifferentiableScalar>(start: XYZ<S>, end: XYZ<S>, parameter: S) -> XYZ<S> {
    start
        .clone()
        .mul(S::constant(1.0) - parameter.clone())
        .add(end.mul(parameter))
}
