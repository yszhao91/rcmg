//! 矩阵存储与迭代求解之间的算子边界。

use crate::{DenseMatrix, DenseVector, LinearAlgebraError};

use super::{BlockCsrMatrix, CsrMatrix, VariableBlockCsrMatrix};

/// 可应用于动态向量的只读线性算子。
pub trait LinearOperator {
    /// 返回输出维数。
    fn rows(&self) -> usize;
    /// 返回输入维数。
    fn columns(&self) -> usize;
    /// 计算 `y = A x`。
    fn apply(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError>;
}

/// 同时支持正向乘积和转置乘积的矩形线性算子。
pub trait TransposeLinearOperator: LinearOperator {
    /// 计算 `y = Aᵀ x`。
    fn apply_transpose(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError>;
}

impl LinearOperator for DenseMatrix {
    fn rows(&self) -> usize {
        DenseMatrix::rows(self)
    }
    fn columns(&self) -> usize {
        DenseMatrix::columns(self)
    }
    fn apply(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        self.multiply_vector(vector)
    }
}

impl TransposeLinearOperator for DenseMatrix {
    fn apply_transpose(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        if vector.len() != self.rows() {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        DenseVector::new(
            (0..self.columns())
                .map(|column| {
                    (0..self.rows())
                        .map(|row| self[(row, column)] * vector[row])
                        .sum()
                })
                .collect(),
        )
    }
}

impl LinearOperator for CsrMatrix {
    fn rows(&self) -> usize {
        CsrMatrix::rows(self)
    }
    fn columns(&self) -> usize {
        CsrMatrix::columns(self)
    }
    fn apply(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        self.multiply_vector(vector)
    }
}

impl TransposeLinearOperator for CsrMatrix {
    fn apply_transpose(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        if vector.len() != self.rows() {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let mut result = alloc::vec![0.0; self.columns()];
        for row in 0..self.rows() {
            for entry in self.row_offsets()[row]..self.row_offsets()[row + 1] {
                result[self.column_indices()[entry]] += self.values()[entry] * vector[row];
            }
        }
        DenseVector::new(result)
    }
}

impl LinearOperator for BlockCsrMatrix {
    fn rows(&self) -> usize {
        BlockCsrMatrix::rows(self)
    }
    fn columns(&self) -> usize {
        BlockCsrMatrix::columns(self)
    }
    fn apply(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        self.multiply_vector(vector)
    }
}

impl LinearOperator for VariableBlockCsrMatrix {
    fn rows(&self) -> usize {
        VariableBlockCsrMatrix::rows(self)
    }
    fn columns(&self) -> usize {
        VariableBlockCsrMatrix::columns(self)
    }
    fn apply(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        self.multiply_vector(vector)
    }
}

impl TransposeLinearOperator for VariableBlockCsrMatrix {
    fn apply_transpose(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        self.transpose_multiply_vector(vector)
    }
}

/// 由闭包实现的矩阵自由线性算子。
pub struct MatrixFreeOperator<F> {
    rows: usize,
    columns: usize,
    apply: F,
}

impl<F> MatrixFreeOperator<F> {
    /// 从输出维数、输入维数和乘积闭包构造算子。
    pub fn new(rows: usize, columns: usize, apply: F) -> Self {
        Self {
            rows,
            columns,
            apply,
        }
    }
}

impl<F> LinearOperator for MatrixFreeOperator<F>
where
    F: Fn(&DenseVector) -> Result<DenseVector, LinearAlgebraError>,
{
    fn rows(&self) -> usize {
        self.rows
    }
    fn columns(&self) -> usize {
        self.columns
    }
    fn apply(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        if vector.len() != self.columns {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        let result = (self.apply)(vector)?;
        if result.len() != self.rows {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        Ok(result)
    }
}
