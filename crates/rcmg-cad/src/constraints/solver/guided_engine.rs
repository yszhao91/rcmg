//! 瞬态目标驱动的受影响区域求解入口。

use alloc::vec::Vec;

use super::guidance::{TransientSolveGoal, transient_goal_residuals, validate_transient_goals};
use super::{ConstraintError, ConstraintSolveWorkspace, ConstraintSolver, SolveResult};
use crate::constraints::types::EntityId;

impl ConstraintSolver {
    /// 只求解受影响区域，并使用不进入约束图和结构秩的瞬态交互目标引导选解。
    pub fn solve_guided_affected_with_workspace(
        &mut self,
        entity_ids: &[EntityId],
        goals: &[TransientSolveGoal],
        workspace: &mut ConstraintSolveWorkspace,
    ) -> Result<SolveResult, ConstraintError> {
        if goals.is_empty() {
            return Err(ConstraintError::InvalidInput("引导求解缺少瞬态目标"));
        }
        validate_transient_goals(goals, &self.entities)?;
        if entity_ids.is_empty() {
            return Err(ConstraintError::InvalidInput("局部求解缺少目标实体"));
        }
        self.graph.synchronize_regions();
        workspace.synchronize_revision(self.graph.revision());
        let regions = self
            .graph
            .regions()
            .iter()
            .filter(|region| entity_ids.iter().any(|id| region.entity_ids.contains(id)))
            .cloned()
            .collect::<Vec<_>>();
        let solved_regions = self.solve_selected_regions(&regions, workspace, goals)?;
        let mut result = super::region_results::aggregate_regions(solved_regions);
        result.transient_goal_residuals = transient_goal_residuals(goals, &self.entities)?;
        Ok(result)
    }
}
