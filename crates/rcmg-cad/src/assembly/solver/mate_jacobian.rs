//! 配合约束 Jacobian 构造与数值微分。

use super::*;

/// 配合雅可比矩阵
///
/// 计算配合约束对组件位姿的偏导数
///
/// 雅可比矩阵 J 的每一行对应一个约束方程，每一列对应一个自由度（6 DOF per component）
/// `J[i,j]` = ∂C_i/∂q_j，其中 C_i 是第 i 个约束，q_j 是第 j 个自由度
pub struct MateJacobian {
    /// 雅可比矩阵数据（行优先存储）
    /// 维度: num_constraints × (6 * num_components)
    pub data: Vec<f32>,

    /// 约束数量
    pub num_constraints: usize,

    /// 组件数量
    pub num_components: usize,
}

impl MateJacobian {
    /// 创建新的雅可比矩阵
    pub fn new(num_constraints: usize, num_components: usize) -> Self {
        let size = num_constraints * (6 * num_components);
        Self {
            data: vec![0.0; size],
            num_constraints,
            num_components,
        }
    }

    /// 计算雅可比矩阵
    ///
    /// 使用数值微分方法计算偏导数：
    /// `J[i,j]` ≈ (C(q + ε*e_j) - C(q)) / ε
    pub fn compute(&mut self, assembly: &Assembly, mate: &MateConstraint) -> AssemblyResult<()> {
        // 数值微分步长
        const EPSILON: f32 = 1e-6;

        // 获取配合涉及的组件
        let component_ids: Vec<ComponentId> =
            mate.entities.iter().map(|e| e.component_id()).collect();

        if component_ids.is_empty() {
            return Ok(());
        }

        // 计算基准约束残差
        let base_residual = self.evaluate_constraint_residual(assembly, mate)?;

        // 对每个组件的每个自由度计算偏导数
        for (comp_idx, &comp_id) in component_ids.iter().enumerate() {
            let comp = match assembly.get_component(comp_id) {
                Some(c) => c,
                None => continue,
            };

            let base_transform = comp.transform;

            // 6 个自由度：3 个平移 + 3 个旋转
            for dof in 0..6 {
                // 构造扰动变换（用于文档说明，实际使用数值导数方法）
                let _perturbed_transform = if dof < 3 {
                    // 平移自由度
                    let mut delta = XYZ::new(0.0, 0.0, 0.0);
                    match dof {
                        0 => delta = XYZ::new(EPSILON, 0.0, 0.0),
                        1 => delta = XYZ::new(0.0, EPSILON, 0.0),
                        2 => delta = XYZ::new(0.0, 0.0, EPSILON),
                        _ => {}
                    }
                    base_transform.translated(delta)
                } else {
                    // 旋转自由度
                    let mut axis = XYZ::new(0.0, 0.0, 0.0);
                    match dof {
                        3 => axis = XYZ::new(1.0, 0.0, 0.0),
                        4 => axis = XYZ::new(0.0, 1.0, 0.0),
                        5 => axis = XYZ::new(0.0, 0.0, 1.0),
                        _ => {}
                    }
                    let quat = Quat::from_axis_angle(axis, EPSILON);
                    let mut rotated = base_transform;
                    rotated.x_axis = quat * rotated.x_axis;
                    rotated.y_axis = quat * rotated.y_axis;
                    rotated.z_axis = quat * rotated.z_axis;
                    rotated
                };

                // 临时应用扰动（需要创建临时装配体副本或使用不可变评估）
                // 这里简化处理：直接计算数值导数
                let derivative = self.compute_numerical_derivative(
                    assembly,
                    mate,
                    comp_id,
                    dof,
                    base_residual,
                    EPSILON,
                )?;

                // 存储到雅可比矩阵
                let col_idx = comp_idx * 6 + dof;
                if col_idx < self.num_components * 6 {
                    self.data[col_idx] = derivative;
                }
            }
        }

        // 恢复原始变换（如果修改了 assembly）
        // 注意：上面的实现使用不可变评估，不需要恢复

        Ok(())
    }

    /// 评估约束残差
    fn evaluate_constraint_residual(
        &self,
        assembly: &Assembly,
        mate: &MateConstraint,
    ) -> AssemblyResult<f32> {
        // 根据配合类型计算残差
        match &mate.mate_type {
            MateType::Standard(standard_mate) => {
                self.evaluate_standard_mate_residual(assembly, mate, standard_mate)
            }
            MateType::Advanced(_) => {
                // 高级配合残差计算
                Ok(0.0)
            }
            MateType::Mechanical(_) => {
                // 机械配合残差计算
                Ok(0.0)
            }
        }
    }

