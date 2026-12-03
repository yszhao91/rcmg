//! 高级几何配合的有符号残差块。

use alloc::{vec, vec::Vec};

use super::residual_block::{
    TransformOverride, alignment_rows, component_transform, normalized, perpendicular_basis,
    scalar_reference_residual, signed_limit,
};
use super::standard_residual::{axis, direction, plane_normal, position, world_geometry};
use super::{AdvancedMate, Assembly, AssemblyResult, LimitType, MateConstraint};

pub(super) fn evaluate_advanced_residual_block(
    assembly: &Assembly,
    mate: &MateConstraint,
    advanced: &AdvancedMate,
    transform_override: TransformOverride,
) -> AssemblyResult<Vec<f32>> {
    match advanced {
        AdvancedMate::Symmetric => {
            let first = world_geometry(assembly, &mate.entities[0], transform_override)?;
            let second = world_geometry(assembly, &mate.entities[1], transform_override)?;
            let plane = world_geometry(assembly, &mate.entities[2], transform_override)?;
            let first_position = position(&first)?;
            let second_position = position(&second)?;
            let plane_origin = position(&plane)?;
            let normal = plane_normal(&plane).ok_or_else(|| {
                super::AssemblyError::InvalidMateEntity("对称配合第三引用必须提供平面法向".into())
            })?;
            let (u, v) = perpendicular_basis(normal)?;
            let midpoint = (first_position + second_position) * 0.5;
            let connection = second_position - first_position;
            Ok(vec![
                (midpoint - plane_origin).dot(normal),
                connection.dot(u),
                connection.dot(v),
            ])
        }
        AdvancedMate::Width { centering } => {
            let tab = world_geometry(assembly, &mate.entities[0], transform_override)?;
            let first_slot = world_geometry(assembly, &mate.entities[1], transform_override)?;
            let second_slot = world_geometry(assembly, &mate.entities[2], transform_override)?;
            let tab_origin = position(&tab)?;
            let first_origin = position(&first_slot)?;
            let second_origin = position(&second_slot)?;
            let tab_normal = plane_normal(&tab).ok_or_else(|| {
                super::AssemblyError::InvalidMateEntity("宽度配合第一引用必须提供平面法向".into())
            })?;
            let slot_normal = plane_normal(&first_slot).ok_or_else(|| {
                super::AssemblyError::InvalidMateEntity("宽度配合槽面必须提供平面法向".into())
            })?;
            let span = second_origin - first_origin;
            let width_axis = normalized(span)?;
            let center = (first_origin + second_origin) * 0.5;
            let coordinate = (tab_origin - center).dot(width_axis);
            let position_residual = if *centering {
                coordinate
            } else {
                signed_limit(coordinate, -0.5 * span.length(), 0.5 * span.length())?
            };
            let orientation = alignment_rows(tab_normal, slot_normal)?;
            Ok(vec![position_residual, orientation[0], orientation[1]])
        }
        AdvancedMate::Path { distance, .. } => {
            let point_geometry = world_geometry(assembly, &mate.entities[0], transform_override)?;
            let path_geometry = world_geometry(assembly, &mate.entities[1], transform_override)?;
            let point = position(&point_geometry)?;
            let (path_origin, path_axis) = axis(&path_geometry)?;
            let delta = point - path_origin;
            let (u, v) = perpendicular_basis(path_axis)?;
            let component = component_transform(
                assembly,
                mate.entities[0].component_id(),
                transform_override,
            )?;
            let orientation = alignment_rows(component.x_axis, path_axis)?;
            Ok(vec![
                delta.dot(u),
                delta.dot(v),
                delta.dot(path_axis) - *distance,
                orientation[0],
                orientation[1],
            ])
        }
        AdvancedMate::LinearCoupler { .. } => Ok(vec![
            scalar_reference_residual(assembly, mate, transform_override)?.ok_or_else(|| {
                super::AssemblyError::InvalidMateEntity("线性耦合缺少标量运动关系".into())
            })?,
        ]),
        AdvancedMate::Limit {
            limit_type,
            minimum,
            maximum,
        } => {
            let first = world_geometry(assembly, &mate.entities[0], transform_override)?;
            let second = world_geometry(assembly, &mate.entities[1], transform_override)?;
            let value = match limit_type {
                LimitType::Distance => (position(&second)? - position(&first)?).length(),
                LimitType::Angle => direction(&first)?
                    .dot(direction(&second)?)
                    .clamp(-1.0, 1.0)
                    .acos(),
            };
            Ok(vec![signed_limit(value, *minimum, *maximum)?])
        }
        AdvancedMate::ProfileCenter => {
            let first = world_geometry(assembly, &mate.entities[0], transform_override)?;
            let second = world_geometry(assembly, &mate.entities[1], transform_override)?;
            let delta = position(&second)? - position(&first)?;
            let normal = match first.direction() {
                Some(value) => normalized(value)?,
                None => {
                    let frame = component_transform(
                        assembly,
                        mate.entities[0].component_id(),
                        transform_override,
                    )?;
                    normalized(frame.z_axis)?
                }
            };
            let (u, v) = perpendicular_basis(normal)?;
            Ok(vec![delta.dot(u), delta.dot(v)])
        }
        AdvancedMate::BeltChain { belt_length } => {
            let mut length = 0.0;
            for pair in mate.entities.windows(2) {
                let first = world_geometry(assembly, &pair[0], transform_override)?;
                let second = world_geometry(assembly, &pair[1], transform_override)?;
                length += (position(&second)? - position(&first)?).length();
            }
            if mate.entities.len() > 2 {
                let last = world_geometry(
                    assembly,
                    &mate.entities[mate.entities.len() - 1],
                    transform_override,
                )?;
                let start = world_geometry(assembly, &mate.entities[0], transform_override)?;
                length += (position(&start)? - position(&last)?).length();
            }
            Ok(vec![length - *belt_length])
        }
        AdvancedMate::CamFollower => {
            let cam = world_geometry(assembly, &mate.entities[0], transform_override)?;
            let follower = world_geometry(assembly, &mate.entities[1], transform_override)?;
            let (axis_origin, axis_direction) = axis(&cam)?;
            let contact = position(&follower)?;
            let delta = contact - axis_origin;
            let radial = delta - axis_direction * delta.dot(axis_direction);
            let radius = cam.radius().ok_or_else(|| {
                super::AssemblyError::InvalidMateEntity(
                    "凸轮从动配合要求可解析半径的圆柱或圆弧凸轮几何".into(),
                )
            })?;
            Ok(vec![radial.length() - radius])
        }
    }
}
