//! 标准位置配合求解。

use super::*;

impl AssemblySolver {
    /// 求解重合配合
    pub(super) fn solve_coincident(
        &self,
        assembly: &mut Assembly,
        comp1_id: ComponentId,
        comp2_id: ComponentId,
        entity1: &MateEntity,
        entity2: &MateEntity,
        alignment: super::Alignment,
    ) -> AssemblyResult<f32> {
        let first = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let second = self.get_entity_geometry(assembly, comp2_id, entity2)?;
        let angular = if first.direction().is_some() && second.direction().is_some() {
            self.solve_parallel(assembly, comp1_id, comp2_id, entity1, entity2, alignment)?
        } else {
            0.0
        };
        let first = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let second = self.get_entity_geometry(assembly, comp2_id, entity2)?;
        let first_position = first.position().ok_or(AssemblyError::InvalidMateEntity(
            "重合实体 1 没有位置".into(),
        ))?;
        let second_position = second.position().ok_or(AssemblyError::InvalidMateEntity(
            "重合实体 2 没有位置".into(),
        ))?;
        let full_delta = first_position - second_position;
        let delta = match first {
            super::mate_entity::GeometryData::Plane { normal, .. } => {
                let normal = normal.normalize();
                normal * full_delta.dot(normal)
            }
            _ => full_delta,
        };
        let position_residual = delta.length();
        let (first_fixed, second_fixed) = {
            let first = assembly
                .get_component(comp1_id)
                .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
            let second = assembly
                .get_component(comp2_id)
                .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
            (first.is_fixed, second.is_fixed)
        };
        if position_residual > self.params.tolerance {
            let correction = delta * self.params.relaxation;
            if first_fixed && !second_fixed {
                let component = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                component.transform = component.transform.translated(correction);
            } else if second_fixed && !first_fixed {
                let component = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                component.transform = component.transform.translated(correction * -1.0);
            } else if !first_fixed && !second_fixed {
                let component = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                component.transform = component.transform.translated(correction * -0.5);
                let component = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                component.transform = component.transform.translated(correction * 0.5);
            }
        }
        Ok(position_residual + angular)
    }

    /// 求解同轴配合
    pub(super) fn solve_concentric(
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

        // 提取轴线信息
        let (axis1_origin, axis1_dir) = match geom1 {
            super::mate_entity::GeometryData::Cylinder {
                axis_origin,
                axis_direction,
                ..
            } => (axis_origin, axis_direction),
            super::mate_entity::GeometryData::Axis { origin, direction } => (origin, direction),
            super::mate_entity::GeometryData::Circle { center, normal, .. } => (center, normal),
            _ => {
                return Err(AssemblyError::InvalidMateEntity(
                    "实体不支持同轴配合".into(),
                ));
            }
        };

        let (axis2_origin, axis2_dir) = match geom2 {
            super::mate_entity::GeometryData::Cylinder {
                axis_origin,
                axis_direction,
                ..
            } => (axis_origin, axis_direction),
            super::mate_entity::GeometryData::Axis { origin, direction } => (origin, direction),
            super::mate_entity::GeometryData::Circle { center, normal, .. } => (center, normal),
            _ => {
                return Err(AssemblyError::InvalidMateEntity(
                    "实体不支持同轴配合".into(),
                ));
            }
        };

        let comp1 = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

        // 计算轴线对齐残差
        let axis1_dir_normalized = axis1_dir.normalize();
        let axis2_dir_normalized = axis2_dir.normalize();

        // 根据对齐方式调整方向
        let target_dir2 = match alignment {
            super::Alignment::Aligned => axis2_dir_normalized,
            super::Alignment::AntiAligned => axis2_dir_normalized * -1.0,
        };

        // 方向残差（1 - dot product）
        let dir_residual = 1.0 - axis1_dir_normalized.dot(target_dir2).abs();

        // 位置残差（轴线之间的距离）
        let delta = axis2_origin - axis1_origin;
        let perpendicular_delta = delta - axis1_dir_normalized * delta.dot(axis1_dir_normalized);
        let pos_residual = perpendicular_delta.length();

        let total_residual = dir_residual + pos_residual;

        // 应用修正
        if total_residual > self.params.tolerance {
            if comp1.is_fixed && !comp2.is_fixed {
                // 移动组件2使其轴线与组件1对齐
                let comp2_mut = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                comp2_mut.transform = comp2_mut
                    .transform
                    .translated(perpendicular_delta * -self.params.relaxation);
            } else if comp2.is_fixed && !comp1.is_fixed {
                // 移动组件1
                let comp1_mut = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                comp1_mut.transform = comp1_mut
                    .transform
                    .translated(perpendicular_delta * self.params.relaxation);
            } else if !comp1.is_fixed && !comp2.is_fixed {
                // 有向配合中第一实体为从动端，避免破坏第二实体所在的上游刚性链。
                let comp1_mut = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                comp1_mut.transform = comp1_mut
                    .transform
                    .translated(perpendicular_delta * self.params.relaxation);
            }
        }

        Ok(total_residual)
    }

    /// 求解距离配合
    pub(super) fn solve_distance(
        &self,
        assembly: &mut Assembly,
        entities: MateEntityPair<'_>,
        distance: f32,
        alignment: super::Alignment,
        flip_dimension: bool,
    ) -> AssemblyResult<f32> {
        let comp1_id = entities.first_component;
        let comp2_id = entities.second_component;
        let entity1 = entities.first_entity;
        let entity2 = entities.second_entity;
        let initial1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let initial2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;
        let angular = if initial1.direction().is_some() && initial2.direction().is_some() {
            self.solve_parallel(assembly, comp1_id, comp2_id, entity1, entity2, alignment)?
        } else {
            0.0
        };
        let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;
        let pos1 = geom1
            .position()
            .ok_or(AssemblyError::InvalidMateEntity("实体1无位置信息".into()))?;
        let pos2 = geom2
            .position()
            .ok_or(AssemblyError::InvalidMateEntity("实体2无位置信息".into()))?;

        let (target, current_direction, current_distance) =
            if let super::mate_entity::GeometryData::Plane { normal, .. } = geom1 {
                let normal = normal.normalize();
                let target = if flip_dimension { -distance } else { distance };
                (target, normal, (pos2 - pos1).dot(normal))
            } else {
                let delta = pos2 - pos1;
                let length = delta.length();
                let direction = if length > 1.0e-9 {
                    delta / length
                } else {
                    XYZ::new(1.0, 0.0, 0.0)
                };
                (distance.abs(), direction, length)
            };
        let signed_error = target - current_distance;
        let residual = signed_error.abs() + angular;

        let comp1 = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

        // 应用修正
        if residual > self.params.tolerance {
            let correction = current_direction * signed_error;

            if comp1.is_fixed && !comp2.is_fixed {
                let comp2_mut = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                comp2_mut.transform = comp2_mut
                    .transform
                    .translated(correction * self.params.relaxation);
            } else if comp2.is_fixed && !comp1.is_fixed {
                let comp1_mut = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                comp1_mut.transform = comp1_mut
                    .transform
                    .translated(correction * -self.params.relaxation);
            } else if !comp1.is_fixed && !comp2.is_fixed {
                // 两个都移动
                let comp1_mut = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                comp1_mut.transform = comp1_mut
                    .transform
                    .translated(correction * -0.5 * self.params.relaxation);

                let comp2_mut = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                comp2_mut.transform = comp2_mut
                    .transform
                    .translated(correction * 0.5 * self.params.relaxation);
            }
        }

        Ok(residual)
    }
}
