//! 稠密矩阵数值秩的统一分析接口。

use alloc::vec::Vec;
use core::fmt;

use crate::dynamic::{DenseMatrix, DensePivotedQr, DenseSvd, DenseSvdOptions, LinearAlgebraError};

/// 稠密数值秩分析选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DenseRankOptions {
    /// 相对于最大奇异值的截断容差。
    pub relative_tolerance: f64,
}

impl Default for DenseRankOptions {
    fn default() -> Self {
        Self {
            relative_tolerance: 1.0e-12,
        }
    }
}

/// 稠密数值秩分析报告。
#[derive(Debug, Clone, PartialEq)]
pub struct DenseRankReport {
    /// 矩阵行数。
    pub rows: usize,
    /// 矩阵列数。
    pub columns: usize,
    /// 数值秩。
    pub rank: usize,
    /// 右零空间维数。
    pub nullity: usize,
    /// 按降序排列的全部奇异值。
    pub singular_values: Vec<f64>,
    /// 本次秩判定实际使用的奇异值截断阈值。
    pub rank_threshold: f64,
    /// 完整矩阵条件数；矩阵秩亏时为正无穷。
    pub condition_number: f64,
    /// 最大奇异值与最小保留非零奇异值之比。
    pub effective_condition_number: f64,
    /// 动态 SVD 是否在最大扫描次数内完成列正交收敛。
    pub decomposition_converged: bool,
}

/// 列主元 Householder QR 给出的快速数值秩估计。
///
/// 该报告不构造奇异值或零空间，适合交互求解中的自由度判定。需要完整
/// 条件数和奇异谱时应使用 [`analyze_dense_rank`]。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DenseRankEstimate {
    /// 矩阵行数。
    pub rows: usize,
    /// 矩阵列数。
    pub columns: usize,
    /// 数值秩。
    pub rank: usize,
    /// 右零空间维数。
    pub nullity: usize,
    /// 三角因子非零对角线比值形成的条件性估计。
    pub diagonal_condition_estimate: f64,
}

/// 稠密数值秩分析错误。
#[derive(Debug)]
pub enum DenseRankError {
    /// 行长度不一致。
    RaggedMatrix,
    /// 相对容差不是正有限数。
    InvalidTolerance,
    /// 矩阵包含 NaN 或无穷值。
    NonFiniteInput,
    /// SVD 分解失败。
    Decomposition(LinearAlgebraError),
}

impl fmt::Display for DenseRankError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RaggedMatrix => formatter.write_str("稠密秩分析矩阵行长度不一致"),
            Self::InvalidTolerance => formatter.write_str("稠密秩分析相对容差非法"),
            Self::NonFiniteInput => formatter.write_str("稠密秩分析矩阵包含非有限值"),
            Self::Decomposition(error) => write!(formatter, "稠密秩分析 SVD 失败：{error}"),
        }
    }
}

impl std::error::Error for DenseRankError {}

/// 通过统一动态 SVD 分析稠密矩阵数值秩和零空间维数。
pub fn analyze_dense_rank(
    rows: &[Vec<f64>],
    options: DenseRankOptions,
) -> Result<DenseRankReport, DenseRankError> {
    if !options.relative_tolerance.is_finite() || options.relative_tolerance <= 0.0 {
        return Err(DenseRankError::InvalidTolerance);
    }
    let columns = rows.first().map_or(0, Vec::len);
    if rows.iter().any(|row| row.len() != columns) {
        return Err(DenseRankError::RaggedMatrix);
    }
    if rows.iter().flatten().any(|value| !value.is_finite()) {
        return Err(DenseRankError::NonFiniteInput);
    }
    if rows.is_empty() || columns == 0 {
        return Ok(DenseRankReport {
            rows: rows.len(),
            columns,
            rank: 0,
            nullity: columns,
            singular_values: Vec::new(),
            rank_threshold: 0.0,
            condition_number: f64::INFINITY,
            effective_condition_number: f64::INFINITY,
            decomposition_converged: true,
        });
    }

    let matrix = DenseMatrix::from_rows(rows).map_err(DenseRankError::Decomposition)?;
    let decomposition = DenseSvd::decompose(
        &matrix,
        DenseSvdOptions {
            relative_tolerance: options.relative_tolerance,
            ..DenseSvdOptions::default()
        },
    )
    .map_err(DenseRankError::Decomposition)?;
    let rank = decomposition.rank();
    let singular_values = decomposition.singular_values().to_vec();
    let maximum = singular_values.first().copied().unwrap_or(0.0);
    let rank_threshold = options.relative_tolerance * maximum * rows.len().max(columns) as f64;
    let effective_condition_number = decomposition.condition_number();
    let condition_number = if rank < rows.len().min(columns) {
        f64::INFINITY
    } else {
        effective_condition_number
    };
    Ok(DenseRankReport {
        rows: rows.len(),
        columns,
        rank,
        nullity: columns.saturating_sub(rank),
        singular_values,
        rank_threshold,
        condition_number,
        effective_condition_number,
        decomposition_converged: decomposition.converged(),
    })
}

