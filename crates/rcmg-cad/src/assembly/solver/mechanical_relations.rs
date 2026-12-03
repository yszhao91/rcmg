//! 机械传动配合与几何提取。

use super::*;

impl AssemblySolver {
    /// 从 GeometryData 提取位置和方向
    pub(super) fn solve_gear(
        &self,
        assembly: &mut Assembly,
        mate: &MateConstraint,
        entities: MateEntityPair<'_>,
        ratio: f32,
        reverse: bool,
    ) -> AssemblyResult<f32> {
        let comp1_id = entities.first_component;
        let comp2_id = entities.second_component;
        let entity1 = entities.first_entity;
        let entity2 = entities.second_entity;
        if !ratio.is_finite() || ratio.abs() <= 1.0e-7 {
            return Err(AssemblyError::InvalidMateEntity(
                "齿轮传动比必须为有限非零数值".into(),
            ));
        }
        // 获取两个齿轮的轴线
        let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

        let (_, axis1_dir) = self.extract_axis_geometry(geom1)?;
        let (_, axis2_dir) = self.extract_axis_geometry(geom2)?;
        let direction_residual = 1.0 - axis1_dir.dot(axis2_dir).abs().clamp(0.0, 1.0);

        // 外啮合/内啮合只改变角速度符号，不改变轴线几何方向。
        // 中心距由轴承座、轴配合或显式距离配合约束，齿轮传动关系不得
        // 错误地把两条平行轴拉到同一位置。
        let first = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
        let second = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
        let frames = [first.transform, second.transform];
        let current = evaluate_mate_scalar_relation(&mate.mate_type, &frames)
            .map_err(|error| AssemblyError::InvalidMateEntity(error.to_string()))?
            .ok_or_else(|| AssemblyError::InvalidMateEntity("齿轮配合缺少相位关系".into()))?;
        let reference = assembly
            .get_mate_reference_state(mate.id)
            .and_then(|state| state.scalar_offset)
            .unwrap_or(0.0);
        let phase_residual = wrap_angle(current - reference);
        let first_fixed = first.is_fixed;
        let second_fixed = second.is_fixed;
        let first_transform = first.transform;
        let second_transform = second.transform;

        if phase_residual.abs() > self.params.tolerance {
            if !second_fixed {
                let rotation =
                    Quat::from_axis_angle(axis2_dir, -phase_residual * self.params.relaxation);
                assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?
                    .transform = self.apply_rotation(&second_transform, rotation);
            } else if !first_fixed {
                let sign = if reverse { -1.0 } else { 1.0 };
                let rotation = Quat::from_axis_angle(
                    axis1_dir,
                    phase_residual * self.params.relaxation / (sign * ratio),
                );
                assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?
                    .transform = self.apply_rotation(&first_transform, rotation);
            }
        }

        Ok(direction_residual.max(phase_residual.abs()))
    }

    /// 求解凸轮配合
    pub(super) fn solve_cam(
        &self,
        assembly: &mut Assembly,
        comp1_id: ComponentId,
        comp2_id: ComponentId,
        entity1: &MateEntity,
        entity2: &MateEntity,
        _cam_type: &super::CamType,
    ) -> AssemblyResult<f32> {
        // 凸轮配合：从动件跟随凸轮轮廓运动
        // 简化实现：保持接触约束

        let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

        let (cam_axis_origin, cam_axis, cam_radius) =
            self.extract_rotational_profile_geometry(geom1)?;
        let follower_pos = self.extract_position(geom2)?;

        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
        let comp2_is_fixed = comp2.is_fixed;
        let comp2_x_axis = comp2.transform.x_axis;
        let comp2_y_axis = comp2.transform.y_axis;

        // 旋转轮廓接触残差是从动点到轴线的径向距离与轮廓半径之差。
        let to_follower = follower_pos - cam_axis_origin;
        let radial = to_follower - cam_axis * to_follower.dot(cam_axis);
        let radial_length = radial.length();
        let distance = radial_length - cam_radius;
        let residual = distance.abs();

        if residual > self.params.tolerance && !comp2_is_fixed {
            let mut radial_direction = if radial_length > 1.0e-7 {
                radial / radial_length
            } else {
                comp2_x_axis - cam_axis * comp2_x_axis.dot(cam_axis)
            };
            if radial_direction.length() <= 1.0e-7 {
                radial_direction = comp2_y_axis - cam_axis * comp2_y_axis.dot(cam_axis);
            }
            if radial_direction.length() <= 1.0e-7 {
                return Err(AssemblyError::InvalidMateEntity(
                    "凸轮从动点位于轴线上且无法建立稳定径向方向".into(),
                ));
            }
            let correction = radial_direction.normalize() * (-distance * self.params.relaxation);
            let comp2_mut = assembly
                .get_component_mut(comp2_id)
                .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
            comp2_mut.transform = comp2_mut.transform.translated(correction);
        }

        Ok(residual)
    }

