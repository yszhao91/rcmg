//! 实对称有符号特征分解；不以SVD的非负奇异值替代特征值。
use super::{SpectralDiagnostics, SpectralError, common};
use crate::finite::is_finite;
use rcmg_core::FloatScalar;

pub(crate) fn decompose_symmetric<T: FloatScalar>(
    matrix: &mut [T],
    vectors: &mut [T],
    dimension: usize,
    maximum_sweeps: usize,
    tolerance: T,
) -> Result<SpectralDiagnostics<T>, SpectralError> {
    if dimension == 0
        || dimension.checked_mul(dimension) != Some(matrix.len())
        || vectors.len() != matrix.len()
    {
        return Err(SpectralError::DimensionMismatch);
    }
    let (scale, effective, _) = common::prepare(matrix, maximum_sweeps, tolerance)?;
    for row in 0..dimension {
        for col in row + 1..dimension {
            let a = matrix[row * dimension + col];
            let b = matrix[col * dimension + row];
            if (a - b).abs() > effective {
                return Err(SpectralError::NotSymmetric);
            }
            let mean = (a + b) / T::from_f32(2.0);
            matrix[row * dimension + col] = mean;
            matrix[col * dimension + row] = mean;
        }
    }
    common::identity(vectors, dimension);
    let mut residual = off_diagonal(matrix, dimension);
    let mut sweeps = 0;
    for sweep in 0..maximum_sweeps {
        if residual <= effective {
            break;
        }
        sweeps = sweep + 1;
        for first in 0..dimension {
            for second in first + 1..dimension {
                let cross = matrix[first * dimension + second];
                if cross.abs() <= effective {
                    continue;
                }
                let a = matrix[first * dimension + first];
                let b = matrix[second * dimension + second];
                let (c, s) = common::rotation(a, b, cross);
                for other in 0..dimension {
                    if other == first || other == second {
                        continue;
                    }
                    let left = matrix[other * dimension + first];
                    let right = matrix[other * dimension + second];
                    let p = c * left - s * right;
                    let q = s * left + c * right;
                    matrix[other * dimension + first] = p;
                    matrix[first * dimension + other] = p;
                    matrix[other * dimension + second] = q;
                    matrix[second * dimension + other] = q;
                }
                let twice = T::from_f32(2.0) * c * s * cross;
                matrix[first * dimension + first] = c * c * a - twice + s * s * b;
                matrix[second * dimension + second] = s * s * a + twice + c * c * b;
                // 保留实际旋转残差，不能先强置零再假报收敛。
                let remaining = c * s * (a - b) + (c * c - s * s) * cross;
                matrix[first * dimension + second] = remaining;
                matrix[second * dimension + first] = remaining;
                common::rotate_columns(vectors, dimension, first, second, c, s);
            }
        }
        residual = off_diagonal(matrix, dimension);
    }
    for value in matrix {
        *value = *value * scale;
        if !is_finite(*value) {
            return Err(SpectralError::NumericalRange);
        }
    }
    Ok(SpectralDiagnostics {
        sweeps,
        converged: residual <= effective,
        requested_relative_tolerance: tolerance,
        effective_relative_tolerance: effective,
        residual,
        discarded_column_norm_sum: T::zero(),
    })
}
fn off_diagonal<T: FloatScalar>(a: &[T], dimension: usize) -> T {
    let mut maximum = T::zero();
    for row in 0..dimension {
        for col in row + 1..dimension {
            maximum = maximum.max(a[row * dimension + col].abs());
        }
    }
    maximum
}
