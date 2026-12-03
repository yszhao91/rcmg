//! 可变块对称系统的实体级独立消元计划。

use alloc::{collections::BTreeSet, vec::Vec};

use super::VariableBlockCsrMatrix;
use crate::LinearAlgebraError;

/// 自动选择局部消元块的结构策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VariableBlockEliminationOptions {
    /// 允许局部直接分解的最大标量维数。
    pub maximum_block_dimension: usize,
    /// 允许局部块连接的最大其他块数量。
    pub maximum_neighbor_blocks: usize,
    /// 少于该数量时放弃 Schur 消元。
    pub minimum_eliminated_blocks: usize,
}

impl Default for VariableBlockEliminationOptions {
    fn default() -> Self {
        Self {
            maximum_block_dimension: 16,
            maximum_neighbor_blocks: 4,
            minimum_eliminated_blocks: 1,
        }
    }
}

/// 与矩阵数值无关、可跨迭代复用的块消元计划。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariableBlockEliminationPlan {
    eliminated_blocks: Vec<usize>,
    retained_blocks: Vec<usize>,
}

impl VariableBlockEliminationPlan {
    /// 返回彼此无直接耦合的局部消元块。
    pub fn eliminated_blocks(&self) -> &[usize] {
        &self.eliminated_blocks
    }
    /// 返回组成约化系统的保留块。
    pub fn retained_blocks(&self) -> &[usize] {
        &self.retained_blocks
    }
    /// 返回是否值得执行 Schur 消元。
    pub fn is_effective(&self) -> bool {
        !self.eliminated_blocks.is_empty()
    }
}

/// 从对称可变块模式生成确定性的独立块消元计划。
pub fn analyze_variable_block_elimination(
    matrix: &VariableBlockCsrMatrix,
    options: VariableBlockEliminationOptions,
) -> Result<VariableBlockEliminationPlan, LinearAlgebraError> {
    validate(matrix, options)?;
    let count = matrix.row_block_count();
    let mut adjacency = alloc::vec![BTreeSet::<usize>::new(); count];
    let mut diagonal = alloc::vec![false; count];
    for row in 0..count {
        for entry in matrix.block_row_offsets()[row]..matrix.block_row_offsets()[row + 1] {
            let column = matrix.block_column_indices()[entry];
            if row == column {
                diagonal[row] = true;
            } else {
                adjacency[row].insert(column);
                adjacency[column].insert(row);
            }
        }
    }
    let mut candidates = (0..count)
        .filter(|block| {
            diagonal[*block]
                && block_dimension(matrix, *block) <= options.maximum_block_dimension
                && adjacency[*block].len() <= options.maximum_neighbor_blocks
        })
        .collect::<Vec<_>>();
    candidates.sort_by_key(|block| {
        (
            adjacency[*block].len(),
            block_dimension(matrix, *block),
            *block,
        )
    });
    let mut selected = alloc::vec![false; count];
    for block in candidates {
        if adjacency[block].iter().all(|neighbor| !selected[*neighbor]) {
            selected[block] = true;
        }
    }
    let mut eliminated_blocks = selected
        .iter()
        .enumerate()
        .filter_map(|(block, selected)| selected.then_some(block))
        .collect::<Vec<_>>();
    if eliminated_blocks.len() < options.minimum_eliminated_blocks {
        eliminated_blocks.clear();
        selected.fill(false);
    }
    let retained_blocks = selected
        .iter()
        .enumerate()
        .filter_map(|(block, selected)| (!selected).then_some(block))
        .collect();
    Ok(VariableBlockEliminationPlan {
        eliminated_blocks,
        retained_blocks,
    })
}

fn block_dimension(matrix: &VariableBlockCsrMatrix, block: usize) -> usize {
    matrix.row_partitions()[block + 1] - matrix.row_partitions()[block]
}

fn validate(
    matrix: &VariableBlockCsrMatrix,
    options: VariableBlockEliminationOptions,
) -> Result<(), LinearAlgebraError> {
    if matrix.rows() != matrix.columns() || matrix.row_partitions() != matrix.column_partitions() {
        return Err(LinearAlgebraError::NonSquareMatrix);
    }
    if options.maximum_block_dimension == 0 {
        return Err(LinearAlgebraError::InvalidOptions);
    }
    Ok(())
}