    /// 求解铰链配合
    pub(super) fn solve_hinge(
        &self,
        assembly: &mut Assembly,
        entities: MateEntityPair<'_>,
        axis_entity: &MateEntity,
        angle_limits: Option<(f32, f32)>,
    ) -> AssemblyResult<f32> {
        let comp1_id = entities.first_component;
        let comp2_id = entities.second_component;
        // 铰链配合：两个组件绕共同轴线旋转
        // 约束：轴线重合，允许绕轴旋转
        // axis_entity 是铰链的旋转轴

        let axis_geom = self.get_entity_geometry(assembly, comp1_id, axis_entity)?;
        let (axis_pos, axis_dir) = self.extract_axis_geometry(axis_geom)?;

        // 提取需要的值，避免借用冲突
        let comp2_is_fixed = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?
            .is_fixed;
        let comp2_transform = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?
            .transform;

        // 1. 将 comp2 约束到铰链轴上
        // 简化实现：将 comp2 的原点投影到轴线上
        let comp2_origin = comp2_transform.origin;
        let to_point = comp2_origin - axis_pos;
        let projection_length = to_point.dot(axis_dir);
        let projected_point = axis_pos + axis_dir * projection_length;

        let position_delta = projected_point - comp2_origin;
        let position_residual = position_delta.length();

        if position_residual > self.params.tolerance && !comp2_is_fixed {
            let correction = position_delta * self.params.relaxation;
            let comp2_mut = assembly
                .get_component_mut(comp2_id)
                .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
            comp2_mut.transform.origin += correction;
        }

        // 2. 检查角度限制（如果有）
        let mut angle_limit_residual = 0.0;
        if let Some((min_angle, max_angle)) = angle_limits {
            // 计算当前旋转角度（简化：使用 x 轴投影）
            let comp1_transform = assembly
                .get_component(comp1_id)
                .ok_or(AssemblyError::ComponentNotFound(comp1_id))?
                .transform;
            let comp2_transform = assembly
                .get_component(comp2_id)
                .ok_or(AssemblyError::ComponentNotFound(comp2_id))?
                .transform;

            let ref_vec1 = comp1_transform.x_axis;
            let ref_vec2 = comp2_transform.x_axis;

            // 投影到垂直于轴线的平面
            let proj1 = ref_vec1 - axis_dir * ref_vec1.dot(axis_dir);
            let proj2 = ref_vec2 - axis_dir * ref_vec2.dot(axis_dir);

            let current_angle = proj1.normalize().dot(proj2.normalize()).acos();

            if current_angle < min_angle {
                angle_limit_residual = min_angle - current_angle;
            } else if current_angle > max_angle {
                angle_limit_residual = current_angle - max_angle;
            }
        }

        Ok(position_residual.max(angle_limit_residual))
    }

