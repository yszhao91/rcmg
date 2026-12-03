//! 多体 Jacobian、扰动评估与状态提交。

use super::*;

impl AssemblySolver {
    /// 构建全局雅可比矩阵
    pub(super) fn build_global_jacobian(
        &self,
        assembly: &Assembly,
        mates: &[MateConstraint],
        movable_components: &[ComponentId],
    ) -> AssemblyResult<Vec<Vec<f32>>> {
        let num_constraints = self.compute_all_residuals(assembly, mates)?.len();
        let num_dof = movable_components.len() * 6;
        let delta = 1e-6;

        let mut jacobian = vec![vec![0.0; num_dof]; num_constraints];

        // 为每个可动组件的每个自由度计算偏导数
        for (comp_idx, &comp_id) in movable_components.iter().enumerate() {
            for dof in 0..6 {
                // 构造扰动向量
                let mut delta_vec = vec![0.0; 6];
                delta_vec[dof] = delta;

                // 计算正向扰动的残差
                let residuals_plus =
                    self.compute_residuals_with_perturbation(assembly, mates, comp_id, &delta_vec)?;

                // 计算负向扰动的残差
                delta_vec[dof] = -delta;
                let residuals_minus =
                    self.compute_residuals_with_perturbation(assembly, mates, comp_id, &delta_vec)?;

                // 中心差分
                let col_idx = comp_idx * 6 + dof;
                for row in 0..num_constraints {
                    jacobian[row][col_idx] =
                        (residuals_plus[row] - residuals_minus[row]) / (2.0 * delta);
                }
            }
        }

        Ok(jacobian)
    }

    /// 计算带扰动的所有残差
    fn compute_residuals_with_perturbation(
        &self,
        assembly: &Assembly,
        mates: &[MateConstraint],
        perturbed_comp_id: ComponentId,
        delta: &[f32],
    ) -> AssemblyResult<Vec<f32>> {
        let mut residuals = Vec::new();

        // 获取扰动组件的原始变换
        let component = assembly
            .get_component(perturbed_comp_id)
            .ok_or(AssemblyError::ComponentNotFound(perturbed_comp_id))?;

        let base_transform = component.transform;

        // 应用扰动
        let translation = XYZ::new(delta[0], delta[1], delta[2]);
        let rotation_vec = XYZ::new(delta[3], delta[4], delta[5]);
        let angle = (rotation_vec.x * rotation_vec.x
            + rotation_vec.y * rotation_vec.y
            + rotation_vec.z * rotation_vec.z)
            .sqrt();

        let rotation = if angle > f32::EPSILON {
            let axis = rotation_vec / angle;
            Quat::from_axis_angle(axis, angle)
        } else {
            Quat::identity()
        };

        let mut perturbed_transform = base_transform.translated(translation);
        // 应用旋转到坐标系
        perturbed_transform.x_axis = rotation * perturbed_transform.x_axis;
        perturbed_transform.y_axis = rotation * perturbed_transform.y_axis;
        perturbed_transform.z_axis = rotation * perturbed_transform.z_axis;

        // 计算每个配合的残差
        for mate in mates {
            let values = self.compute_mate_residual_with_transform(
                assembly,
                mate,
                perturbed_comp_id,
                perturbed_transform,
            )?;
            residuals.extend(values);
        }

        Ok(residuals)
    }

    /// 使用指定变换计算配合残差
    fn compute_mate_residual_with_transform(
        &self,
        assembly: &Assembly,
        mate: &MateConstraint,
        perturbed_comp_id: ComponentId,
        perturbed_transform: CoordinateSystem,
    ) -> AssemblyResult<Vec<f32>> {
        if mate.entities.len() < 2 {
            return Ok(Vec::new());
        }

        evaluate_mate_residual_block(
            assembly,
            mate,
            Some((perturbed_comp_id, perturbed_transform)),
        )
    }

    /// 应用多体增量
    pub(super) fn apply_multibody_delta(
        &self,
        assembly: &mut Assembly,
        movable_components: &[ComponentId],
        delta: &[f32],
    ) -> AssemblyResult<()> {
        for (i, &comp_id) in movable_components.iter().enumerate() {
            let base_idx = i * 6;
            if base_idx + 6 > delta.len() {
                continue;
            }

            let component_delta = &delta[base_idx..base_idx + 6];
            self.apply_transform_delta(assembly, comp_id, component_delta)?;
        }

        Ok(())
    }

    /// 更新组件状态
    pub(super) fn update_component_states(
        &self,
        assembly: &mut Assembly,
        result: &SolverResult,
    ) -> Result<(), AssemblyError> {
        // 收集组件ID以避免借用冲突
        let component_ids: Vec<ComponentId> = assembly
            .get_all_components()
            .into_iter()
            .filter(|component| !assembly.is_component_effectively_suppressed(component.id))
            .map(|component| component.id)
            .collect();

        for component_id in component_ids {
            let comp_mut = assembly
                .get_component_mut(component_id)
                .ok_or(AssemblyError::ComponentNotFound(component_id))?;

            if result.converged {
                comp_mut.state = super::ComponentState::Resolved;
            } else {
                comp_mut.state = super::ComponentState::SolveFailed;
            }
        }
        Ok(())
    }
}
