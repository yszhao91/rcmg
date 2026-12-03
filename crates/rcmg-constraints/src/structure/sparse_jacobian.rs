//! 区域约束的 revision 感知块稀疏 Jacobian 模式。

use rcmg_linalg::{SparseMatrixError, VariableBlockCsrMatrix};
use std::collections::BTreeMap;

use super::{ConstraintIncidenceGraph, ConstraintNodeId, ConstraintRegion, VariableNodeId};

/// 一个变量块及其自由度数量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VariableBlockSpec {
    pub id: VariableNodeId,
    pub dof_count: usize,
}

/// 一个约束块及其残差方程数量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstraintBlockSpec {
    pub id: ConstraintNodeId,
    pub equation_count: usize,
}

/// Jacobian 中一个非零稠密块的确定性布局。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JacobianBlockPattern {
    pub constraint: ConstraintNodeId,
    pub variable: VariableNodeId,
    pub row_offset: usize,
    pub column_offset: usize,
    pub row_count: usize,
    pub column_count: usize,
    pub value_offset: usize,
}

/// 稀疏模式构建错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparseJacobianPatternError {
    RegionRevisionMismatch,
    UnknownVariable(VariableNodeId),
    UnknownConstraint(ConstraintNodeId),
    MissingVariableSpec(VariableNodeId),
    MissingConstraintSpec(ConstraintNodeId),
    DuplicateVariableSpec(VariableNodeId),
    DuplicateConstraintSpec(ConstraintNodeId),
    ZeroVariableDof(VariableNodeId),
    ZeroConstraintEquation(ConstraintNodeId),
    IncompleteRegion(VariableNodeId),
    ArithmeticOverflow,
}

/// 可复用于多次数值装配和符号分解的块稀疏模式。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SparseJacobianPattern {
    graph_revision: u64,
    row_count: usize,
    column_count: usize,
    row_partitions: Vec<usize>,
    column_partitions: Vec<usize>,
    block_row_offsets: Vec<usize>,
    block_column_indices: Vec<usize>,
    block_value_offsets: Vec<usize>,
    blocks: Vec<JacobianBlockPattern>,
    value_count: usize,
}

impl SparseJacobianPattern {
    /// 从完整连通区域和块规格建立确定性模式。
    pub fn from_region(
        graph: &ConstraintIncidenceGraph,
        region: &ConstraintRegion,
        variables: &[VariableBlockSpec],
        constraints: &[ConstraintBlockSpec],
    ) -> Result<Self, SparseJacobianPatternError> {
        if region.graph_revision != graph.revision() {
            return Err(SparseJacobianPatternError::RegionRevisionMismatch);
        }
        let variable_specs = variable_specs(variables)?;
        let constraint_specs = constraint_specs(constraints)?;
        let variable_layout = variable_layout(region, graph, &variable_specs)?;
        let constraint_layout = constraint_layout(region, graph, &constraint_specs)?;

        let row_count = constraint_layout
            .values()
            .try_fold(0usize, |_, layout| layout.0.checked_add(layout.1))
            .ok_or(SparseJacobianPatternError::ArithmeticOverflow)?;
        let column_count = variable_layout
            .values()
            .try_fold(0usize, |_, layout| layout.0.checked_add(layout.1))
            .ok_or(SparseJacobianPatternError::ArithmeticOverflow)?;

        let variable_indices: BTreeMap<_, _> = region
            .variables
            .iter()
            .copied()
            .enumerate()
            .map(|(index, id)| (id, index))
            .collect();
        let mut block_row_offsets = Vec::with_capacity(region.constraints.len() + 1);
        let mut block_column_indices = Vec::new();
        let mut block_value_offsets = Vec::new();
        let mut blocks = Vec::new();
        let mut value_count = 0usize;
        block_row_offsets.push(0);
        block_value_offsets.push(0);

        for constraint in &region.constraints {
            let (row_offset, equation_count) = constraint_layout[constraint];
            let neighbors = graph
                .variables_for_constraint(*constraint)
                .ok_or(SparseJacobianPatternError::UnknownConstraint(*constraint))?;
            for variable in neighbors {
                let Some(&column_index) = variable_indices.get(&variable) else {
                    return Err(SparseJacobianPatternError::IncompleteRegion(variable));
                };
                let (column_offset, dof_count) = variable_layout[&variable];
                let block_values = equation_count
                    .checked_mul(dof_count)
                    .ok_or(SparseJacobianPatternError::ArithmeticOverflow)?;
                block_column_indices.push(column_index);
                blocks.push(JacobianBlockPattern {
                    constraint: *constraint,
                    variable,
                    row_offset,
                    column_offset,
                    row_count: equation_count,
                    column_count: dof_count,
                    value_offset: value_count,
                });
                value_count = value_count
                    .checked_add(block_values)
                    .ok_or(SparseJacobianPatternError::ArithmeticOverflow)?;
                block_value_offsets.push(value_count);
            }
            block_row_offsets.push(blocks.len());
        }

        let row_partitions = scalar_partitions(&region.constraints, &constraint_layout);
        let column_partitions = scalar_partitions(&region.variables, &variable_layout);

        Ok(Self {
            graph_revision: graph.revision(),
            row_count,
            column_count,
            row_partitions,
            column_partitions,
            block_row_offsets,
            block_column_indices,
            block_value_offsets,
            blocks,
            value_count,
        })
    }

