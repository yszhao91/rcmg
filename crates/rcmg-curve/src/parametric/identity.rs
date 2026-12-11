//! 仅凭符号同值或精确参数对应认证完整区间；不投影舍入世界端点。

use super::ParametricCurve;
use crate::scalar::is_finite;
use rcmg_core::FloatScalar;
use rcmg_scalar::Expansion64;

pub(super) fn coincident_interval<T: FloatScalar>(
    first: &ParametricCurve<T>,
    second: &ParametricCurve<T>,
    range: (T, T),
    other_range: (T, T),
    tolerance: T,
) -> Option<bool> {
    if !is_finite(tolerance)
        || tolerance < T::zero()
        || !valid_interval(first, range)
        || !valid_interval(second, other_range)
    {
        return None;
    }
    if first == second && (range == other_range || range == (other_range.1, other_range.0)) {
        return Some(true);
    }
    if let (ParametricCurve::Line { start: a, end: b }, ParametricCurve::Line { start: c, end: d }) =
        (first, second)
        && a == d
        && b == c
        && ((complementary(range.0, other_range.0) && complementary(range.1, other_range.1))
            || (complementary(range.0, other_range.1) && complementary(range.1, other_range.0)))
    {
        return Some(true);
    }
    // 其他表示/区间均未认证，包括共线、近端点和投影后端点相同。
    None
}

fn valid_interval<T: FloatScalar>(curve: &ParametricCurve<T>, range: (T, T)) -> bool {
    if !curve.is_valid() || !is_finite(range.0) || !is_finite(range.1) || range.0 == range.1 {
        return false;
    }
    let domain = curve.domain();
    is_finite(domain.0)
        && is_finite(domain.1)
        && range.0.min(range.1) >= domain.0.min(domain.1)
        && range.0.max(range.1) <= domain.0.max(domain.1)
}

fn complementary<T: FloatScalar>(first: T, second: T) -> bool {
    // Line参数均在[0,1]；原生f32/f64无损为f64，只有加减、幅值<=2。
    // 精确结果仍为2^-1074整数倍，含渐进下溢；不引入可能下溢的EFT乘法。
    // 直接借原差/减唯一实现，不能用舍入的1-u或近似值代替精确零。
    Expansion64::difference(1.0, first.value())
        .sub(&Expansion64::scalar(second.value()))
        .sign()
        == 0
}