    /// 求解滑块配合
    pub(super) fn solve_slider(
        &self,
        assembly: &mut Assembly,
        entities: MateEntityPair<'_>,
        track_entity: &MateEntity,
        distance_limits: Option<(f32, f32)>,
    ) -> AssemblyResult<f32> {
        let comp1_id = entities.first_component;
        let comp2_id = entities.second_component;
        // 滑块配合：一个组件沿轨道直线运动
        // 约束：方向对齐，允许沿轨道平移

        let track_geom = self.get_entity_geometry(assembly, comp1_id, track_entity)?;
        let (track_pos, track_dir) = self.extract_axis_geometry(track_geom)?;

        // 提取需要的值，避免借用冲突
        let comp2_is_fixed = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?
            .is_fixed;
        let comp2_transform = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?
            .transform;
        let comp2_origin = comp2_transform.origin;

        // 1. 将 comp2 约束到轨道上（垂直于轨道的距离为零）
        let to_slider = comp2_origin - track_pos;
        let along_track = to_slider.dot(track_dir);
        let perpendicular = to_slider - track_dir * along_track;
        let perpendicular_residual = perpendicular.length();

        if perpendicular_residual > self.params.tolerance && !comp2_is_fixed {
            let correction = perpendicular * self.params.relaxation;
            let comp2_mut = assembly
                .get_component_mut(comp2_id)
                .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
            comp2_mut.transform.origin -= correction;
        }

        // 2. 检查距离限制（如果有）
        let mut distance_limit_residual = 0.0;
        if let Some((min_dist, max_dist)) = distance_limits {
            if along_track < min_dist {
                distance_limit_residual = min_dist - along_track;
            } else if along_track > max_dist {
                distance_limit_residual = along_track - max_dist;
            }
        }

        Ok(perpendicular_residual.max(distance_limit_residual))
    }

    /// 求解螺旋配合
    pub(super) fn solve_screw(
        &self,
        assembly: &mut Assembly,
        entities: MateEntityPair<'_>,
        pitch: f32,
        right_handed: bool,
    ) -> AssemblyResult<f32> {
        let comp1_id = entities.first_component;
        let comp2_id = entities.second_component;
        let entity1 = entities.first_entity;
        let entity2 = entities.second_entity;
        // 螺旋配合：旋转和平移耦合
        // 约束：沿轴线的平移 = 旋转角度 * 螺距 / (2π)

        let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

        let (axis1_pos, axis1_dir) = self.extract_axis_geometry(geom1)?;
        let (axis2_pos, _) = self.extract_axis_geometry(geom2)?;

        let comp1 = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

        // 计算沿轴线的距离
        let to_comp2 = axis2_pos - axis1_pos;
        let axial_distance = to_comp2.dot(axis1_dir);

        // 计算旋转角度（简化：使用参考向量）
        let ref_vec1 = comp1.transform.x_axis;
        let ref_vec2 = comp2.transform.x_axis;

        // 投影到垂直于轴线的平面
        let proj1 = ref_vec1 - axis1_dir * ref_vec1.dot(axis1_dir);
        let proj2 = ref_vec2 - axis1_dir * ref_vec2.dot(axis1_dir);

        let rotation_angle = proj1.normalize().dot(proj2.normalize()).acos();

        // 计算期望的轴向距离
        let expected_distance = rotation_angle * pitch / (2.0 * std::f32::consts::PI);
        let expected_distance = if right_handed {
            expected_distance
        } else {
            -expected_distance
        };

        // 计算残差
        let residual = (axial_distance - expected_distance).abs();

        // 如果残差过大，调整位置
        if residual > self.params.tolerance && !comp2.is_fixed {
            let correction_distance = (expected_distance - axial_distance) * self.params.relaxation;
            let correction = axis1_dir * correction_distance;
            let comp2_mut = assembly
                .get_component_mut(comp2_id)
                .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
            comp2_mut.transform = comp2_mut.transform.translated(correction);
        }

        Ok(residual)
    }

