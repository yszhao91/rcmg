//! B-Rep 切边结果的原生参数区间身份比较。

/// 参数区间只允许有限浮点搬运误差，禁止混用三维几何容差。
use crate::exact_numeric_tolerance::same_parameter_ulp;

pub(super) fn matches(first: (f32, f32), second: (f32, f32)) -> bool {
    (same_parameter(first.0, second.0) && same_parameter(first.1, second.1))
        || (same_parameter(first.0, second.1) && same_parameter(first.1, second.0))
}

fn same_parameter(first: f32, second: f32) -> bool {
    same_parameter_ulp(first, second, 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_and_reversed_ranges_keep_identity() {
        assert!(matches((0.25, 0.75), (0.25, 0.75)));
        assert!(matches((0.25, 0.75), (0.75, 0.25)));
    }

    #[test]
    fn adjacent_micro_intervals_do_not_alias_through_geometric_tolerance() {
        assert!(!matches((6.190_8, 6.190_802), (6.190_802, 6.190_806)));
    }
}