    pub fn graph_revision(&self) -> u64 {
        self.graph_revision
    }
    pub fn row_count(&self) -> usize {
        self.row_count
    }
    pub fn column_count(&self) -> usize {
        self.column_count
    }
    /// 返回约束方程块的标量累积偏移。
    pub fn row_partitions(&self) -> &[usize] {
        &self.row_partitions
    }
    /// 返回变量自由度块的标量累积偏移。
    pub fn column_partitions(&self) -> &[usize] {
        &self.column_partitions
    }
    pub fn block_row_offsets(&self) -> &[usize] {
        &self.block_row_offsets
    }
    pub fn block_column_indices(&self) -> &[usize] {
        &self.block_column_indices
    }
    /// 返回每个非零块在连续数值数组中的累积偏移。
    pub fn block_value_offsets(&self) -> &[usize] {
        &self.block_value_offsets
    }
    pub fn blocks(&self) -> &[JacobianBlockPattern] {
        &self.blocks
    }
    pub fn value_count(&self) -> usize {
        self.value_count
    }

    /// 模式是否仍对应当前图 revision。
    pub fn is_valid_for(&self, graph: &ConstraintIncidenceGraph) -> bool {
        self.graph_revision == graph.revision()
    }

    /// 使用该固定模式装配原生可变块 CSR Jacobian。
    pub fn assemble_variable_blocks(
        &self,
        values: &[f64],
    ) -> Result<VariableBlockCsrMatrix, SparseMatrixError> {
        VariableBlockCsrMatrix::new(
            self.row_partitions.clone(),
            self.column_partitions.clone(),
            self.block_row_offsets.clone(),
            self.block_column_indices.clone(),
            self.block_value_offsets.clone(),
            values.to_vec(),
        )
    }
}

fn scalar_partitions<I: Ord + Copy>(ids: &[I], layout: &BTreeMap<I, (usize, usize)>) -> Vec<usize> {
    let mut result = Vec::with_capacity(ids.len() + 1);
    result.push(0);
    result.extend(ids.iter().map(|id| {
        let (offset, count) = layout[id];
        offset + count
    }));
    result
}

fn variable_specs(
    specs: &[VariableBlockSpec],
) -> Result<BTreeMap<VariableNodeId, usize>, SparseJacobianPatternError> {
    let mut result = BTreeMap::new();
    for spec in specs {
        if spec.dof_count == 0 {
            return Err(SparseJacobianPatternError::ZeroVariableDof(spec.id));
        }
        if result.insert(spec.id, spec.dof_count).is_some() {
            return Err(SparseJacobianPatternError::DuplicateVariableSpec(spec.id));
        }
    }
    Ok(result)
}

fn constraint_specs(
    specs: &[ConstraintBlockSpec],
) -> Result<BTreeMap<ConstraintNodeId, usize>, SparseJacobianPatternError> {
    let mut result = BTreeMap::new();
    for spec in specs {
        if spec.equation_count == 0 {
            return Err(SparseJacobianPatternError::ZeroConstraintEquation(spec.id));
        }
        if result.insert(spec.id, spec.equation_count).is_some() {
            return Err(SparseJacobianPatternError::DuplicateConstraintSpec(spec.id));
        }
    }
    Ok(result)
}

fn variable_layout(
    region: &ConstraintRegion,
    graph: &ConstraintIncidenceGraph,
    specs: &BTreeMap<VariableNodeId, usize>,
) -> Result<BTreeMap<VariableNodeId, (usize, usize)>, SparseJacobianPatternError> {
    let mut result = BTreeMap::new();
    let mut offset = 0usize;
    for id in &region.variables {
        if graph.constraints_for_variable(*id).is_none() {
            return Err(SparseJacobianPatternError::UnknownVariable(*id));
        }
        let count = *specs
            .get(id)
            .ok_or(SparseJacobianPatternError::MissingVariableSpec(*id))?;
        result.insert(*id, (offset, count));
        offset = offset
            .checked_add(count)
            .ok_or(SparseJacobianPatternError::ArithmeticOverflow)?;
    }
    Ok(result)
}

fn constraint_layout(
    region: &ConstraintRegion,
    graph: &ConstraintIncidenceGraph,
    specs: &BTreeMap<ConstraintNodeId, usize>,
) -> Result<BTreeMap<ConstraintNodeId, (usize, usize)>, SparseJacobianPatternError> {
    let mut result = BTreeMap::new();
    let mut offset = 0usize;
    for id in &region.constraints {
        if graph.variables_for_constraint(*id).is_none() {
            return Err(SparseJacobianPatternError::UnknownConstraint(*id));
        }
        let count = *specs
            .get(id)
            .ok_or(SparseJacobianPatternError::MissingConstraintSpec(*id))?;
        result.insert(*id, (offset, count));
        offset = offset
            .checked_add(count)
            .ok_or(SparseJacobianPatternError::ArithmeticOverflow)?;
    }
    Ok(result)
}
