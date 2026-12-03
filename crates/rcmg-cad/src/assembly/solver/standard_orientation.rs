//! 标准方向与相切配合求解。

use super::rigid_frame::{compose_frame, frame_residual, inverse_frame};
use super::*;

impl AssemblySolver {
    /// 求解平行配合
    pub(super) fn solve_parallel(
        &self,
        assembly: &mut Assembly,
        comp1_id: ComponentId,
        comp2_id: ComponentId,
        entity1: &MateEntity,
        entity2: &MateEntity,
        alignment: super::Alignment,
    ) -> AssemblyResult<f32> {
        // 获取实体几何信息
        let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

        // 提取方向信息
        let dir1 = geom1
            .direction()
            .ok_or(AssemblyError::InvalidMateEntity("实体1无方向信息".into()))?;
        let dir2 = geom2
            .direction()
            .ok_or(AssemblyError::InvalidMateEntity("实体2无方向信息".into()))?;

        let dir1_normalized = dir1.normalize();
        let dir2_normalized = dir2.normalize();
        let target_for_second = match alignment {
            super::Alignment::Aligned => dir1_normalized,
            super::Alignment::AntiAligned => dir1_normalized * -1.0,
        };
        let residual = dir2_normalized
            .dot(target_for_second)
            .clamp(-1.0, 1.0)
            .acos();

        let comp1 = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

        if residual > self.params.tolerance {
            if !comp1.is_fixed && comp2.is_fixed {
                let target = match alignment {
                    super::Alignment::Aligned => dir2_normalized,
                    super::Alignment::AntiAligned => dir2_normalized * -1.0,
                };
                let comp1_mut = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                let rotation = direction_rotation(dir1_normalized, target, self.params.relaxation);
                comp1_mut.transform = self.apply_rotation(&comp1_mut.transform, rotation);
            } else if comp1.is_fixed && !comp2.is_fixed {
                let comp2_mut = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                let rotation =
                    direction_rotation(dir2_normalized, target_for_second, self.params.relaxation);
                comp2_mut.transform = self.apply_rotation(&comp2_mut.transform, rotation);
            } else if !comp1.is_fixed && !comp2.is_fixed {
                let target_for_first = match alignment {
                    super::Alignment::Aligned => dir2_normalized,
                    super::Alignment::AntiAligned => dir2_normalized * -1.0,
                };
                let first_rotation = direction_rotation(
                    dir1_normalized,
                    target_for_first,
                    self.params.relaxation * 0.5,
                );
                let second_rotation = direction_rotation(
                    dir2_normalized,
                    target_for_second,
                    self.params.relaxation * 0.5,
                );
                let comp1_mut = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                comp1_mut.transform = self.apply_rotation(&comp1_mut.transform, first_rotation);
                let comp2_mut = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                comp2_mut.transform = self.apply_rotation(&comp2_mut.transform, second_rotation);
            }
        }

        Ok(residual)
    }

    /// 求解垂直配合
    pub(super) fn solve_perpendicular(
        &self,
        assembly: &mut Assembly,
        comp1_id: ComponentId,
        comp2_id: ComponentId,
        entity1: &MateEntity,
        entity2: &MateEntity,
    ) -> AssemblyResult<f32> {
        // 获取实体几何信息
        let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

        // 提取方向信息
        let dir1 = geom1
            .direction()
            .ok_or(AssemblyError::InvalidMateEntity("实体1无方向信息".into()))?;
        let dir2 = geom2
            .direction()
            .ok_or(AssemblyError::InvalidMateEntity("实体2无方向信息".into()))?;

        let dir1_normalized = dir1.normalize();
        let dir2_normalized = dir2.normalize();

        // 计算垂直残差（|dot product|）
        let dot = dir1_normalized.dot(dir2_normalized);
        let residual = dot.abs();

        let comp1 = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

        // 应用旋转修正
        if residual > self.params.tolerance {
            // 计算旋转轴（垂直于两个方向的平面）
            let rotation_axis = dir1_normalized.cross(dir2_normalized).normalize();

            // 目标是使 dot product = 0，当前是 dot
            // 需要旋转的角度
            let current_angle = dot.acos();
            let target_angle = core::f32::consts::FRAC_PI_2;
            let correction_angle = target_angle - current_angle;

            if !comp1.is_fixed && comp2.is_fixed {
                let comp1_mut = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                let rotation = rcmg_core::Quat::from_axis_angle(
                    rotation_axis,
                    correction_angle * self.params.relaxation,
                );
                comp1_mut.transform = self.apply_rotation(&comp1_mut.transform, rotation);
            } else if comp1.is_fixed && !comp2.is_fixed {
                let comp2_mut = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                let rotation = rcmg_core::Quat::from_axis_angle(
                    rotation_axis,
                    -correction_angle * self.params.relaxation,
                );
                comp2_mut.transform = self.apply_rotation(&comp2_mut.transform, rotation);
            }
        }

        Ok(residual)
    }

