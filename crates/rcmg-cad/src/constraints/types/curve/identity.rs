//! 仅凭符号同值或精确参数对应认证完整区间；不投影舍入世界端点。

use super::ParametricCurve;
use rcmg_scalar::Expansion64;

pub(super) fn coincident_interval(
    first: &ParametricCurve,
    second: &ParametricCurve,
    range: (f32, f32),
    other_range: (f32, f32),
    tolerance: f32,
) -> Option<bool> {
    if !tolerance.is_finite()
        || tolerance < 0.0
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

fn valid_interval(curve: &ParametricCurve, range: (f32, f32)) -> bool {
    if !curve.is_valid() || !range.0.is_finite() || !range.1.is_finite() || range.0 == range.1 {
        return false;
    }
    // 原 is_valid 逐 window 首项检查不能排除 BSpline 最后一项 Infinity。
    if let ParametricCurve::BSpline { knots, .. } = curve
        && knots.iter().any(|knot| !knot.is_finite())
    {
        return false;
    }
    let domain = curve.domain();
    domain.0.is_finite()
        && domain.1.is_finite()
        && range.0.min(range.1) >= domain.0.min(domain.1)
        && range.0.max(range.1) <= domain.0.max(domain.1)
}

fn complementary(first: f32, second: f32) -> bool {
    // Line 有效域为[0,1]，f32精确转f64；全部EFT非零量>=2^-149、幅值<=2。
    // 直接借原差/减唯一实现，不能用舍入的1-u或近似值代替精确零。
    Expansion64::difference(1.0, f64::from(first))
        .sub(&Expansion64::scalar(f64::from(second)))
        .sign()
        == 0
}
