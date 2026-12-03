//! 标准配合的向量残差块。
//!
//! 一个配合可能对应多个独立方程。全局 Jacobian 按这些分量展开，不能把同轴、
//! 平面重合和点重合压缩成一个绝对值标量。

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_geometry::CoordinateSystem;

use super::mate_entity::GeometryData;
use super::standard_residual::{
    alignment_sign, axis, direction, evaluate_standard_residual, optional_direction, plane_normal,
    position, world_geometry,
};
use super::{
    Alignment, Assembly, AssemblyError, AssemblyResult, ComponentId, MateConstraint, StandardMate,
};

const BASIS_EPSILON: f32 = 1.0e-7;

/// 将一个标准配合展开为稳定顺序的残差分量。
pub(super) fn evaluate_standard_residual_block(
    assembly: &Assembly,
    mate: &MateConstraint,
    standard: &StandardMate,
    transform_override: Option<(ComponentId, CoordinateSystem)>,
) -> AssemblyResult<Vec<f32>> {
    let [first_entity, second_entity, ..] = mate.entities.as_slice() else {
        return Err(AssemblyError::InvalidMateEntity(
            "标准配合至少需要两个实体".into(),
        ));
    };
    let first = world_geometry(assembly, first_entity, transform_override)?;
    let second = world_geometry(assembly, second_entity, transform_override)?;
    match standard {
        StandardMate::Coincident { alignment } => coincident(&first, &second, *alignment),
        StandardMate::Concentric { alignment } | StandardMate::CoaxialConcentric { alignment } => {
            concentric(&first, &second, *alignment)
        }
        StandardMate::Distance {
            distance: target_distance,
            alignment,
            flip_dimension,
        } => distance(
            &first,
            &second,
            *target_distance,
            *alignment,
            *flip_dimension,
        ),
        StandardMate::Parallel { alignment } => Ok(direction_block(
            direction(&first)?,
            direction(&second)?,
            *alignment,
        )),
        StandardMate::Perpendicular => Ok(vec![direction(&first)?.dot(direction(&second)?)]),
        StandardMate::Angle {
            angle: target_angle,
            alignment,
            flip_dimension,
        } => angle(&first, &second, *target_angle, *alignment, *flip_dimension),
        StandardMate::Tangent { .. } => Ok(vec![evaluate_standard_residual(
            assembly,
            mate,
            standard,
            transform_override,
        )?]),
        StandardMate::Lock | StandardMate::Fixed => lock(assembly, mate, transform_override),
    }
}

fn coincident(
    first: &GeometryData,
    second: &GeometryData,
    alignment: Alignment,
) -> AssemblyResult<Vec<f32>> {
    let first_position = position(first)?;
    let second_position = position(second)?;
    match (plane_normal(first), plane_normal(second)) {
        (Some(first_normal), Some(second_normal)) => {
            let mut values = vec![(second_position - first_position).dot(first_normal)];
            values.extend(direction_block(first_normal, second_normal, alignment));
            Ok(values)
        }
        (Some(normal), None) => Ok(vec![(second_position - first_position).dot(normal)]),
        (None, Some(normal)) => Ok(vec![(first_position - second_position).dot(normal)]),
        _ => {
            let delta = second_position - first_position;
            let mut values = vec![delta.x, delta.y, delta.z];
            if let (Some(first), Some(second)) =
                (optional_direction(first), optional_direction(second))
            {
                values.extend(direction_block(first, second, alignment));
            }
            Ok(values)
        }
    }
}

fn concentric(
    first: &GeometryData,
    second: &GeometryData,
    alignment: Alignment,
) -> AssemblyResult<Vec<f32>> {
    let (first_origin, first_direction) = axis(first)?;
    let (second_origin, second_direction) = axis(second)?;
    let (u, v) = perpendicular_basis(first_direction);
    let delta = second_origin - first_origin;
    let mut values = vec![delta.dot(u), delta.dot(v)];
    values.extend(direction_block(
        first_direction,
        second_direction,
        alignment,
    ));
    Ok(values)
}

