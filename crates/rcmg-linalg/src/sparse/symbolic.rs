//! 可跨数值更新复用的稀疏符号分析。

use super::ordering::ordering_for;
use super::{CsrMatrix, SparseOrdering, SymmetricPermutation};
use crate::LinearAlgebraError;

/// 一个固定稀疏模式的对称分解符号分析。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SparseSymbolicAnalysis {
    dimension: usize,
    nonzero_count: usize,
    pattern_fingerprint: u64,
    ordering: SparseOrdering,
    permutation: SymmetricPermutation,
}

impl SparseSymbolicAnalysis {
    /// 返回矩阵维数。
    pub fn dimension(&self) -> usize {
        self.dimension
    }

    /// 返回分析时的结构非零元数量。
    pub fn nonzero_count(&self) -> usize {
        self.nonzero_count
    }

    /// 返回稳定的结构指纹，不包含矩阵数值。
    pub fn pattern_fingerprint(&self) -> u64 {
        self.pattern_fingerprint
    }

    /// 返回符号排序策略。
    pub fn ordering(&self) -> SparseOrdering {
        self.ordering
    }

    /// 返回新索引到原索引的置换。
    pub fn permutation(&self) -> &[usize] {
        self.permutation.permutation()
    }

    /// 返回原索引到新索引的逆置换。
    pub fn inverse_permutation(&self) -> &[usize] {
        self.permutation.inverse()
    }

    /// 返回符号排序估计填充量。
    pub fn estimated_fill(&self) -> usize {
        self.permutation.estimated_fill()
    }

    /// 判断另一个 CSR 是否具有完全相同的尺寸与稀疏模式。
    pub fn matches_pattern(&self, matrix: &CsrMatrix) -> bool {
        self.dimension == matrix.rows()
            && matrix.rows() == matrix.columns()
            && self.nonzero_count == matrix.nonzero_count()
            && self.pattern_fingerprint == pattern_fingerprint(matrix)
    }
}

/// 分析对称 CSR 的稀疏模式，结果可供多次数值分解复用。
pub fn analyze_sparse_symmetric_pattern(
    matrix: &CsrMatrix,
    ordering: SparseOrdering,
) -> Result<SparseSymbolicAnalysis, LinearAlgebraError> {
    if matrix.rows() != matrix.columns() {
        return Err(LinearAlgebraError::NonSquareMatrix);
    }
    Ok(SparseSymbolicAnalysis {
        dimension: matrix.rows(),
        nonzero_count: matrix.nonzero_count(),
        pattern_fingerprint: pattern_fingerprint(matrix),
        ordering,
        permutation: ordering_for(matrix, ordering)?,
    })
}

fn pattern_fingerprint(matrix: &CsrMatrix) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut hash = OFFSET;
    for value in [matrix.rows(), matrix.columns()]
        .into_iter()
        .chain(matrix.row_offsets().iter().copied())
        .chain(matrix.column_indices().iter().copied())
    {
        for byte in value.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(PRIME);
        }
    }
    hash
}
