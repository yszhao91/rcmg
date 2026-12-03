//! 参数曲线约束的可微残差。

use alloc::vec::Vec;
use rcmg_calculus::DifferentiableScalar;

use super::{
    curve,
    geometry::{EntityState, Vector3, normalize},
};
use crate::constraints::solver::ConstraintError;
use crate::constraints::types::{Constraint, ContinuityOrder, TangentAlignment};

pub(super) fn one<S: DifferentiableScalar>(
    constraint: &Constraint,
    view: &EntityState<'_, S>,
) -> Result<Vec<S>, ConstraintError> {
    Ok(match constraint {
        Constraint::PointOnCurve {
            point,
            curve: curve_id,
            parameter,
        } => view
            .point(*point)?
            .sub(curve::sample(view, *curve_id, *parameter)?.point)
            .values(),
        Constraint::PointCurveDistance {
            point,
            curve: curve_id,
            parameter,
            distance: target,
        } => {
            let jet = curve::sample(view, *curve_id, *parameter)?;
            let delta = view.point(*point)?.sub(jet.point);
            let tangent = unit(jet.first)?;
            alloc::vec![
                delta.length() - S::constant(f64::from(*target)),
                delta.dot(&tangent)
            ]
        }
        Constraint::CurveCoincident {
            curve_a,
            parameter_a,
            curve_b,
            parameter_b,
        } => curve::sample(view, *curve_a, *parameter_a)?
            .point
            .sub(curve::sample(view, *curve_b, *parameter_b)?.point)
            .values(),
        Constraint::CurveTangent {
            curve_a,
            parameter_a,
            curve_b,
            parameter_b,
            alignment,
            coincident,
        } => {
            let a = curve::sample(view, *curve_a, *parameter_a)?;
            let b = curve::sample(view, *curve_b, *parameter_b)?;
            let mut values = tangent(a.first, b.first, *alignment)?;
            if *coincident {
                values.extend(a.point.sub(b.point).values());
            }
            values
        }
        Constraint::CurveContinuity {
            curve_a,
            parameter_a,
            curve_b,
            parameter_b,
            order,
            alignment,
        } => {
            let a = curve::sample(view, *curve_a, *parameter_a)?;
            let b = curve::sample(view, *curve_b, *parameter_b)?;
            let mut values = a.point.sub(b.point).values();
            if matches!(order, ContinuityOrder::G1 | ContinuityOrder::G2) {
                values.extend(tangent(a.first.clone(), b.first.clone(), *alignment)?);
            }
            if *order == ContinuityOrder::G2 {
                values.extend(
                    curvature(a.first, a.second)?
                        .sub(curvature(b.first, b.second)?)
                        .values(),
                );
            }
            values
        }
        Constraint::CurveLength {
            curve: curve_id,
            length,
        } => alloc::vec![curve::length(view, *curve_id)? - S::constant(f64::from(*length))],
        Constraint::CurveControlPoint {
            curve: curve_id,
            control,
            point,
        } => view
            .point(*point)?
            .sub(curve::control_point(view, *curve_id, *control)?)
            .values(),
        _ => return Err(ConstraintError::InvalidConstraint("实体不是参数曲线约束")),
    })
}

fn tangent<S: DifferentiableScalar>(
    first: Vector3<S>,
    second: Vector3<S>,
    alignment: TangentAlignment,
) -> Result<Vec<S>, ConstraintError> {
    let first = unit(first)?;
    let second = unit(second)?;
    Ok(match alignment {
        // 与数值残差保持同一最小表达，防止闭合连续链的自动微分雅可比退化。
        TangentAlignment::Any => first.cross(&second).values(),
        TangentAlignment::Same => first.sub(second).values(),
        TangentAlignment::Opposite => first.add(second).values(),
    })
}
fn curvature<S: DifferentiableScalar>(
    first: Vector3<S>,
    second: Vector3<S>,
) -> Result<Vector3<S>, ConstraintError> {
    let speed = first.dot(&first);
    if speed.value() <= 1.0e-12 {
        return Err(ConstraintError::InvalidConstraint("曲线在约束参数处退化"));
    }
    Ok(first
        .cross(&second)
        .cross(&first)
        .scale(S::constant(1.0) / (speed.clone() * speed)))
}
fn unit<S: DifferentiableScalar>(value: Vector3<S>) -> Result<Vector3<S>, ConstraintError> {
    if value.length().value() <= 1.0e-8 {
        Err(ConstraintError::InvalidConstraint(
            "曲线在约束参数处无有效切向",
        ))
    } else {
        Ok(normalize(value))
    }
}
