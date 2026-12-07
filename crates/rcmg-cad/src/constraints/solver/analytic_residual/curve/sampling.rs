//! 原可微曲线计算/投影叶；保原输入、分支及单位策略，数学迁移未签收。
use super::*;
pub(in crate::constraints::solver::analytic_residual) fn sample<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    curve: EntityId,
    parameter: EntityId,
) -> Result<CurveJet<S>, ConstraintError> {
    let value = view.parameter(parameter)?;
    jet(view, curve, value)
}

pub(in crate::constraints::solver::analytic_residual) fn jet<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: EntityId,
    parameter: S,
) -> Result<CurveJet<S>, ConstraintError> {
    let (minimum, maximum) = domain(view, id)?;
    let span = (maximum.value() - minimum.value()).abs();
    let step = (span * 1.0e-4).max(1.0e-5);
    let point = point_at(view, id, parameter.clone())?;
    let before = point_at(view, id, parameter.clone() - S::constant(step))?;
    let after = point_at(view, id, parameter + S::constant(step))?;
    let first = after
        .clone()
        .sub(before.clone())
        .mul(S::constant(0.5 / step));
    let second = after
        .sub(point.clone().mul(S::constant(2.0)))
        .add(before)
        .mul(S::constant(1.0 / (step * step)));
    Ok(CurveJet {
        point,
        first,
        second,
    })
}

pub(in crate::constraints::solver::analytic_residual) fn length<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: EntityId,
) -> Result<S, ConstraintError> {
    let (start, end) = domain(view, id)?;
    let step = (end.clone() - start.clone()) / S::constant(64.0);
    let mut sum = S::constant(0.0);
    for index in 0..=64 {
        let weight = if index == 0 || index == 64 {
            1.0
        } else if index % 2 == 0 {
            2.0
        } else {
            4.0
        };
        let parameter = start.clone() + step.clone() * S::constant(index as f64);
        sum = sum
            + S::constant(weight)
                * jet(view, id, parameter)?
                    .first
                    .clone()
                    .length_squared()
                    .sqrt();
    }
    Ok(sum * step.abs() / S::constant(3.0))
}
