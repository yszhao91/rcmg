//! 对称稀疏矩阵的符号排序。

use alloc::vec::Vec;

use super::CsrMatrix;
use crate::LinearAlgebraError;

/// 稀疏分解使用的对称置换策略。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum SparseOrdering {
    /// 保持输入顺序，适用于调用方已经完成拓扑排序的系统。
    Natural,
    /// 使用确定性的最小度启发式降低消元填充。
    #[default]
    MinimumDegree,
}

/// 符号排序结果，`permutation[new] = old`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SymmetricPermutation {
    permutation: Vec<usize>,
    inverse: Vec<usize>,
    estimated_fill: usize,
}

impl SymmetricPermutation {
    /// 返回新索引到原索引的置换。
    pub fn permutation(&self) -> &[usize] {
        &self.permutation
    }

    /// 返回原索引到新索引的逆置换。
    pub fn inverse(&self) -> &[usize] {
        &self.inverse
    }

    /// 返回符号消元新增边数，用于诊断预期填充。
    pub fn estimated_fill(&self) -> usize {
        self.estimated_fill
    }
}

/// 为方阵的对称图计算确定性的最小度排序。
pub fn minimum_degree_ordering(
    matrix: &CsrMatrix,
) -> Result<SymmetricPermutation, LinearAlgebraError> {
    if matrix.rows() != matrix.columns() {
        return Err(LinearAlgebraError::NonSquareMatrix);
    }
    let dimension = matrix.rows();
    let mut adjacency = alloc::vec![Vec::<usize>::new(); dimension];
    for row in 0..dimension {
        for entry in matrix.row_offsets()[row]..matrix.row_offsets()[row + 1] {
            let column = matrix.column_indices()[entry];
            if row != column {
                adjacency[row].push(column);
                adjacency[column].push(row);
            }
        }
    }
    for neighbors in &mut adjacency {
        neighbors.sort_unstable();
        neighbors.dedup();
    }
    let mut active = alloc::vec![true; dimension];
    let mut permutation = Vec::with_capacity(dimension);
    let mut estimated_fill = 0;
    for _ in 0..dimension {
        let pivot = (0..dimension)
            .filter(|index| active[*index])
            .min_by_key(|index| {
                (
                    adjacency[*index]
                        .iter()
                        .filter(|neighbor| active[**neighbor])
                        .count(),
                    *index,
                )
            })
            .ok_or(LinearAlgebraError::InvalidOptions)?;
        let neighbors: Vec<_> = adjacency[pivot]
            .iter()
            .copied()
            .filter(|neighbor| active[*neighbor])
            .collect();
        for left in 0..neighbors.len() {
            for right in (left + 1)..neighbors.len() {
                let first = neighbors[left];
                let second = neighbors[right];
                if !adjacency[first].contains(&second) {
                    adjacency[first].push(second);
                    adjacency[second].push(first);
                    estimated_fill += 1;
                }
            }
        }
        active[pivot] = false;
        permutation.push(pivot);
    }
    let mut inverse = alloc::vec![0; dimension];
    for (new, old) in permutation.iter().copied().enumerate() {
        inverse[old] = new;
    }
    Ok(SymmetricPermutation {
        permutation,
        inverse,
        estimated_fill,
    })
}

pub(super) fn ordering_for(
    matrix: &CsrMatrix,
    ordering: SparseOrdering,
) -> Result<SymmetricPermutation, LinearAlgebraError> {
    match ordering {
        SparseOrdering::MinimumDegree => minimum_degree_ordering(matrix),
        SparseOrdering::Natural => {
            let permutation: Vec<_> = (0..matrix.rows()).collect();
            Ok(SymmetricPermutation {
                inverse: permutation.clone(),
                permutation,
                estimated_fill: 0,
            })
        }
    }
}
