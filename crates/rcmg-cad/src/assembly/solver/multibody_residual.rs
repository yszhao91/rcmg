//! 多体增量求解与统一配合残差组装。

use super::*;

impl AssemblySolver {
    /// 同时求解所有可动组件的位姿。
    pub fn solve_multibody_system(&self, assembly: &mut Assembly) -> AssemblyResult<SolverResult> {
        self.solve_multibody_system_with_policy(assembly, 0.1, 10.0, 0.5)
    }

    /// 使用显式 LM 阻尼策略运行统一多体引擎。
    pub(super) fn solve_multibody_system_with_policy(
        &self,
        assembly: &mut Assembly,
        initial_damping: f32,
        damping_increase: f32,
        damping_decrease: f32,
    ) -> AssemblyResult<SolverResult> {
        let max_iterations = self.params.max_iterations.max(1);
        let mut damping = initial_damping.max(1.0e-9);
        let damping_increase = damping_increase.max(1.0);
        let damping_decrease = damping_decrease.clamp(1.0e-6, 1.0);
        let movable_components = assembly
            .get_all_components()
            .iter()
            .filter(|component| assembly.component_participates_in_active_solve(component.id))
            .map(|component| component.id)
            .collect::<Vec<_>>();

        if movable_components.is_empty() {
            return self.completed_multibody_result(assembly, 0, 0.0);
        }

        let mates = assembly
            .get_all_mates()
            .iter()
            .filter(|mate| assembly.is_mate_effectively_enabled(mate.id))
            .map(|mate| (*mate).clone())
            .collect::<Vec<_>>();
        if mates.is_empty() {
            return self.completed_multibody_result(assembly, 0, 0.0);
        }

        for iteration in 0..max_iterations {
            let residuals = self.compute_all_residuals(assembly, &mates)?;
            let max_residual = maximum_residual(&residuals);
            if max_residual <= self.tolerance_report(assembly)?.effective {
                return self.completed_multibody_result(assembly, iteration, max_residual);
            }

            let jacobian = self.build_global_jacobian(assembly, &mates, &movable_components)?;
            let right_hand_side = residuals.iter().map(|value| -*value).collect::<Vec<_>>();
            let delta =
                self.solve_damped_least_squares(&jacobian, &right_hand_side, damping.sqrt())?;
            let previous = movable_components
                .iter()
                .map(|component_id| {
                    let transform = assembly
                        .get_component(*component_id)
                        .ok_or(AssemblyError::ComponentNotFound(*component_id))?
                        .transform;
                    Ok((*component_id, transform))
                })
                .collect::<AssemblyResult<Vec<_>>>()?;

            self.apply_multibody_delta(assembly, &movable_components, &delta)?;
            let candidate = self.compute_all_residuals(assembly, &mates)?;
            if residual_norm(&candidate).is_finite()
                && residual_norm(&candidate) < residual_norm(&residuals)
            {
                damping = (damping * damping_decrease).max(1.0e-9);
            } else {
                for (component_id, transform) in previous {
                    assembly
                        .get_component_mut(component_id)
                        .ok_or(AssemblyError::ComponentNotFound(component_id))?
                        .transform = transform;
                }
                damping = (damping * damping_increase).min(1.0e12);
            }
        }

        let max_residual = maximum_residual(&self.compute_all_residuals(assembly, &mates)?);
        let tolerance = self.tolerance_report(assembly)?;
        Ok(SolverResult {
            converged: max_residual <= tolerance.effective,
            iterations: max_iterations,
            max_residual,
            component_transforms: self.collect_transforms(assembly),
            tolerance,
        })
    }

    pub(super) fn compute_all_residuals(
        &self,
        assembly: &Assembly,
        mates: &[MateConstraint],
    ) -> AssemblyResult<Vec<f32>> {
        let mut residuals = Vec::new();
        for mate in mates {
            residuals.extend(evaluate_mate_residual_block(assembly, mate, None)?);
        }
        Ok(residuals)
    }

    pub(super) fn compute_mate_residual_block(
        &self,
        assembly: &Assembly,
        mate: &MateConstraint,
    ) -> AssemblyResult<Vec<f32>> {
        evaluate_mate_residual_block(assembly, mate, None)
    }

    fn completed_multibody_result(
        &self,
        assembly: &Assembly,
        iterations: usize,
        max_residual: f32,
    ) -> AssemblyResult<SolverResult> {
        Ok(SolverResult {
            converged: true,
            iterations,
            max_residual,
            component_transforms: self.collect_transforms(assembly),
            tolerance: self.tolerance_report(assembly)?,
        })
    }
}

fn maximum_residual(values: &[f32]) -> f32 {
    values.iter().map(|value| value.abs()).fold(0.0, f32::max)
}

fn residual_norm(values: &[f32]) -> f32 {
    values.iter().map(|value| value * value).sum::<f32>().sqrt()
}