fn distance(
    first: &GeometryData,
    second: &GeometryData,
    target: f32,
    alignment: Alignment,
    flip: bool,
) -> AssemblyResult<Vec<f32>> {
    if !target.is_finite() {
        return Err(AssemblyError::InvalidMateEntity(
            "距离目标必须为有限数值".into(),
        ));
    }
    let first_position = position(first)?;
    let second_position = position(second)?;
    let sign = if flip { -1.0 } else { 1.0 } * alignment_sign(alignment);
    match (plane_normal(first), plane_normal(second)) {
        (Some(first_normal), Some(second_normal)) => {
            let mut values =
                vec![(second_position - first_position).dot(first_normal) - target * sign];
            values.extend(direction_block(first_normal, second_normal, alignment));
            Ok(values)
        }
        (Some(normal), None) => Ok(vec![
            (second_position - first_position).dot(normal) - target * sign,
        ]),
        (None, Some(normal)) => Ok(vec![
            (first_position - second_position).dot(normal) - target * sign,
        ]),
        _ => Ok(vec![
            (second_position - first_position).length() - target.abs(),
        ]),
    }
}

fn angle(
    first: &GeometryData,
    second: &GeometryData,
    angle: f32,
    alignment: Alignment,
    flip: bool,
) -> AssemblyResult<Vec<f32>> {
    if !angle.is_finite() {
        return Err(AssemblyError::InvalidMateEntity(
            "角度目标必须为有限弧度".into(),
        ));
    }
    let actual = direction(first)?
        .dot(direction(second)?)
        .clamp(-1.0, 1.0)
        .acos();
    let mut target = angle.abs().clamp(0.0, core::f32::consts::PI);
    if flip {
        target = core::f32::consts::PI - target;
    }
    if matches!(alignment, Alignment::AntiAligned) {
        target = core::f32::consts::PI - target;
    }
    Ok(vec![actual - target])
}

fn lock(
    assembly: &Assembly,
    mate: &MateConstraint,
    transform_override: Option<(ComponentId, CoordinateSystem)>,
) -> AssemblyResult<Vec<f32>> {
    let target = assembly
        .get_mate_lock_target(mate.id)
        .ok_or_else(|| AssemblyError::InvalidMateEntity("锁定配合缺少目标相对坐标架".into()))?;
    let first_id = mate.entities[0].component_id();
    let second_id = mate.entities[1].component_id();
    let first = component_transform(assembly, first_id, transform_override)?;
    let second = component_transform(assembly, second_id, transform_override)?;
    let relative = target.relative;
    let target_origin = first.origin + rotate_local(&first, relative.origin);
    let target_x = rotate_local(&first, relative.x_axis);
    let target_y = rotate_local(&first, relative.y_axis);
    let target_z = rotate_local(&first, relative.z_axis);
    let translation = second.origin - target_origin;
    let rotation = (second.x_axis.cross(target_x)
        + second.y_axis.cross(target_y)
        + second.z_axis.cross(target_z))
        * 0.5;
    Ok(vec![
        translation.x,
        translation.y,
        translation.z,
        rotation.x,
        rotation.y,
        rotation.z,
    ])
}

fn component_transform(
    assembly: &Assembly,
    component_id: ComponentId,
    transform_override: Option<(ComponentId, CoordinateSystem)>,
) -> AssemblyResult<CoordinateSystem> {
    match transform_override {
        Some((id, transform)) if id == component_id => Ok(transform),
        _ => assembly
            .get_component(component_id)
            .map(|component| component.transform)
            .ok_or(AssemblyError::ComponentNotFound(component_id)),
    }
}

fn rotate_local(frame: &CoordinateSystem, value: XYZ<f32>) -> XYZ<f32> {
    frame.x_axis * value.x + frame.y_axis * value.y + frame.z_axis * value.z
}

/// 两个单位方向的二自由度对齐残差，并增加一个分支判定分量避免反平行驻点。
fn direction_block(first: XYZ<f32>, second: XYZ<f32>, alignment: Alignment) -> Vec<f32> {
    let target = second * alignment_sign(alignment);
    let cross = first.cross(target);
    let (u, v) = perpendicular_basis(first);
    vec![
        cross.dot(u),
        cross.dot(v),
        1.0 - first.dot(target).clamp(-1.0, 1.0),
    ]
}

fn perpendicular_basis(direction: XYZ<f32>) -> (XYZ<f32>, XYZ<f32>) {
    let seed = if direction.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let mut u = direction.cross(seed);
    if u.length() <= BASIS_EPSILON {
        u = direction.cross(XYZ::new(0.0, 0.0, 1.0));
    }
    u = u.normalize();
    (u, direction.cross(u).normalize())
}
