//! 原可微曲线计算/投影叶；保原输入、分支及单位策略，数学迁移未签收。
use super::*;
pub(in crate::constraints::solver::analytic_residual) fn control_point<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: EntityId,
    control: CurveControl,
) -> Result<XYZ<S>, ConstraintError> {
    let offset = view.entity_offset(id)?;
    let curve = curve(view, id)?;
    let point = match (curve, control) {
        (ParametricCurve::Line { .. }, CurveControl::Start)
        | (ParametricCurve::RationalQuadratic { .. }, CurveControl::Start) => {
            view.vector_at(offset)?
        }
        (ParametricCurve::CircularArc { .. }, CurveControl::Start) => view.vector_at(offset + 3)?,
        (ParametricCurve::Line { .. }, CurveControl::End) => view.vector_at(offset + 3)?,
        (ParametricCurve::CircularArc { .. }, CurveControl::End)
        | (ParametricCurve::RationalQuadratic { .. }, CurveControl::End) => {
            view.vector_at(offset + 6)?
        }
        (ParametricCurve::Circle { .. }, CurveControl::Center)
        | (ParametricCurve::CircularArc { .. }, CurveControl::Center)
        | (ParametricCurve::Ellipse { .. }, CurveControl::Center)
        | (ParametricCurve::EllipticArc { .. }, CurveControl::Center)
        | (ParametricCurve::Hyperbola { .. }, CurveControl::Center)
        | (ParametricCurve::Parabola { .. }, CurveControl::Center) => view.vector_at(offset)?,
        (ParametricCurve::Circle { .. }, CurveControl::Rim) => view.vector_at(offset + 3)?,
        (
            ParametricCurve::Parabola { .. }
            | ParametricCurve::Ellipse { .. }
            | ParametricCurve::EllipticArc { .. }
            | ParametricCurve::Hyperbola { .. },
            CurveControl::Major,
        ) => view.vector_at(offset)?.add(view.vector_at(offset + 3)?),
        (
            ParametricCurve::Parabola { .. }
            | ParametricCurve::Ellipse { .. }
            | ParametricCurve::EllipticArc { .. }
            | ParametricCurve::Hyperbola { .. },
            CurveControl::Minor,
        ) => view.vector_at(offset)?.add(view.vector_at(offset + 6)?),
        (ParametricCurve::RationalQuadratic { .. }, CurveControl::Control(1)) => {
            view.vector_at(offset + 3)?
        }
        (
            ParametricCurve::Bezier { control_points }
            | ParametricCurve::BSpline { control_points, .. },
            CurveControl::Control(index),
        ) if index < control_points.len() => view.vector_at(offset + index * 3)?,
        (_, CurveControl::Start) => {
            let (start, _) = domain(view, id)?;
            point_at(view, id, start)?
        }
        (_, CurveControl::End) => {
            let (_, end) = domain(view, id)?;
            point_at(view, id, end)?
        }
        _ => return Err(ConstraintError::InvalidConstraint("曲线不存在指定控制元素")),
    };
    Ok(point)
}

pub(super) fn constant_vector<S: DifferentiableScalar>(value: &rcmg_core::XYZ<f32>) -> XYZ<S> {
    XYZ::new(
        S::constant(f64::from(value.x)),
        S::constant(f64::from(value.y)),
        S::constant(f64::from(value.z)),
    )
}
