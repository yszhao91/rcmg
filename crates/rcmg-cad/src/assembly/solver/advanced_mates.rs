//! 高级配合求解。

use super::*;

impl AssemblySolver {
    /// 求解高级配合
    pub(super) fn solve_advanced_mate(
        &self,
        assembly: &mut Assembly,
        mate: &MateConstraint,
        advanced_mate: &AdvancedMate,
    ) -> AssemblyResult<f32> {
        if mate.entities.len() < 2 {
            return Ok(0.0);
        }

        let comp1_id = mate.entities[0].component_id();
        let comp2_id = mate.entities[1].component_id();
        let entity1 = &mate.entities[0];
        let entity2 = &mate.entities[1];

        match advanced_mate {
            AdvancedMate::Path { distance, pitch: _ } => {
                // 路径配合：组件沿路径移动
                // distance: 当前沿路径的距离
                // pitch: 路径参数化步长
                let point_geometry = self.get_entity_geometry(assembly, comp1_id, entity1)?;
                let path_geometry = self.get_entity_geometry(assembly, comp2_id, entity2)?;

                let point_position = self.extract_position(point_geometry)?;
                let (path_start, path_dir) = self.extract_axis_geometry(path_geometry)?;

                // 计算组件应该在路径上的位置
                let target_pos = path_start + path_dir * (*distance);
                let position_delta = target_pos - point_position;
                let residual = position_delta.length();

                let point_component = assembly
                    .get_component(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;

                if residual > self.params.tolerance && !point_component.is_fixed {
                    let correction = position_delta * self.params.relaxation;
                    let point_component = assembly
                        .get_component_mut(comp1_id)
                        .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                    point_component.transform = point_component.transform.translated(correction);
                }

                Ok(residual)
            }
            AdvancedMate::Symmetric => {
                // 对称配合：两个组件关于平面对称
                let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
                let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

                let (pos1, _) = self.extract_axis_geometry(geom1)?;
                let (pos2, _) = self.extract_axis_geometry(geom2)?;

                // 对称平面法向量（假设为 XY 平面）
                let plane_normal = XYZ::new(0.0, 0.0, 1.0);
                let plane_origin = (pos1 + pos2) * 0.5;

                // 计算 pos2 关于平面的镜像位置
                let to_pos2 = pos2 - plane_origin;
                let distance_to_plane = to_pos2.dot(plane_normal);
                let mirrored_pos2 = pos2 - plane_normal * (2.0 * distance_to_plane);

                let position_delta = pos1 - mirrored_pos2;
                let residual = position_delta.length();

                let comp2 = assembly
                    .get_component(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

                if residual > self.params.tolerance && !comp2.is_fixed {
                    let correction = position_delta * self.params.relaxation;
                    let comp2_mut = assembly
                        .get_component_mut(comp2_id)
                        .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                    comp2_mut.transform = comp2_mut.transform.translated(correction);
                }

                Ok(residual)
            }
            AdvancedMate::Width { centering } => {
                // 宽度配合：组件在两个面之间居中
                // centering: 是否强制居中对齐
                let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
                let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

                let (face1_pos, face1_normal) = self.extract_axis_geometry(geom1)?;
                let (face2_pos, _) = self.extract_axis_geometry(geom2)?;

                // 计算中心位置
                let center_pos = (face1_pos + face2_pos) * 0.5;

                // 获取组件当前位置
                let comp2 = assembly
                    .get_component(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                let comp_pos = comp2.transform.origin;

                let position_delta = center_pos - comp_pos;
                let residual = if *centering {
                    // 强制居中：完全对齐到中心
                    position_delta.length()
                } else {
                    // 非强制居中：仅约束在宽度范围内
                    let distance_to_center = position_delta.dot(face1_normal).abs();
                    let width = (face2_pos - face1_pos).length();
                    (distance_to_center - width * 0.5).max(0.0)
                };

                if residual > self.params.tolerance && !comp2.is_fixed {
                    let correction = if *centering {
                        position_delta * self.params.relaxation
                    } else {
                        face1_normal * (residual * self.params.relaxation)
                    };
                    let comp2_mut = assembly
                        .get_component_mut(comp2_id)
                        .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                    comp2_mut.transform = comp2_mut.transform.translated(correction);
                }

                Ok(residual)
            }
            AdvancedMate::LinearCoupler { ratio } => {
                // 线性耦合配合：两个组件的平移按比例耦合
                let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
                let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

                let (pos1, dir1) = self.extract_axis_geometry(geom1)?;
                let (pos2, dir2) = self.extract_axis_geometry(geom2)?;

                // 计算组件1的位移
                let displacement1 = pos1.dot(dir1);
                // 组件2应该有的位移
                let target_displacement2 = displacement1 * ratio;
                let current_displacement2 = pos2.dot(dir2);

                let residual = (target_displacement2 - current_displacement2).abs();

                let comp2 = assembly
                    .get_component(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

                if residual > self.params.tolerance && !comp2.is_fixed {
                    let correction = dir2
                        * ((target_displacement2 - current_displacement2) * self.params.relaxation);
                    let comp2_mut = assembly
                        .get_component_mut(comp2_id)
                        .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                    comp2_mut.transform = comp2_mut.transform.translated(correction);
                }

                Ok(residual)
            }
            AdvancedMate::Limit {
                limit_type,
                minimum,
                maximum,
            } => {
                // 限制配合：约束组件在指定范围内移动
                let _ = limit_type; // 限制类型（距离/角度）
                let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
                let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

                let (pos1, _) = self.extract_axis_geometry(geom1)?;
                let (pos2, _) = self.extract_axis_geometry(geom2)?;

                let distance = (pos2 - pos1).length();
                let residual = if distance < *minimum {
                    minimum - distance
                } else if distance > *maximum {
                    distance - maximum
                } else {
                    0.0
                };

                let comp2 = assembly
                    .get_component(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

                if residual > self.params.tolerance && !comp2.is_fixed {
                    let direction = (pos2 - pos1).normalize();
                    let correction = if distance < *minimum {
                        direction * (residual * self.params.relaxation)
                    } else {
                        direction * (-residual * self.params.relaxation)
                    };
                    let comp2_mut = assembly
                        .get_component_mut(comp2_id)
                        .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                    comp2_mut.transform = comp2_mut.transform.translated(correction);
                }

                Ok(residual)
            }
            AdvancedMate::ProfileCenter => {
                // 轮廓中心配合：组件中心对齐到轮廓中心
                let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
                let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

                let (profile_center, _) = self.extract_axis_geometry(geom1)?;
                let (comp_pos, _) = self.extract_axis_geometry(geom2)?;

                let position_delta = profile_center - comp_pos;
                let residual = position_delta.length();

                let comp2 = assembly
                    .get_component(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

                if residual > self.params.tolerance && !comp2.is_fixed {
                    let correction = position_delta * self.params.relaxation;
                    let comp2_mut = assembly
                        .get_component_mut(comp2_id)
                        .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                    comp2_mut.transform = comp2_mut.transform.translated(correction);
                }

                Ok(residual)
            }
            AdvancedMate::BeltChain { belt_length } => {
                // 皮带/链条配合：两个轮子通过皮带连接
                let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
                let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

                let (wheel1_pos, _) = self.extract_axis_geometry(geom1)?;
                let (wheel2_pos, _) = self.extract_axis_geometry(geom2)?;

                let current_distance = (wheel2_pos - wheel1_pos).length();
                let residual = (current_distance - belt_length).abs();

                let comp2 = assembly
                    .get_component(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

                if residual > self.params.tolerance && !comp2.is_fixed {
                    let direction = (wheel2_pos - wheel1_pos).normalize();
                    let correction = if current_distance < *belt_length {
                        direction * (residual * self.params.relaxation)
                    } else {
                        direction * (-residual * self.params.relaxation)
                    };
                    let comp2_mut = assembly
                        .get_component_mut(comp2_id)
                        .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                    comp2_mut.transform = comp2_mut.transform.translated(correction);
                }

                Ok(residual)
            }
            AdvancedMate::CamFollower => {
                // 凸轮从动件配合：从动件跟随凸轮轮廓
                let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
                let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

                let (cam_pos, cam_normal) = self.extract_axis_geometry(geom1)?;
                let (follower_pos, _) = self.extract_axis_geometry(geom2)?;

                // 计算从动件应该在凸轮表面上的位置
                let to_follower = follower_pos - cam_pos;
                let distance_to_surface = to_follower.dot(cam_normal);

                let residual = distance_to_surface.abs();

                let comp2 = assembly
                    .get_component(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

                if residual > self.params.tolerance && !comp2.is_fixed {
                    let correction = cam_normal * (-distance_to_surface * self.params.relaxation);
                    let comp2_mut = assembly
                        .get_component_mut(comp2_id)
                        .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                    comp2_mut.transform = comp2_mut.transform.translated(correction);
                }

                Ok(residual)
            }
        }
    }
}
