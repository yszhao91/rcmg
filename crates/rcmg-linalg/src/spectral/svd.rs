//! 固定与动态矩阵共用的 one-sided Jacobi SVD，输入输出均为借入行主序缓冲。
use super::{SpectralDiagnostics, SpectralError, basis, common};
use crate::finite::is_finite;
use rcmg_core::FloatScalar;

pub(crate) struct SvdBuffers<'a, T> {
    pub matrix: &'a mut [T],
    pub right: &'a mut [T],
    pub singular: &'a mut [T],
    pub left: &'a mut [T],
    pub scratch: &'a mut [T],
}

pub(crate) fn decompose_svd<T: FloatScalar>(
    buffers: SvdBuffers<'_, T>,
    shape: (usize, usize),
    maximum_sweeps: usize,
    tolerance: T,
) -> Result<SpectralDiagnostics<T>, SpectralError> {
    let (rows, columns) = shape;
    let SvdBuffers {
        matrix,
        right,
        singular,
        left,
        scratch,
    } = buffers;
    let thin = rows.min(columns);
    if rows == 0
        || columns == 0
        || rows.checked_mul(columns) != Some(matrix.len())
        || columns.checked_mul(columns) != Some(right.len())
        || singular.len() != columns
        || rows.checked_mul(thin) != Some(left.len())
        || scratch.len() != rows
    {
        return Err(SpectralError::DimensionMismatch);
    }
    let (scale, effective, epsilon) = common::prepare(matrix, maximum_sweeps, tolerance)?;
    common::identity(right, columns);
    let mut discarded = T::zero();
    let mut sweeps = 0;
    let mut residual = correlation(matrix, rows, columns);
    for sweep in 0..maximum_sweeps {
        if residual <= effective {
            break;
        }
        sweeps = sweep + 1;
        let maximum_norm = (0..columns)
            .map(|c| column_norm(matrix, rows, columns, c))
            .fold(T::zero(), |a, b| a.max(b));
        for first in 0..columns {
            for second in first + 1..columns {
                let a = column_norm(matrix, rows, columns, first);
                let b = column_norm(matrix, rows, columns, second);
                if a == T::zero() || b == T::zero() {
                    continue;
                }
                let dot = normalized_dot(matrix, rows, columns, first, second, a, b);
                if dot.abs() <= effective {
                    continue;
                }
                // 只丢弃机器舍入量级且仍相关的残列；独立微小奇异方向不按全局阈值删掉。
                if a.min(b) <= maximum_norm * epsilon * T::from_f32(4.0) {
                    let column = if a < b { first } else { second };
                    discarded = discarded + a.min(b);
                    for row in 0..rows {
                        matrix[row * columns + column] = T::zero();
                    }
                    continue;
                }
                let largest = a.max(b);
                let x = a / largest;
                let y = b / largest;
                let gamma = x * y * dot;
                if gamma == T::zero() {
                    return Err(SpectralError::NumericalRange);
                }
                let (c, s) = common::rotation(x * x, y * y, gamma);
                common::rotate_columns(matrix, columns, first, second, c, s);
                common::rotate_columns(right, columns, first, second, c, s);
            }
        }
        residual = correlation(matrix, rows, columns);
    }
    for (column, value) in singular.iter_mut().enumerate() {
        *value = column_norm(matrix, rows, columns, column);
    }
    // 原地同时排序数据列/V列/谱，避免固定实现交换置换却比较旧索引的错误。
    for first in 0..columns {
        let mut largest = first;
        for next in first + 1..columns {
            if singular[next] > singular[largest] {
                largest = next;
            }
        }
        if largest != first {
            singular.swap(first, largest);
            swap_columns(matrix, columns, first, largest);
            swap_columns(right, columns, first, largest);
        }
    }
    left.fill(T::zero());
    for column in 0..thin {
        if singular[column] > T::zero() {
            for row in 0..rows {
                left[row * thin + column] = matrix[row * columns + column] / singular[column];
            }
        }
    }
    basis::complete(left, rows, thin, singular, scratch)?;
    for value in singular {
        let restored = *value * scale;
        if !is_finite(restored) || (*value != T::zero() && restored == T::zero()) {
            return Err(SpectralError::NumericalRange);
        }
        *value = restored;
    }
    let discarded_column_norm_sum = discarded * scale;
    if !is_finite(discarded_column_norm_sum) {
        return Err(SpectralError::NumericalRange);
    }
    Ok(SpectralDiagnostics {
        sweeps,
        converged: residual <= effective,
        requested_relative_tolerance: tolerance,
        effective_relative_tolerance: effective,
        residual,
        discarded_column_norm_sum,
    })
}

fn column_norm<T: FloatScalar>(a: &[T], rows: usize, columns: usize, column: usize) -> T {
    common::norm((0..rows).map(|row| a[row * columns + column]))
}
fn normalized_dot<T: FloatScalar>(
    a: &[T],
    rows: usize,
    columns: usize,
    first: usize,
    second: usize,
    left: T,
    right: T,
) -> T {
    common::sum(
        (0..rows)
            .map(|row| (a[row * columns + first] / left) * (a[row * columns + second] / right)),
    )
    .clamp(T::zero() - T::one(), T::one())
}
fn correlation<T: FloatScalar>(a: &[T], rows: usize, columns: usize) -> T {
    let mut maximum = T::zero();
    for first in 0..columns {
        let left = column_norm(a, rows, columns, first);
        if left == T::zero() {
            continue;
        }
        for second in first + 1..columns {
            let right = column_norm(a, rows, columns, second);
            if right > T::zero() {
                maximum =
                    maximum.max(normalized_dot(a, rows, columns, first, second, left, right).abs());
            }
        }
    }
    maximum
}
fn swap_columns<T>(a: &mut [T], columns: usize, first: usize, second: usize) {
    for row in a.chunks_exact_mut(columns) {
        row.swap(first, second);
    }
}
