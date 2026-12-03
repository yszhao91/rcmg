//! 投影 p-curve 的可表示、严格单调种子参数。

extern crate alloc;

use alloc::vec::Vec;

const SEED_INTERVALS: usize = 16;

/// 在 `f32` 可表示能力内生成严格单调种子，并保留两个权威端点的位模式。
pub(super) fn projection_seed_parameters(range: (f32, f32)) -> Vec<f32> {
    let ascending = range.1 > range.0;
    let mut result = Vec::with_capacity(SEED_INTERVALS + 1);
    result.push(range.0);
    for index in 1..SEED_INTERVALS {
        let fraction = index as f32 / SEED_INTERVALS as f32;
        let parameter = range.0 + (range.1 - range.0) * fraction;
        let previous = result[result.len() - 1];
        let strictly_between = if ascending {
            parameter > previous && parameter < range.1
        } else {
            parameter < previous && parameter > range.1
        };
        if strictly_between {
            result.push(parameter);
        }
    }
    result.push(range.1);
    result
}

#[cfg(test)]
mod tests {
    use super::projection_seed_parameters;

    #[test]
    fn narrow_forward_range_has_strict_seeds_and_exact_endpoints() {
        let start = 6.190_843_f32;
        let end = f32::from_bits(start.to_bits() + 4);
        let parameters = projection_seed_parameters((start, end));

        assert_eq!(parameters.first().copied(), Some(start));
        assert_eq!(parameters.last().copied(), Some(end));
        assert!(parameters.windows(2).all(|pair| pair[0] < pair[1]));
    }

    #[test]
    fn narrow_reverse_range_has_strict_seeds_and_exact_endpoints() {
        let end = 6.190_843_f32;
        let start = f32::from_bits(end.to_bits() + 4);
        let parameters = projection_seed_parameters((start, end));

        assert_eq!(parameters.first().copied(), Some(start));
        assert_eq!(parameters.last().copied(), Some(end));
        assert!(parameters.windows(2).all(|pair| pair[0] > pair[1]));
    }
}
