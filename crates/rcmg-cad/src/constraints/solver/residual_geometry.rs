//! 约束残差模块共用的只读几何访问与基础运算。

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

use super::model::ConstraintError;
use super::super::types::{EntityId, GeometricEntity};

pub(super) fn scalar(value: f32) -> Vec<f64> { vec![f64::from(value)] }

pub(super) fn vector(value: XYZ<f32>) -> Vec<f64> {
    vec![f64::from(value.x), f64::from(value.y), f64::from(value.z)]
}

pub(super) fn point(
    entities: &[GeometricEntity], id: EntityId,
) -> Result<XYZ<f32>, ConstraintError> {
    Ok(match entities.get(id.0).ok_or(ConstraintError::InvalidEntity(id))? {
        GeometricEntity::Point(value) => *value,
        GeometricEntity::Line { start, end } => (*start + *end) * 0.5,
        GeometricEntity::Circle { center, .. } | GeometricEntity::Arc { center, .. } => *center,
        GeometricEntity::Curve(_) | GeometricEntity::Parameter(_) => {
            return Err(ConstraintError::InvalidConstraint("实体不是点"));
        }
    })
}

pub(super) fn line_points(
    entities: &[GeometricEntity], id: EntityId,
) -> Result<(XYZ<f32>, XYZ<f32>), ConstraintError> {
    match entities.get(id.0).ok_or(ConstraintError::InvalidEntity(id))? {
        GeometricEntity::Line { start, end } => Ok((*start, *end)),
        _ => Err(ConstraintError::InvalidConstraint("实体不是线段")),
    }
}

pub(super) fn line_direction(
    entities: &[GeometricEntity], id: EntityId,
) -> Result<XYZ<f32>, ConstraintError> {
    let (start, end) = line_points(entities, id)?;
    Ok(end - start)
}

pub(super) fn point_direction(
    entities: &[GeometricEntity], start: EntityId, end: EntityId,
) -> Result<XYZ<f32>, ConstraintError> {
    Ok(point(entities, end)? - point(entities, start)?)
}

pub(super) fn circle(
    entities: &[GeometricEntity], id: EntityId,
) -> Result<(XYZ<f32>, f32), ConstraintError> {
    match entities.get(id.0).ok_or(ConstraintError::InvalidEntity(id))? {
        GeometricEntity::Circle { center, radius, .. }
        | GeometricEntity::Arc { center, radius, .. } => Ok((*center, *radius)),
        _ => Err(ConstraintError::InvalidConstraint("实体不是圆或圆弧")),
    }
}

pub(super) fn arc_length(
    entities: &[GeometricEntity], id: EntityId,
) -> Result<f32, ConstraintError> {
    match entities.get(id.0).ok_or(ConstraintError::InvalidEntity(id))? {
        GeometricEntity::Arc { radius, start_angle, end_angle, .. } => {
            Ok(radius * (end_angle - start_angle).abs())
        }
        _ => Err(ConstraintError::InvalidConstraint("实体不是圆弧")),
    }
}

pub(super) fn curve_distance(
    entities: &[GeometricEntity], id: EntityId, value: XYZ<f32>,
) -> Result<f32, ConstraintError> {
    match entities.get(id.0) {
        Some(GeometricEntity::Line { start, end }) => Ok(point_line_distance(value, *start, *end)),
        Some(GeometricEntity::Circle { center, radius, .. }
            | GeometricEntity::Arc { center, radius, .. }) => Ok(distance(value, *center) - *radius),
        _ => Err(ConstraintError::InvalidConstraint("实体不是可相切曲线")),
    }
}

pub(super) fn direction_angle(first: XYZ<f32>, second: XYZ<f32>) -> f32 {
    normalize(first).dot(normalize(second)).clamp(-1.0, 1.0).acos()
}

pub(super) fn branch_angle(
    first: XYZ<f32>,
    second: XYZ<f32>,
    plane_normal: XYZ<f32>,
    branch: crate::constraints::AngleBranch,
) -> f32 {
    use crate::constraints::AngleBranch;
    let minor = direction_angle(first, second);
    match branch {
        AngleBranch::Minor => minor,
        AngleBranch::Reflex => core::f32::consts::TAU - minor,
        AngleBranch::CounterClockwise => oriented_angle(first, second, plane_normal),
        AngleBranch::Clockwise => oriented_angle(second, first, plane_normal),
    }
}

fn oriented_angle(first: XYZ<f32>, second: XYZ<f32>, plane_normal: XYZ<f32>) -> f32 {
    let first = normalize(first);
    let second = normalize(second);
    let normal = normalize(plane_normal);
    normal
        .dot(first.cross(second))
        .atan2(first.dot(second))
        .rem_euclid(core::f32::consts::TAU)
}

pub(super) fn distance(first: XYZ<f32>, second: XYZ<f32>) -> f32 { (first - second).length() }

pub(super) fn normalize(value: XYZ<f32>) -> XYZ<f32> {
    let length = value.length();
    if length <= 1.0e-8 { XYZ::new(1.0, 0.0, 0.0) } else { value / length }
}

pub(super) fn point_line_distance(
    value: XYZ<f32>, start: XYZ<f32>, end: XYZ<f32>,
) -> f32 {
    (value - start).cross(end - start).length() / (end - start).length().max(1.0e-8)
}

pub(super) fn reflect(
    value: XYZ<f32>, start: XYZ<f32>, end: XYZ<f32>,
) -> XYZ<f32> {
    let axis = end - start;
    let projection = start + axis * ((value - start).dot(axis) / axis.dot(axis).max(1.0e-8));
    projection * 2.0 - value
}
