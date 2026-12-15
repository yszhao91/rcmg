//! 参数曲线约束的可微残差。
use core::ops::{Add, Sub};
use rcmg_core::XYZ;

use alloc::vec::Vec;
use rcmg_traits::DifferentiableScalar;

use super::{
    curve,
    geometry::{EntityState, normalize},
};
use crate::constraints::solver::ConstraintError;
use crate::constraints::types::{Constraint, ContinuityOrder, TangentAlignment};

pub(super) fn one<S: DifferentiableScalar>(
    constraint: &Constraint,
    view: &EntityState<'_, S>,
) -> Result<Vec<S>, ConstraintError> {
    Ok(match constraint {
        Constraint::CurveWeight {
            curve,
            index,
            parameter,
        } => {
            let p = view.raw_parameter(*parameter)?;
            // 分别约束实际权重和可行区间，避免初次超调时截断梯度。
            alloc::vec![
                view.weight(*curve, *index)? - p.clone(),
                p - view.parameter(*parameter)?
            ]
        }
        Constraint::NormalAxis { entity, axis } => {
            let (a, b) = view.line(*axis)?;
            // 三个分量共同确定方向与单位长度，避免法向模长成为虚假自由度。
            view.normal(*entity)?
                .sub(unit(b.sub(a))?)
                .into_iter()
                .collect()
        }
        Constraint::CurveDirection {
            curve: source,
            parameter,
            axis,
            alignment,
        } => {
            let (a, b) = view.line(*axis)?;
            tangent(
                curve::sample(view, *source, *parameter)?.first,
                b.sub(a),
                *alignment,
            )?
        }
        Constraint::PointOnCurve {
            point,
            curve: curve_id,
            parameter,
        } => view
            .point(*point)?
            .sub(curve::sample(view, *curve_id, *parameter)?.point)
            .into_iter()
            .collect::<Vec<_>>(),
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
                delta.clone().length_squared().sqrt() - S::constant(f64::from(*target)),
                delta.dot(tangent)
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
            .into_iter()
            .collect::<Vec<_>>(),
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
                values.extend(a.point.sub(b.point));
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
            let mut values = a
                .point
                .clone()
                .sub(b.point.clone())
                .into_iter()
                .collect::<Vec<_>>();
            if matches!(order, ContinuityOrder::G1 | ContinuityOrder::G2) {
                values.extend(tangent(a.first.clone(), b.first.clone(), *alignment)?);
            }
            if *order == ContinuityOrder::G2 {
                values.extend(
                    a.differential_frame()
                        .ok_or(ConstraintError::InvalidConstraint(
                            "第一条曲线在接点没有有效曲率",
                        ))?
                        .1
                        .sub(
                            b.differential_frame()
                                .ok_or(ConstraintError::InvalidConstraint(
                                    "第二条曲线在接点没有有效曲率",
                                ))?
                                .1,
                        ),
                );
            }
            values
        }
        Constraint::CurveLengthRelation {
            curve_a,
            curve_b,
            ratio,
            offset_m,
        } => alloc::vec![
            curve::length(view, *curve_a)?
                - S::constant(f64::from(*ratio)) * curve::length(view, *curve_b)?
                - S::constant(f64::from(*offset_m))
        ],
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
            .into_iter()
            .collect::<Vec<_>>(),
        _ => return Err(ConstraintError::InvalidConstraint("实体不是参数曲线约束")),
    })
}

fn tangent<S: DifferentiableScalar>(
    first: XYZ<S>,
    second: XYZ<S>,
    alignment: TangentAlignment,
) -> Result<Vec<S>, ConstraintError> {
    let first = unit(first)?;
    let second = unit(second)?;
    Ok(match alignment {
        // 与数值残差保持同一最小表达，防止闭合连续链的自动微分雅可比退化。
        TangentAlignment::Any => first.cross(second).into_iter().collect::<Vec<_>>(),
        TangentAlignment::Same => first.sub(second).into_iter().collect::<Vec<_>>(),
        TangentAlignment::Opposite => first.add(second).into_iter().collect::<Vec<_>>(),
    })
}
fn unit<S: DifferentiableScalar>(value: XYZ<S>) -> Result<XYZ<S>, ConstraintError> {
    if value.clone().length_squared().sqrt().value() <= 1.0e-8 {
        Err(ConstraintError::InvalidConstraint(
            "曲线在约束参数处无有效切向",
        ))
    } else {
        Ok(normalize(value))
    }
}
