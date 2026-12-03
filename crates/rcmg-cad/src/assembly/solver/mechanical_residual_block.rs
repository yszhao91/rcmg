//! 机械副与传动关系的有符号残差块。

use alloc::{vec, vec::Vec};

use super::residual_block::{
    TransformOverride, alignment_rows, component_transform, normalized, perpendicular_basis,
    scalar_reference_residual, signed_axis_angle, signed_limit,
};
use super::standard_residual::{axis, position, world_geometry};
use super::{Assembly, AssemblyError, AssemblyResult, MateConstraint, MechanicalMate};

pub(super) fn evaluate_mechanical_residual_block(
    assembly: &Assembly,
    mate: &MateConstraint,
    mechanical: &MechanicalMate,
    transform_override: TransformOverride,
) -> AssemblyResult<Vec<f32>> {
    let first = component_transform(
        assembly,
        mate.entities[0].component_id(),
        transform_override,
    )?;
    let second = component_transform(
        assembly,
        mate.entities[1].component_id(),
        transform_override,
    )?;

    match mechanical {
        MechanicalMate::Gear { .. } => Ok(vec![
            scalar_reference_residual(assembly, mate, transform_override)?.ok_or_else(|| {
                AssemblyError::InvalidMateEntity("齿轮配合缺少标量运动关系".into())
            })?,
        ]),
        MechanicalMate::Cam { .. } => {
            let cam = world_geometry(assembly, &mate.entities[0], transform_override)?;
            let follower = world_geometry(assembly, &mate.entities[1], transform_override)?;
            let (cam_origin, cam_axis) = axis(&cam)?;
            let cam_axis = normalized(cam_axis)?;
            let radius = cam
                .radius()
                .filter(|radius| radius.is_finite() && *radius > 0.0)
                .ok_or_else(|| {
                    AssemblyError::InvalidMateEntity("凸轮旋转轮廓缺少正有限半径".into())
                })?;
            let delta = position(&follower)? - cam_origin;
            let radial = delta - cam_axis * delta.dot(cam_axis);
            Ok(vec![radial.length() - radius])
        }
        MechanicalMate::Hinge { angle_limits } => {
            let axis = joint_axis(assembly, mate, first.z_axis, transform_override)?;
            let delta = second.origin - first.origin;
            let alignment = alignment_rows(second.z_axis, axis)?;
            let mut result = vec![delta.x, delta.y, delta.z, alignment[0], alignment[1]];
            if let Some((minimum, maximum)) = angle_limits {
                let relative = signed_axis_angle(second, axis)? - signed_axis_angle(first, axis)?;
                result.push(signed_limit(relative, *minimum, *maximum)?);
            }
            Ok(result)
        }
        MechanicalMate::Slider { distance_limits } => {
            let axis = joint_axis(assembly, mate, first.x_axis, transform_override)?;
            let delta = second.origin - first.origin;
            let (u, v) = perpendicular_basis(axis)?;
            let alignment = alignment_rows(second.x_axis, axis)?;
            let mut result = vec![
                delta.dot(u),
                delta.dot(v),
                alignment[0],
                alignment[1],
                signed_axis_angle(second, axis)? - signed_axis_angle(first, axis)?,
            ];
            if let Some((minimum, maximum)) = distance_limits {
                result.push(signed_limit(delta.dot(axis), *minimum, *maximum)?);
            }
            Ok(result)
        }
        MechanicalMate::Screw { pitch, .. } => {
            finite(*pitch, "螺距")?;
            let axis = joint_axis(assembly, mate, first.x_axis, transform_override)?;
            let delta = second.origin - first.origin;
            let (u, v) = perpendicular_basis(axis)?;
            let alignment = alignment_rows(second.x_axis, axis)?;
            Ok(vec![
                delta.dot(u),
                delta.dot(v),
                alignment[0],
                alignment[1],
                scalar_reference_residual(assembly, mate, transform_override)?.ok_or_else(
                    || AssemblyError::InvalidMateEntity("螺旋配合缺少标量运动关系".into()),
                )?,
            ])
        }
        MechanicalMate::UniversalJoint => {
            let delta = second.origin - first.origin;
            Ok(vec![
                delta.x,
                delta.y,
                delta.z,
                normalized(first.z_axis)?.dot(normalized(second.z_axis)?),
            ])
        }
        MechanicalMate::RackPinion { .. } => Ok(vec![
            scalar_reference_residual(assembly, mate, transform_override)?.ok_or_else(|| {
                AssemblyError::InvalidMateEntity("齿条齿轮配合缺少标量运动关系".into())
            })?,
        ]),
    }
}

fn joint_axis(
    assembly: &Assembly,
    mate: &MateConstraint,
    fallback: rcmg_core::XYZ<f32>,
    transform_override: TransformOverride,
) -> AssemblyResult<rcmg_core::XYZ<f32>> {
    match mate.entities.get(2) {
        Some(entity) => component_transform(assembly, entity.component_id(), transform_override)
            .and_then(|transform| normalized(transform.z_axis)),
        None => normalized(fallback),
    }
}

fn finite(value: f32, name: &str) -> AssemblyResult<()> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(AssemblyError::InvalidMateEntity(alloc::format!(
            "{name}必须为有限数值"
        )))
    }
}