    /// 求解万向节配合
    pub(super) fn solve_universal_joint(
        &self,
        assembly: &mut Assembly,
        comp1_id: ComponentId,
        comp2_id: ComponentId,
        entity1: &MateEntity,
        entity2: &MateEntity,
    ) -> AssemblyResult<f32> {
        // 万向节配合：两个轴可以相对旋转，但中心点固定
        // 约束：中心点重合，允许轴线方向变化

        let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

        let (axis1_pos, _) = self.extract_axis_geometry(geom1)?;
        let (axis2_pos, _) = self.extract_axis_geometry(geom2)?;

        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

        // 中心点重合约束
        let position_delta = axis1_pos - axis2_pos;
        let residual = position_delta.length();

        if residual > self.params.tolerance && !comp2.is_fixed {
            let correction = position_delta * self.params.relaxation;
            let comp2_mut = assembly
                .get_component_mut(comp2_id)
                .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
            comp2_mut.transform = comp2_mut.transform.translated(correction);
        }

        Ok(residual)
    }

    /// 求解齿轮齿条配合
    pub(super) fn solve_rack_pinion(
        &self,
        assembly: &mut Assembly,
        entities: MateEntityPair<'_>,
        ratio: f32,
        reverse: bool,
    ) -> AssemblyResult<f32> {
        let comp1_id = entities.first_component;
        let comp2_id = entities.second_component;
        let entity1 = entities.first_entity;
        let entity2 = entities.second_entity;
        // 齿轮齿条配合：齿轮旋转角度 θ 对应齿条线性位移 d = r * θ
        // 其中 r 是齿轮节圆半径，ratio = r
        // 约束：齿轮轴线垂直于齿条运动方向，接触点速度匹配

        let geom1 = self.get_entity_geometry(assembly, comp1_id, entity1)?;
        let geom2 = self.get_entity_geometry(assembly, comp2_id, entity2)?;

        let (pinion_pos, pinion_axis) = self.extract_axis_geometry(geom1)?;
        let (rack_pos, rack_dir) = self.extract_axis_geometry(geom2)?;

        let comp1 = assembly
            .get_component(comp1_id)
            .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
        let comp2 = assembly
            .get_component(comp2_id)
            .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;

        let comp1_is_fixed = comp1.is_fixed;
        let comp2_is_fixed = comp2.is_fixed;

        // 约束1：齿轮轴线垂直于齿条方向
        let perpendicular_error = pinion_axis.dot(rack_dir).abs();

        // 约束2：齿轮中心到齿条的距离应等于节圆半径
        let to_rack = rack_pos - pinion_pos;
        let distance_to_rack = to_rack.dot(pinion_axis.cross(rack_dir).normalize());
        let distance_error = (distance_to_rack - ratio).abs();

        let residual = perpendicular_error + distance_error;

        if residual > self.params.tolerance {
            // 调整齿条位置以匹配齿轮
            if !comp2_is_fixed {
                let direction_sign = if reverse { -1.0 } else { 1.0 };
                let normal = pinion_axis.cross(rack_dir).normalize() * direction_sign;
                let target_rack_pos = pinion_pos + normal * ratio;
                let correction = (target_rack_pos - rack_pos) * self.params.relaxation;

                let comp2_mut = assembly
                    .get_component_mut(comp2_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp2_id))?;
                comp2_mut.transform = comp2_mut.transform.translated(correction);
            } else if !comp1_is_fixed {
                // 如果齿条固定，调整齿轮
                let direction_sign = if reverse { -1.0 } else { 1.0 };
                let normal = pinion_axis.cross(rack_dir).normalize() * direction_sign;
                let target_pinion_pos = rack_pos - normal * ratio;
                let correction = (target_pinion_pos - pinion_pos) * self.params.relaxation;

                let comp1_mut = assembly
                    .get_component_mut(comp1_id)
                    .ok_or(AssemblyError::ComponentNotFound(comp1_id))?;
                comp1_mut.transform = comp1_mut.transform.translated(correction);
            }
        }

        Ok(residual)
    }
}

fn wrap_angle(value: f32) -> f32 {
    let tau = 2.0 * core::f32::consts::PI;
    (value + core::f32::consts::PI).rem_euclid(tau) - core::f32::consts::PI
}
