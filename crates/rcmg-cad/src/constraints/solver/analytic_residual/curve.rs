//! CAD只投影原实体状态；控制语义、Jet与固定求积直接由Curve/Calculus Owner处理。
use super::geometry::EntityState;
use crate::constraints::solver::ConstraintError;
use crate::constraints::types::EntityId;
use rcmg_core::XYZ;
use rcmg_curve::{CurveControl, CurveJet, nurbs::NurbsProjectionError};
use rcmg_traits::DifferentiableScalar;

mod errors;

pub(super) fn sample<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: EntityId,
    parameter: EntityId,
) -> Result<CurveJet<S>, ConstraintError> {
    jet(view, id, view.parameter(parameter)?)
}

fn jet<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: EntityId,
    parameter: S,
) -> Result<CurveJet<S>, ConstraintError> {
    if let Some(nurbs) = view.frozen_nurbs(id)? {
        let offset = view.entity_offset(id)?;
        nurbs
            .jet_with(parameter, usize::MAX, |i| view.vector_at(offset + i * 3))
            .map_err(errors::projection)
    } else {
        Ok(view.projected_curve(id)?.jet(parameter))
    }
}

pub(super) fn control_point<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: EntityId,
    control: CurveControl,
) -> Result<XYZ<S>, ConstraintError> {
    if let Some(nurbs) = view.frozen_nurbs(id)? {
        match control {
            CurveControl::Control(i) if i < nurbs.control_count() => {
                return view.vector_at(view.entity_offset(id)? + i * 3);
            }
            CurveControl::Start | CurveControl::End => {
                let (a, b) = nurbs.parameter_range();
                let t = if control == CurveControl::Start { a } else { b };
                return Ok(jet(view, id, S::constant(f64::from(t)))?.point);
            }
            _ => {}
        }
    } else if let Some(point) = view.projected_curve(id)?.control_point(control) {
        return Ok(point);
    }
    Err(ConstraintError::InvalidConstraint("曲线不存在指定控制元素"))
}

pub(super) fn length<S: DifferentiableScalar>(
    view: &EntityState<'_, S>,
    id: EntityId,
) -> Result<S, ConstraintError> {
    let range = if let Some(nurbs) = view.frozen_nurbs(id)? {
        let (a, b) = nurbs.parameter_range();
        (S::constant(f64::from(a)), S::constant(f64::from(b)))
    } else {
        view.projected_curve(id)?.domain()
    };
    rcmg_curve::fixed_curve_length_with(
        range,
        rcmg_calculus::FixedRule::Simpson { intervals: 64 },
        65,
        |t| jet(view, id, t),
    )
    .map_err(errors::integration)
}
