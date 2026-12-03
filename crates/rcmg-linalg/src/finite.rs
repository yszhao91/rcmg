//! 泛型浮点标量的有限值判定。

use rcmg_core::FloatScalar;

/// 判断浮点标量是否既不是 NaN，也不是正负无穷。
///
/// `FloatScalar` 当前没有暴露分类接口。对其约定的浮点实现，有限值绝对值严格小于
/// 正无穷，而 NaN 与正负无穷均不满足该关系，因此无需具体的 `f32`/`f64` 类型分派。
pub(crate) fn is_finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::one() / T::zero()
}
