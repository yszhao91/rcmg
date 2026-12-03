//! 曲线算法共享的标量数值分类。

use rcmg_core::FloatScalar;

/// 判断通用浮点标量是否为有限值。
///
/// `FloatScalar` 没有暴露具体类型转换或位级分类，因此这里使用该 trait 的
/// IEEE 风格除法与偏序语义：有限值的绝对值严格小于正无穷，而 `NaN` 的
/// 任意有序比较均为假。该实现不会把有限的 `f64` 截断到 `f32` 的数值范围。
#[inline]
pub(crate) fn is_finite<T: FloatScalar>(value: T) -> bool {
    let infinity = T::ONE / T::ZERO;
    value.abs() < infinity
}

#[cfg(test)]
mod tests {
    use super::is_finite;

    #[test]
    fn classifies_f32_boundaries() {
        assert!(is_finite(0.0_f32));
        assert!(is_finite(-0.0_f32));
        assert!(is_finite(f32::MAX));
        assert!(is_finite(f32::MIN));
        assert!(is_finite(f32::MIN_POSITIVE));
        assert!(!is_finite(f32::NAN));
        assert!(!is_finite(f32::INFINITY));
        assert!(!is_finite(f32::NEG_INFINITY));
    }

    #[test]
    fn classifies_f64_beyond_f32_range() {
        assert!(is_finite(0.0_f64));
        assert!(is_finite(f64::MAX));
        assert!(is_finite(f64::MIN));
        assert!(is_finite(f64::MIN_POSITIVE));
        assert!(is_finite((f32::MAX as f64) * 2.0));
        assert!(!is_finite(f64::NAN));
        assert!(!is_finite(f64::INFINITY));
        assert!(!is_finite(f64::NEG_INFINITY));
    }
}