    /// 求解相切配合
    pub(super) fn solve_tangent(
        &self,
        assembly: &mut Assembly,
        entities: MateEntityPair<'_>,
        alignment: super::Alignment,
        contact_mode: super::TangentContactMode,
    ) -> AssemblyResult<f32> {
        let comp1_id = entities.first_component;
        let comp2_id = entities.second_component;
        let entity1 = entities.first_entity;
        let entity2 = entities.second_entity;
        let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;
        let evaluation = evaluate_tangent(&geom1, &geom2, alignment, contact_mode)?;
        let comp1_fixed = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?
            .is_fixed;
        let comp2_fixed = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?
            .is_fixed;
        if evaluation.residual > self.params.tolerance {
            let shared_factor = if !comp1_fixed && !comp2_fixed {
                0.5
            } else {
                1.0
            };
            let correction_factor = self.params.relaxation * shared_factor;
            if !comp1_fixed {
                let component = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                component.transform = component
                    .transform
                    .translated(evaluation.second_translation * -correction_factor);
                if let (Some(current), Some(target)) =
                    (geom1.direction(), evaluation.first_direction_target)
                {
                    let rotation = direction_rotation(current, target, correction_factor);
                    component.transform = self.apply_rotation(&component.transform, rotation);
                }
            }
            if !comp2_fixed {
                let component = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                component.transform = component
                    .transform
                    .translated(evaluation.second_translation * correction_factor);
                if let (Some(current), Some(target)) =
                    (geom2.direction(), evaluation.second_direction_target)
                {
                    let rotation = direction_rotation(current, target, correction_factor);
                    component.transform = self.apply_rotation(&component.transform, rotation);
                }
            }
        }
        Ok(evaluation.residual)
    }

    /// 求解角度配合
    pub(super) fn solve_angle(
        &self,
        assembly: &mut Assembly,
        entities: MateEntityPair<'_>,
        angle: f32,
        _alignment: super::Alignment,
    ) -> AssemblyResult<f32> {
        let comp1_id = entities.first_component;
        let comp2_id = entities.second_component;
        let entity1 = entities.first_entity;
        let entity2 = entities.second_entity;
        // 获取实体几何信息
        let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

        // 提取方向信息
        let dir1 = geom1
            .direction()
            .ok_or(AssemblyError::InvalidMateEntity("实体1无方向信息".into()))?;
        let dir2 = geom2
            .direction()
            .ok_or(AssemblyError::InvalidMateEntity("实体2无方向信息".into()))?;

        let dir1_normalized = dir1.normalize();
        let dir2_normalized = dir2.normalize();

        // 计算当前角度
        let dot = dir1_normalized.dot(dir2_normalized);
        let current_angle = dot.acos();
        let residual = (current_angle - angle).abs();

        let comp1 = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

        // 应用旋转修正
        if residual > self.params.tolerance {
            let rotation_axis = dir1_normalized.cross(dir2_normalized).normalize();
            let correction_angle = angle - current_angle;

            if !comp1.is_fixed && comp2.is_fixed {
                let comp1_mut = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                let rotation = rcmg_core::Quat::from_axis_angle(
                    rotation_axis,
                    correction_angle * self.params.relaxation,
                );
                comp1_mut.transform = self.apply_rotation(&comp1_mut.transform, rotation);
            } else if comp1.is_fixed && !comp2.is_fixed {
                let comp2_mut = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                let rotation = rcmg_core::Quat::from_axis_angle(
                    rotation_axis,
                    -correction_angle * self.params.relaxation,
                );
                comp2_mut.transform = self.apply_rotation(&comp2_mut.transform, rotation);
            }
        }

        Ok(residual)
    }

    /// 求解锁定配合
    pub(super) fn solve_lock(
        &self,
        assembly: &mut Assembly,
        mate: &MateConstraint,
        comp1_id: ComponentId,
        comp2_id: ComponentId,
    ) -> AssemblyResult<f32> {
        let relative = assembly
            .get_mate_reference_state(mate.id)
            .and_then(|state| state.relative_frame)
            .ok_or_else(|| AssemblyError::SolveFailed("锁定配合缺少目标相对坐标架".into()))?;
        let comp1 = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
        let first_transform = comp1.transform;
        let second_transform = comp2.transform;
        let first_fixed = comp1.is_fixed;
        let second_fixed = comp2.is_fixed;
        let (moving, current, target) = if first_fixed && !second_fixed {
            (
                comp2_id,
                second_transform,
                compose_frame(first_transform, relative),
            )
        } else {
            (
                comp1_id,
                first_transform,
                compose_frame(second_transform, inverse_frame(relative)),
            )
        };
        let residual = frame_residual(current, target);
        if residual > self.params.tolerance && !(first_fixed && second_fixed) {
            assembly
                .get_component_mut(moving)
                .ok_or(AssemblyError::ComponentNotFound(moving))?
                .transform = target;
        }
        Ok(residual)
    }
}
