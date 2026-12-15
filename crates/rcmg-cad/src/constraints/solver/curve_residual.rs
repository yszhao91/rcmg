//! 参数曲线约束的独立残差实现。

use rcmg_curve::ParametricCurve;

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::ConstraintError;
use crate::constraints::types::{
    Constraint, ContinuityOrder, EntityId, GeometricEntity, TangentAlignment,
};

pub(crate) fn one(
    constraint: &Constraint,
    entities: &[GeometricEntity],
) -> Result<Vec<f64>, ConstraintError> {
    Ok(match constraint {
        Constraint::CurveWeight {
            curve: id,
            index,
            parameter: at,
        } => {
            let w = crate::constraints::types::weight(curve(entities, *id)?, *index)
                .ok_or(ConstraintError::InvalidConstraint("权重下标无效"))?;
            let Some(GeometricEntity::Parameter(p)) = entities.get(at.0) else {
                return Err(ConstraintError::InvalidEntity(*at));
            };
            vec![f64::from(w - p.value), f64::from(p.value - p.resolved())]
        }
        Constraint::NormalAxis { entity, axis } => {
            let n = entities
                .get(entity.0)
                .and_then(crate::constraints::types::normal)
                .ok_or(ConstraintError::InvalidConstraint("实体不具有圆法向"))?;
            vector(unit(n)? - unit(direction(entities, *axis)?)?)
        }
        Constraint::CurveDirection {
            curve,
            parameter,
            axis,
            alignment,
        } => tangent_residual(
            sample(entities, *curve, *parameter)?.first,
            direction(entities, *axis)?,
            *alignment,
        )?,
        Constraint::PointOnCurve {
            point: point_id,
            curve: curve_id,
            parameter: parameter_id,
        } => {
            vector(point(entities, *point_id)? - sample(entities, *curve_id, *parameter_id)?.point)
        }
        Constraint::PointCurveDistance {
            point: point_id,
            curve: curve_id,
            parameter: parameter_id,
            distance,
        } => {
            let jet = sample(entities, *curve_id, *parameter_id)?;
            let delta = point(entities, *point_id)? - jet.point;
            let tangent = unit(jet.first)?;
            vec![
                f64::from(delta.length() - distance),
                f64::from(delta.dot(tangent)),
            ]
        }
        Constraint::CurveCoincident {
            curve_a,
            parameter_a,
            curve_b,
            parameter_b,
        } => vector(
            sample(entities, *curve_a, *parameter_a)?.point
                - sample(entities, *curve_b, *parameter_b)?.point,
        ),
        Constraint::CurveTangent {
            curve_a,
            parameter_a,
            curve_b,
            parameter_b,
            alignment,
            coincident,
        } => {
            let a = sample(entities, *curve_a, *parameter_a)?;
            let b = sample(entities, *curve_b, *parameter_b)?;
            let mut values = tangent_residual(a.first, b.first, *alignment)?;
            if *coincident {
                values.extend(vector(a.point - b.point));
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
            let a = sample(entities, *curve_a, *parameter_a)?;
            let b = sample(entities, *curve_b, *parameter_b)?;
            let mut values = vector(a.point - b.point);
            if matches!(order, ContinuityOrder::G1 | ContinuityOrder::G2) {
                values.extend(tangent_residual(a.first, b.first, *alignment)?);
            }
            if *order == ContinuityOrder::G2 {
                values.extend(vector(
                    a.differential_frame()
                        .ok_or(ConstraintError::InvalidConstraint(
                            "第一条曲线在接点没有有效曲率",
                        ))?
                        .1
                        - b.differential_frame()
                            .ok_or(ConstraintError::InvalidConstraint(
                                "第二条曲线在接点没有有效曲率",
                            ))?
                            .1,
                ));
            }
            values
        }
        Constraint::CurveLengthRelation {
            curve_a,
            curve_b,
            ratio,
            offset_m,
        } => {
            let a = curve(entities, *curve_a)?
                .length()
                .map_err(ConstraintError::CurveIntegration)?;
            let b = curve(entities, *curve_b)?
                .length()
                .map_err(ConstraintError::CurveIntegration)?;
            vec![f64::from(a) - f64::from(*ratio) * f64::from(b) - f64::from(*offset_m)]
        }
        Constraint::CurveLength {
            curve: curve_id,
            length,
        } => {
            vec![f64::from(
                curve(entities, *curve_id)?
                    .length()
                    .map_err(ConstraintError::CurveIntegration)?
                    - length,
            )]
        }
        Constraint::CurveControlPoint {
            curve: curve_id,
            control,
            point: point_id,
        } => {
            let control_point = curve(entities, *curve_id)?
                .control_point(*control)
                .ok_or(ConstraintError::InvalidConstraint("曲线不存在指定控制元素"))?;
            vector(point(entities, *point_id)? - control_point)
        }
        _ => return Err(ConstraintError::InvalidConstraint("实体不是参数曲线约束")),
    })
}

fn sample(
    entities: &[GeometricEntity],
    curve_id: EntityId,
    parameter_id: EntityId,
) -> Result<rcmg_curve::CurveJet, ConstraintError> {
    Ok(curve(entities, curve_id)?.jet(parameter(entities, parameter_id)?))
}

fn curve(entities: &[GeometricEntity], id: EntityId) -> Result<&ParametricCurve, ConstraintError> {
    match entities
        .get(id.0)
        .ok_or(ConstraintError::InvalidEntity(id))?
    {
        GeometricEntity::Curve(value) => Ok(value),
        _ => Err(ConstraintError::InvalidConstraint("实体不是参数曲线")),
    }
}

fn parameter(entities: &[GeometricEntity], id: EntityId) -> Result<f32, ConstraintError> {
    match entities
        .get(id.0)
        .ok_or(ConstraintError::InvalidEntity(id))?
    {
        GeometricEntity::Parameter(value) => Ok(value.resolved()),
        _ => Err(ConstraintError::InvalidConstraint("实体不是曲线参数")),
    }
}

fn point(entities: &[GeometricEntity], id: EntityId) -> Result<XYZ<f32>, ConstraintError> {
    match entities
        .get(id.0)
        .ok_or(ConstraintError::InvalidEntity(id))?
    {
        GeometricEntity::Point(value) => Ok(*value),
        _ => Err(ConstraintError::InvalidConstraint("实体不是点")),
    }
}

fn direction(entities: &[GeometricEntity], id: EntityId) -> Result<XYZ<f32>, ConstraintError> {
    match entities.get(id.0) {
        Some(GeometricEntity::Line { start, end }) => Ok(*end - *start),
        _ => Err(ConstraintError::InvalidConstraint("方向轴必须为非退化线段")),
    }
}

fn tangent_residual(
    first_a: XYZ<f32>,
    first_b: XYZ<f32>,
    alignment: TangentAlignment,
) -> Result<Vec<f64>, ConstraintError> {
    let a = unit(first_a)?;
    let b = unit(first_b)?;
    // 已知方向时直接约束单位切向差，避免“叉积 + 点积”产生相关方程，
    // 并避免点积在平行解附近一阶导数退化。未知方向仍用叉积表达平行关系。
    Ok(match alignment {
        TangentAlignment::Any => vector(a.cross(b)),
        TangentAlignment::Same => vector(a - b),
        TangentAlignment::Opposite => vector(a + b),
    })
}

fn unit(value: XYZ<f32>) -> Result<XYZ<f32>, ConstraintError> {
    let length = value.length();
    if length <= 1.0e-8 {
        Err(ConstraintError::InvalidConstraint(
            "曲线在约束参数处无有效切向",
        ))
    } else {
        Ok(value / length)
    }
}

fn vector(value: XYZ<f32>) -> Vec<f64> {
    vec![f64::from(value.x), f64::from(value.y), f64::from(value.z)]
}
