//! 稀疏矩阵结构错误。

use core::fmt;

/// 稀疏矩阵构造与转换错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SparseMatrixError {
    /// 条目索引超出矩阵范围。
    IndexOutOfBounds,
    /// 数值包含 NaN 或无穷值。
    NonFiniteValue,
    /// 压缩存储数组长度或偏移关系非法。
    InvalidStructure,
    /// 删除零项的容差非法。
    InvalidTolerance,
}

impl fmt::Display for SparseMatrixError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::IndexOutOfBounds => "稀疏矩阵条目索引越界",
            Self::NonFiniteValue => "稀疏矩阵包含非有限数值",
            Self::InvalidStructure => "稀疏矩阵压缩结构非法",
            Self::InvalidTolerance => "稀疏矩阵零项容差非法",
        };
        formatter.write_str(message)
    }
}
