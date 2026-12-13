//! 各几何构造共用坐标包围；不是作者点，不授权拓扑身份。
use rcmg_core::XY;
use rcmg_scalar::{Expansion64, Interval64};

/// 舍入构造位置及真实代数坐标包围，长度m。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ConstructedPoint2 {
    /// 坐标区间中点估计，不是精确代数点。
    pub point_m: XY<f64>,
    /// 同一个真实点的XY包围。
    pub bounds_m: [Interval64; 2],
    /// 是否使用Expansion64精化路径。
    pub used_exact_path: bool,
}
pub(super) fn from_bounds(
    bounds_m: [Interval64; 2],
    used_exact_path: bool,
) -> Option<ConstructedPoint2> {
    bounds_m
        .iter()
        .all(|b| b.lower().is_finite() && b.upper().is_finite())
        .then(|| ConstructedPoint2 {
            point_m: XY::new(bounds_m[0].midpoint(), bounds_m[1].midpoint()),
            bounds_m,
            used_exact_path,
        })
}
pub(super) fn bound(value: &Expansion64) -> Interval64 {
    value
        .components()
        .iter()
        .fold(Interval64::point(0.).expect("有限常量"), |a, &v| {
            a + Interval64::point(v).expect("已验证算术域")
        })
}

// 只在乘积全部有效位仍可精确表示时检查有理数是否恰为binary64；
// 不能让下溢残差变0后错误宣称点区间。其它情况保守返回普通向外舍入。
pub(super) fn ratio(n: &Expansion64, d: &Expansion64, scale: f64) -> Option<Interval64> {
    let point = |x| Interval64::point(x).expect("认证域有限数");
    let q = n.estimate() / d.estimate();
    let safe_product = q.is_finite()
        && (q == 0.
            || d.components().iter().all(|&c| {
                c == 0.
                    || super::lowest_bit_exponent(c)
                        .zip(super::lowest_bit_exponent(q))
                        .is_some_and(|(a, b)| {
                            a + b >= -960 && upper_exponent(c) + upper_exponent(q) < 900
                        })
            }));
    if safe_product && n.sub(&d.mul(&Expansion64::scalar(q))).sign() == 0 {
        let world = q / scale;
        if world.is_finite() && world * scale == q {
            return Some(point(world));
        }
    }
    bound(n)
        .div_outward(bound(d))
        .ok()?
        .div_outward(point(scale))
        .ok()
}
fn upper_exponent(x: f64) -> i32 {
    (((x.to_bits() >> 52) & 0x7ff) as i32) - 1022
}