    /// 评估标准配合残差
    fn evaluate_standard_mate_residual(
        &self,
        assembly: &Assembly,
        mate: &MateConstraint,
        standard_mate: &StandardMate,
    ) -> AssemblyResult<f32> {
        evaluate_standard_residual(assembly, mate, standard_mate, None)
    }

    /// 计算数值导数
    ///
    /// 使用中心差分法计算偏导数：
    /// f'(x) ≈ (f(x + ε) - f(x - ε)) / (2ε)
    fn compute_numerical_derivative(
        &self,
        assembly: &Assembly,
        mate: &MateConstraint,
        comp_id: ComponentId,
        dof: usize,
        _base_residual: f32,
        epsilon: f32,
    ) -> AssemblyResult<f32> {
        // 获取组件
        let comp = assembly
            .get_component(comp_id)
            .ok_or(AssemblyError::ComponentNotFound(comp_id))?;

        let base_transform = comp.transform;

        // 构造正向扰动变换
        let forward_transform = self.apply_perturbation(base_transform, dof, epsilon);

        // 构造反向扰动变换
        let backward_transform = self.apply_perturbation(base_transform, dof, -epsilon);

        // 计算正向扰动残差
        let forward_residual =
            self.evaluate_residual_with_transform(assembly, mate, comp_id, forward_transform)?;

        // 计算反向扰动残差
        let backward_residual =
            self.evaluate_residual_with_transform(assembly, mate, comp_id, backward_transform)?;

        // 中心差分
        let derivative = (forward_residual - backward_residual) / (2.0 * epsilon);

        Ok(derivative)
    }

    /// 应用扰动到变换
    fn apply_perturbation(
        &self,
        transform: CoordinateSystem,
        dof: usize,
        delta: f32,
    ) -> CoordinateSystem {
        if dof < 3 {
            // 平移自由度
            let mut translation = XYZ::new(0.0, 0.0, 0.0);
            match dof {
                0 => translation = XYZ::new(delta, 0.0, 0.0),
                1 => translation = XYZ::new(0.0, delta, 0.0),
                2 => translation = XYZ::new(0.0, 0.0, delta),
                _ => {}
            }
            transform.translated(translation)
        } else {
            // 旋转自由度
            let axis = match dof {
                3 => XYZ::new(1.0, 0.0, 0.0),
                4 => XYZ::new(0.0, 1.0, 0.0),
                5 => XYZ::new(0.0, 0.0, 1.0),
                _ => XYZ::new(0.0, 0.0, 1.0),
            };

            let quat = Quat::from_axis_angle(axis, delta);
            let mut rotated = transform;
            rotated.x_axis = quat * rotated.x_axis;
            rotated.y_axis = quat * rotated.y_axis;
            rotated.z_axis = quat * rotated.z_axis;
            rotated
        }
    }

    /// 使用指定变换评估残差
    fn evaluate_residual_with_transform(
        &self,
        assembly: &Assembly,
        mate: &MateConstraint,
        comp_id: ComponentId,
        perturbed_transform: CoordinateSystem,
    ) -> AssemblyResult<f32> {
        // 创建临时装配体副本（仅复制必要的组件信息）
        // 为了避免完整克隆，我们直接计算扰动后的几何位置

        if mate.entities.len() < 2 {
            return Ok(0.0);
        }

        match &mate.mate_type {
            MateType::Standard(standard_mate) => evaluate_standard_residual(
                assembly,
                mate,
                standard_mate,
                Some((comp_id, perturbed_transform)),
            ),
            MateType::Advanced(_) => {
                // 高级配合的数值微分计算（简化实现）
                // 实际残差由 AssemblySolver::compute_advanced_mate_residual 计算
                Ok(0.0)
            }
            MateType::Mechanical(_) => {
                // 机械配合的数值微分计算（简化实现）
                // 实际残差由 AssemblySolver::compute_mechanical_mate_residual 计算
                Ok(0.0)
            }
        }
    }

    /// 获取雅可比矩阵元素
    pub fn get(&self, row: usize, col: usize) -> f32 {
        if row < self.num_constraints && col < self.num_components * 6 {
            self.data[row * (self.num_components * 6) + col]
        } else {
            0.0
        }
    }

    /// 设置雅可比矩阵元素
    pub fn set(&mut self, row: usize, col: usize, value: f32) {
        if row < self.num_constraints && col < self.num_components * 6 {
            self.data[row * (self.num_components * 6) + col] = value;
        }
    }
}

impl Default for MateJacobian {
    fn default() -> Self {
        Self::new(0, 0)
    }
}
