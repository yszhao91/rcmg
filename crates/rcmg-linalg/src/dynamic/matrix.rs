//! 动态维稠密矩阵和向量数据类型。

use alloc::{vec, vec::Vec};
use core::{
    fmt,
    ops::{Index, IndexMut},
};

/// 动态维 `f64` 稠密向量。
#[derive(Debug, Clone, PartialEq)]
pub struct DenseVector {
    data: Vec<f64>,
}

impl DenseVector {
    /// 从有限数值构造向量。
    pub fn new(data: Vec<f64>) -> Result<Self, LinearAlgebraError> {
        if data.iter().any(|value| !value.is_finite()) {
            return Err(LinearAlgebraError::NonFiniteInput);
        }
        Ok(Self { data })
    }

    /// 返回向量维数。
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// 返回向量是否为空。
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// 返回向量切片。
    pub fn as_slice(&self) -> &[f64] {
        &self.data
    }

    /// 消耗向量并返回底层存储。
    pub fn into_values(self) -> Vec<f64> {
        self.data
    }

    /// 返回欧氏范数。
    pub fn norm(&self) -> f64 {
        rcmg_core::reduction::norm(self.data.iter().copied())
    }
}

impl Index<usize> for DenseVector {
    type Output = f64;
    fn index(&self, index: usize) -> &Self::Output {
        &self.data[index]
    }
}

impl IndexMut<usize> for DenseVector {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        &mut self.data[index]
    }
}

/// 行主序动态维 `f64` 稠密矩阵。
#[derive(Debug, Clone, PartialEq)]
pub struct DenseMatrix {
    rows: usize,
    columns: usize,
    data: Vec<f64>,
}

