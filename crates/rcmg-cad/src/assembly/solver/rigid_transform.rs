//! 单组件刚体变换求解。

use super::*;

impl AssemblySolver {
    /// 收集所有组件的变换
    pub(super) fn collect_transforms(
        &self,
        assembly: &Assembly,
    ) -> BTreeMap<ComponentId, CoordinateSystem> {
        assembly
            .get_all_components()
            .iter()
            .map(|c| (c.id, c.transform))
            .collect()
    }

    /// 求解刚体变换
    ///
    /// 使用雅可比矩阵和阻尼最小二乘法求解装配约束
    pub fn solve_rigid_body_transform(
        &mut self,
        assembly: &mut Assembly,
        target_component: ComponentId,
        target_position: Option<XYZ<f32>>,
        target_orientation: Option<Quat>,
    ) -> AssemblyResult<()> {
        let max_iterations = 100;
        let tolerance = 1e-4;
        let damping = 0.01;

        for iteration in 0..max_iterations {
            // 计算当前误差
            let component = assembly
                .get_component(target_component)
                .ok_or(AssemblyError::ComponentNotFound(target_component))?;

            let current_pos = component.transform.origin;
            // 从坐标系轴向量提取旋转
            let rotation_matrix = Mat3::from_cols(
                component.transform.x_axis,
                component.transform.y_axis,
                component.transform.z_axis,
            );
            let current_rot = Quat::from_mat3(rotation_matrix);

            // 始终构造 6 维误差向量（3 平移 + 3 旋转）
            let mut error = vec![0.0; 6];

            if let Some(target_pos) = target_position {
                error[0] = target_pos.x - current_pos.x;
                error[1] = target_pos.y - current_pos.y;
                error[2] = target_pos.z - current_pos.z;
            }

            if let Some(target_rot) = target_orientation {
                let error_quat = target_rot * current_rot.conjugate();
                let angle = 2.0 * error_quat.w.acos();
                let axis = if angle.abs() > 1e-6 {
                    XYZ::new(error_quat.x, error_quat.y, error_quat.z).normalize()
                } else {
                    XYZ::new(0.0, 0.0, 0.0)
                };
                error[3] = axis.x * angle;
                error[4] = axis.y * angle;
                error[5] = axis.z * angle;
            }

            let error_norm: f32 = error.iter().map(|e| e * e).sum::<f32>().sqrt();
            if error_norm < tolerance {
                return Ok(());
            }

            // 计算雅可比矩阵
            let jacobian =
                self.compute_jacobian_for_component(assembly, target_component, &error)?;

            // 使用阻尼最小二乘法求解
            let delta = self.solve_damped_least_squares(&jacobian, &error, damping)?;

            // 应用增量
            self.apply_transform_delta(assembly, target_component, &delta)?;

            if iteration == max_iterations - 1 {
                return Err(AssemblyError::SolveFailed("刚体变换求解未收敛".to_string()));
            }
        }

        Ok(())
    }

    /// 计算组件的雅可比矩阵
    fn compute_jacobian_for_component(
        &self,
        assembly: &Assembly,
        component_id: ComponentId,
        error: &[f32],
    ) -> AssemblyResult<Vec<Vec<f32>>> {
        let delta = 1e-6;
        let num_constraints = error.len();
        let num_dof = 6;

        let mut jacobian = vec![vec![0.0; num_dof]; num_constraints];

        for dof in 0..num_dof {
            let mut delta_vec = vec![0.0; num_dof];
            delta_vec[dof] = delta;

            // 正向扰动
            let error_plus =
                self.compute_error_with_perturbation(assembly, component_id, &delta_vec)?;

            // 负向扰动
            delta_vec[dof] = -delta;
            let error_minus =
                self.compute_error_with_perturbation(assembly, component_id, &delta_vec)?;

            // 中心差分
            for i in 0..num_constraints {
                jacobian[i][dof] = (error_plus[i] - error_minus[i]) / (2.0 * delta);
            }
        }

        Ok(jacobian)
    }

