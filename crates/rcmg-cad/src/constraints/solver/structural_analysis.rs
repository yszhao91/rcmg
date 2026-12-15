//! CAD 实体和约束到 RCMG DM 标量二部图的适配。

extern crate alloc;

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

use rcmg_constraints::{
    ConstraintIncidenceGraph, ConstraintNodeId, DmNodeSet, VariableNodeId,
    decompose_incidence_graph,
};

use super::problem::ConstraintProblem;
use super::structural_diagnostics::{
    ConstraintStructuralDecomposition, ConstraintStructuralDof, ConstraintStructuralEquation,
    ConstraintStructuralPartition,
};
use super::{ConstraintError, ConstraintSolver};
use crate::constraints::{Constraint, EntityId, GeometricEntity};

impl ConstraintSolver {
    /// 使用标量变量-方程二部图分析结构性欠约束、良定和过约束区域。
    pub fn analyze_structural_decomposition(
        &self,
    ) -> Result<ConstraintStructuralDecomposition, ConstraintError> {
        let mut global_indices = Vec::new();
        let mut constraints = Vec::new();
        for (index, constraint) in self.constraints.iter().enumerate() {
            if !matches!(constraint, Constraint::Fixed { .. }) {
                global_indices.push(index);
                constraints.push(constraint.clone());
            }
        }
        let problem = ConstraintProblem::new(
            self.entities.clone(),
            constraints.clone(),
            &self.fixed_entity_ids,
        )?;
        let equation_counts = problem.constraint_equation_counts()?;
        analyze(
            &self.entities,
            &constraints,
            &global_indices,
            &equation_counts,
            &self.fixed_entity_ids,
        )
    }
}

pub(super) fn analyze(
    entities: &[GeometricEntity],
    constraints: &[Constraint],
    global_constraint_indices: &[usize],
    equation_counts: &[usize],
    fixed_entity_ids: &[EntityId],
) -> Result<ConstraintStructuralDecomposition, ConstraintError> {
    if constraints.len() != global_constraint_indices.len()
        || constraints.len() != equation_counts.len()
    {
        return Err(ConstraintError::InvalidInput(
            "结构分析的约束和方程映射数量不一致",
        ));
    }

    let fixed = fixed_entity_ids.iter().copied().collect::<BTreeSet<_>>();
    let shapes =
        crate::constraints::types::Shape::layout(entities.len(), constraints, fixed_entity_ids);
    let mut graph = ConstraintIncidenceGraph::new();
    let mut dofs = Vec::new();
    let mut variables_by_entity = BTreeMap::<EntityId, Vec<VariableNodeId>>::new();
    for (entity_index, entity) in entities.iter().enumerate() {
        let entity_id = EntityId(entity_index);
        if fixed.contains(&entity_id) {
            continue;
        }
        let width = entity.dof_count() + shapes[entity_index].count();
        let mut variables = Vec::with_capacity(width);
        for local_dof in 0..width {
            let node = VariableNodeId(node_id(dofs.len())?);
            graph.insert_variable(node);
            variables.push(node);
            dofs.push(ConstraintStructuralDof {
                entity_id,
                local_dof,
            });
        }
        variables_by_entity.insert(entity_id, variables);
    }

    let mut equations = Vec::new();
    for ((constraint, global_index), equation_count) in constraints
        .iter()
        .zip(global_constraint_indices)
        .zip(equation_counts)
    {
        let entity_ids = constraint.entity_ids();
        for equation_index in 0..*equation_count {
            let node = ConstraintNodeId(node_id(equations.len())?);
            graph.insert_constraint(node);
            for entity_id in &entity_ids {
                if let Some(variables) = variables_by_entity.get(entity_id) {
                    for variable in variables {
                        graph
                            .connect(*variable, node)
                            .map_err(|_| ConstraintError::NumericalFailure)?;
                    }
                }
            }
            equations.push(ConstraintStructuralEquation {
                constraint_index: *global_index,
                equation_index,
            });
        }
    }

    let decomposition = decompose_incidence_graph(&graph);
    Ok(ConstraintStructuralDecomposition {
        structural_rank: decomposition.structural_rank(),
        variable_dof_count: dofs.len(),
        equation_count: equations.len(),
        unmatched_variable_count: decomposition.unmatched_variable_count(),
        unmatched_equation_count: decomposition.unmatched_constraint_count(),
        underconstrained: map_partition(&decomposition.underconstrained, &dofs, &equations)?,
        well_constrained: map_partition(&decomposition.well_constrained, &dofs, &equations)?,
        overconstrained: map_partition(&decomposition.overconstrained, &dofs, &equations)?,
    })
}

fn map_partition(
    nodes: &DmNodeSet,
    dofs: &[ConstraintStructuralDof],
    equations: &[ConstraintStructuralEquation],
) -> Result<ConstraintStructuralPartition, ConstraintError> {
    let mapped_dofs = nodes
        .variables
        .iter()
        .map(|node| dofs.get(node.0 as usize).copied())
        .collect::<Option<Vec<_>>>()
        .ok_or(ConstraintError::NumericalFailure)?;
    let mapped_equations = nodes
        .constraints
        .iter()
        .map(|node| equations.get(node.0 as usize).copied())
        .collect::<Option<Vec<_>>>()
        .ok_or(ConstraintError::NumericalFailure)?;
    Ok(ConstraintStructuralPartition {
        dofs: mapped_dofs,
        equations: mapped_equations,
    })
}

fn node_id(index: usize) -> Result<u64, ConstraintError> {
    u64::try_from(index).map_err(|_| ConstraintError::InvalidInput("结构节点数量超过 u64"))
}