impl DenseMatrix {
    /// 从行数、列数和行主序数据构造矩阵。
    pub fn new(rows: usize, columns: usize, data: Vec<f64>) -> Result<Self, LinearAlgebraError> {
        if rows.checked_mul(columns) != Some(data.len()) {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        if data.iter().any(|value| !value.is_finite()) {
            return Err(LinearAlgebraError::NonFiniteInput);
        }
        Ok(Self {
            rows,
            columns,
            data,
        })
    }

    /// 从等长行构造矩阵。
    pub fn from_rows(rows: &[Vec<f64>]) -> Result<Self, LinearAlgebraError> {
        let columns = rows.first().map_or(0, Vec::len);
        if rows.iter().any(|row| row.len() != columns) {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        Self::new(
            rows.len(),
            columns,
            rows.iter().flatten().copied().collect(),
        )
    }

    /// 构造零矩阵。
    pub fn zeros(rows: usize, columns: usize) -> Self {
        Self {
            rows,
            columns,
            data: vec![0.0; rows.saturating_mul(columns)],
        }
    }

    /// 返回行数。
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// 返回列数。
    pub fn columns(&self) -> usize {
        self.columns
    }

    /// 返回行主序数据。
    pub fn as_slice(&self) -> &[f64] {
        &self.data
    }

    /// 复制为按行组织的二维向量，用于兼容旧领域接口。
    pub fn to_rows(&self) -> Vec<Vec<f64>> {
        (0..self.rows)
            .map(|row| self.data[row * self.columns..(row + 1) * self.columns].to_vec())
            .collect()
    }

    /// 返回转置矩阵。
    pub fn transpose(&self) -> Self {
        let mut result = Self::zeros(self.columns, self.rows);
        for row in 0..self.rows {
            for column in 0..self.columns {
                result[(column, row)] = self[(row, column)];
            }
        }
        result
    }

    /// 计算矩阵与向量乘积。
    pub fn multiply_vector(&self, vector: &DenseVector) -> Result<DenseVector, LinearAlgebraError> {
        if self.columns != vector.len() {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        DenseVector::new(
            (0..self.rows)
                .map(|row| {
                    (0..self.columns)
                        .map(|column| self[(row, column)] * vector[column])
                        .sum()
                })
                .collect(),
        )
    }

    /// 计算转置矩阵与向量乘积。
    pub fn transpose_multiply_vector(
        &self,
        vector: &DenseVector,
    ) -> Result<DenseVector, LinearAlgebraError> {
        if self.rows != vector.len() {
            return Err(LinearAlgebraError::DimensionMismatch);
        }
        DenseVector::new(
            (0..self.columns)
                .map(|column| {
                    (0..self.rows)
                        .map(|row| self[(row, column)] * vector[row])
                        .sum()
                })
                .collect(),
        )
    }

    /// 计算 `A^T A`，并在对角线上增加指定正则量。
    pub fn gram(&self, diagonal_regularization: f64) -> Result<Self, LinearAlgebraError> {
        if !diagonal_regularization.is_finite() || diagonal_regularization < 0.0 {
            return Err(LinearAlgebraError::InvalidOptions);
        }
        let mut result = Self::zeros(self.columns, self.columns);
        for first in 0..self.columns {
            for second in first..self.columns {
                let value = (0..self.rows)
                    .map(|row| self[(row, first)] * self[(row, second)])
                    .sum();
                result[(first, second)] = value;
                result[(second, first)] = value;
            }
            result[(first, first)] += diagonal_regularization;
        }
        Ok(result)
    }

    /// 返回矩阵无穷范数。
    pub fn infinity_norm(&self) -> f64 {
        (0..self.rows)
            .map(|row| {
                (0..self.columns)
                    .map(|column| self[(row, column)].abs())
                    .sum::<f64>()
            })
            .fold(0.0, f64::max)
    }
}

impl Index<(usize, usize)> for DenseMatrix {
    type Output = f64;
    fn index(&self, (row, column): (usize, usize)) -> &Self::Output {
        &self.data[row * self.columns + column]
    }
}

impl IndexMut<(usize, usize)> for DenseMatrix {
    fn index_mut(&mut self, (row, column): (usize, usize)) -> &mut Self::Output {
        &mut self.data[row * self.columns + column]
    }
}

/// 动态线性代数错误。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LinearAlgebraError {
    /// 矩阵或向量维数不兼容。
    DimensionMismatch,
    /// 输入包含 NaN 或无穷值。
    NonFiniteInput,
    /// 求解参数非法。
    InvalidOptions,
    /// 矩阵不是方阵。
    NonSquareMatrix,
    /// 矩阵在指定主元阈值下奇异。
    Singular { rank: usize },
    /// 矩阵不满足数值对称性。
    NotSymmetric,
    /// 矩阵不是正定矩阵。
    NotPositiveDefinite { leading_minor: usize },
    /// 数值尺度或结果超出工作标量可表达范围。
    NumericalRange,
    /// 分解或迭代尚未收敛，不能消费候选求解。
    NoConvergence,
}

impl fmt::Display for LinearAlgebraError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DimensionMismatch => formatter.write_str("矩阵与向量维数不兼容"),
            Self::NumericalRange => formatter.write_str("数值超出工作标量可表达范围"),
            Self::NoConvergence => formatter.write_str("数值求解未收敛，不能消费候选结果"),
            Self::NonFiniteInput => formatter.write_str("线性代数输入包含非有限值"),
            Self::InvalidOptions => formatter.write_str("线性求解参数非法"),
            Self::NonSquareMatrix => formatter.write_str("线性方程组矩阵不是方阵"),
            Self::Singular { rank } => write!(formatter, "矩阵奇异，数值秩为 {rank}"),
            Self::NotSymmetric => formatter.write_str("矩阵不满足数值对称性"),
            Self::NotPositiveDefinite { leading_minor } => {
                write!(formatter, "矩阵在第 {leading_minor} 阶顺序主子式处不正定")
            }
        }
    }
}

impl std::error::Error for LinearAlgebraError {}