    /// 计算带扰动的误差
    fn compute_error_with_perturbation(
        &self,
        assembly: &Assembly,
        component_id: ComponentId,
        delta: &[f32],
    ) -> AssemblyResult<Vec<f32>> {
        if delta.len() < 6 {
            return Err(AssemblyError::SolveFailed(
                "delta 需要 6 个元素".to_string(),
            ));
        }

        let component = assembly
            .get_component(component_id)
            .ok_or(AssemblyError::ComponentNotFound(component_id))?;

        let translation = XYZ::new(delta[0], delta[1], delta[2]);
        let rotation_vec = XYZ::new(delta[3], delta[4], delta[5]);
        let angle = (rotation_vec.x * rotation_vec.x
            + rotation_vec.y * rotation_vec.y
            + rotation_vec.z * rotation_vec.z)
            .sqrt();

        let rotation = if angle > 1e-6 {
            let axis = rotation_vec / angle;
            Quat::from_axis_angle(axis, angle)
        } else {
            Quat::identity()
        };

        let mut perturbed_transform = component.transform.translated(translation);
        // 应用旋转到坐标系
        perturbed_transform.x_axis = rotation * perturbed_transform.x_axis;
        perturbed_transform.y_axis = rotation * perturbed_transform.y_axis;
        perturbed_transform.z_axis = rotation * perturbed_transform.z_axis;

        // 返回完整的 6 维误差向量（3 平移 + 3 旋转）
        let error = vec![
            perturbed_transform.origin.x - component.transform.origin.x,
            perturbed_transform.origin.y - component.transform.origin.y,
            perturbed_transform.origin.z - component.transform.origin.z,
            rotation_vec.x,
            rotation_vec.y,
            rotation_vec.z,
        ];

        Ok(error)
    }

    /// 阻尼最小二乘求解
    pub(super) fn solve_damped_least_squares(
        &self,
        jacobian: &[Vec<f32>],
        error: &[f32],
        damping: f32,
    ) -> AssemblyResult<Vec<f32>> {
        let n = if !jacobian.is_empty() {
            jacobian[0].len()
        } else {
            0
        };

        if n == 0 {
            return Ok(vec![]);
        }
        linear_adapter::solve_damped_f32(jacobian, error, damping)
    }

    /// 应用变换增量
    pub(super) fn apply_transform_delta(
        &self,
        assembly: &mut Assembly,
        component_id: ComponentId,
        delta: &[f32],
    ) -> AssemblyResult<()> {
        if delta.len() < 3 {
            return Err(AssemblyError::SolveFailed(
                "delta 至少需要 3 个元素".to_string(),
            ));
        }

        let component = assembly
            .get_component_mut(component_id)
            .ok_or(AssemblyError::ComponentNotFound(component_id))?;

        let translation = XYZ::new(delta[0], delta[1], delta[2]);

        // 如果有旋转分量（delta 长度 >= 6）
        if delta.len() >= 6 {
            let rotation_vec = XYZ::new(delta[3], delta[4], delta[5]);
            let angle = (rotation_vec.x * rotation_vec.x
                + rotation_vec.y * rotation_vec.y
                + rotation_vec.z * rotation_vec.z)
                .sqrt();

            let rotation = if angle > 1e-6 {
                let axis = rotation_vec / angle;
                Quat::from_axis_angle(axis, angle)
            } else {
                Quat::identity()
            };

            component.transform = component.transform.translated(translation);
            // 应用旋转到坐标系
            component.transform.x_axis = rotation * component.transform.x_axis;
            component.transform.y_axis = rotation * component.transform.y_axis;
            component.transform.z_axis = rotation * component.transform.z_axis;
        } else {
            // 只有平移
            component.transform = component.transform.translated(translation);
        }

        Ok(())
    }
}
