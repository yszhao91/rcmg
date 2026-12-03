//! 只为零奇异方向补正交列，不修改有效谱方向。
use super::{SpectralError, common};
use rcmg_core::FloatScalar;

pub(super) fn complete<T: FloatScalar>(
    left: &mut [T],
    rows: usize,
    columns: usize,
    singular: &[T],
    scratch: &mut [T],
) -> Result<(), SpectralError> {
    for column in 0..columns {
        if singular[column] != T::zero() {
            continue;
        }
        // 选投影最小的坐标轴，避免每个候选都做整列投影造成O(m²n)。
        let mut axis = 0;
        let mut best = T::one() + T::one();
        for row in 0..rows {
            let leverage = common::sum((0..column).map(|j| {
                let v = left[row * columns + j];
                v * v
            }));
            if leverage < best {
                best = leverage;
                axis = row;
            }
        }
        scratch.fill(T::zero());
        scratch[axis] = T::one();
        // 两遍重正交化仅作用于新增的零空间列。
        for _ in 0..2 {
            for previous in 0..column {
                let dot =
                    common::sum((0..rows).map(|row| scratch[row] * left[row * columns + previous]));
                for row in 0..rows {
                    scratch[row] = scratch[row] - dot * left[row * columns + previous];
                }
            }
        }
        let length = common::norm(scratch.iter().copied());
        if length == T::zero() {
            return Err(SpectralError::NumericalRange);
        }
        for row in 0..rows {
            left[row * columns + column] = scratch[row] / length;
        }
    }
    Ok(())
}