/// 通过列主元 Householder QR 快速估计稠密矩阵数值秩。
///
/// 此入口与 [`analyze_dense_rank`] 共享输入和容差合同，但不会生成奇异谱，
/// 因而适合每次交互求解都需要执行的 DOF/冗余约束分类。
pub fn estimate_dense_rank(
    rows: &[Vec<f64>],
    options: DenseRankOptions,
) -> Result<DenseRankEstimate, DenseRankError> {
    if !options.relative_tolerance.is_finite() || options.relative_tolerance <= 0.0 {
        return Err(DenseRankError::InvalidTolerance);
    }
    let columns = rows.first().map_or(0, Vec::len);
    if rows.iter().any(|row| row.len() != columns) {
        return Err(DenseRankError::RaggedMatrix);
    }
    if rows.iter().flatten().any(|value| !value.is_finite()) {
        return Err(DenseRankError::NonFiniteInput);
    }
    if rows.is_empty() || columns == 0 {
        return Ok(DenseRankEstimate {
            rows: rows.len(),
            columns,
            rank: 0,
            nullity: columns,
            diagonal_condition_estimate: f64::INFINITY,
        });
    }

    let matrix = DenseMatrix::from_rows(rows).map_err(DenseRankError::Decomposition)?;
    let decomposition = DensePivotedQr::decompose(&matrix, options.relative_tolerance)
        .map_err(DenseRankError::Decomposition)?;
    let rank = decomposition.rank();
    Ok(DenseRankEstimate {
        rows: rows.len(),
        columns,
        rank,
        nullity: columns.saturating_sub(rank),
        diagonal_condition_estimate: decomposition.diagonal_condition_estimate(),
    })
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    #[test]
    fn pivoted_qr_estimate_matches_svd_rank_for_dependent_columns() {
        let rows = vec![
            vec![1.0, 2.0, 3.0, 1.0],
            vec![2.0, 4.0, 6.0, 0.0],
            vec![0.0, 0.0, 0.0, 1.0],
        ];
        let options = DenseRankOptions {
            relative_tolerance: 1.0e-10,
        };

        let exact = analyze_dense_rank(&rows, options).unwrap();
        let estimate = estimate_dense_rank(&rows, options).unwrap();

        assert_eq!(estimate.rank, exact.rank);
        assert_eq!(estimate.nullity, exact.nullity);
        assert!(estimate.diagonal_condition_estimate.is_finite());
    }

    #[test]
    fn pivoted_qr_estimate_matches_svd_across_cad_rank_shapes() {
        let cases = [
            vec![vec![0.0, 0.0], vec![0.0, 0.0]],
            vec![vec![1.0, 0.0], vec![0.0, 1.0]],
            vec![vec![1.0, 0.0, 1.0], vec![0.0, 1.0, 1.0]],
            vec![vec![1.0, 1.0], vec![1.0, 1.0 + 1.0e-11]],
        ];
        let options = DenseRankOptions {
            relative_tolerance: 1.0e-8,
        };

        for rows in cases {
            let exact = analyze_dense_rank(&rows, options).unwrap();
            let estimate = estimate_dense_rank(&rows, options).unwrap();
            assert_eq!(estimate.rank, exact.rank, "矩阵：{rows:?}");
            assert_eq!(estimate.nullity, exact.nullity, "矩阵：{rows:?}");
        }
    }
}
