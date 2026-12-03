//! 有限中点域的三角包络：小域Taylor严格余项、向外倍角与1-Lipschitz扩张。
use super::Interval64 as Interval;

impl Interval {
    /// 返回完整实数区间的 `(sin, cos)` 保守包络，不调用系统或libm三角函数。
    ///
    /// 输入须有限且中点绝对值不超过16弧度；否则返回None表示未知。
    /// 小区间随跨度收紧；宽区间可能返回[-1,1]，不承诺最紧界。
    /// 固定最多7次半角/倍角，常量空间、无分配；只使用原向外算术。
    /// 包络针对数学函数，不是其他求值器的舍入/误差认证。
    pub fn sin_cos_outward(self) -> Option<(Self, Self)> {
        if !self.lower().is_finite() || !self.upper().is_finite() {
            return None;
        }
        let middle = self.midpoint();
        if middle.abs() > 16. {
            return None;
        }
        if self.lower() == 0. && self.upper() == 0. {
            return Some((point(0.), point(1.)));
        }
        // 中点即使因次正规舍入略偏离输入，也由向外差值重新计算半径覆盖。
        let delta = self - point(middle);
        let radius = delta.lower().abs().max(delta.upper().abs());
        let unit = Self::new(-1., 1.).ok()?;
        if radius >= 2. {
            return Some((unit, unit));
        }
        let (sin, cos) = point_sin_cos(middle)?;
        // |sin'(x)|、|cos'(x)|<=1；不依赖采样、极值枚举或π的浮点近似。
        Some((
            sin.inflate(radius).ok()?.intersection(unit)?,
            cos.inflate(radius).ok()?.intersection(unit)?,
        ))
    }
}

fn point_sin_cos(value: f64) -> Option<(Interval, Interval)> {
    if value == 0. {
        return Some((point(0.), point(1.)));
    }
    let mut reduced = point(value);
    let mut magnitude = value.abs();
    let mut halvings = 0;
    while magnitude > 0.125 {
        reduced = reduced * point(0.5);
        magnitude *= 0.5;
        halvings += 1;
    }
    let mut sin = polynomial(reduced, false)?;
    let mut cos = polynomial(reduced, true)?;
    let unit = Interval::new(-1., 1.).ok()?;
    for _ in 0..halvings {
        let next_sin = point(2.) * sin * cos;
        let next_cos = cos.square() - sin.square();
        sin = next_sin.intersection(unit)?;
        cos = next_cos.intersection(unit)?;
    }
    Some((sin, cos))
}

/// sin取至13次（14次系数为零），cos取至14次（15次系数为零）。
/// Lagrange余项分别不超过|x|^15/15!、|x|^16/16!，全由向外递推包住。
fn polynomial(x: Interval, cosine: bool) -> Option<Interval> {
    let negative_square = point(0.) - x.square();
    let mut term = if cosine { point(1.) } else { x };
    let mut sum = term;
    let count = if cosine { 7 } else { 6 };
    for index in 1..=count + 1 {
        let high = if cosine { 2 * index } else { 2 * index + 1 };
        // 最大分母16*15，是精确可表示的整数；倒数/乘积由原区间除法向外。
        term = (term * negative_square)
            .div_outward(point(f64::from(high * (high - 1))))
            .ok()?;
        if index <= count {
            sum = sum + term;
        }
    }
    let remainder = term.lower().abs().max(term.upper().abs());
    sum.inflate(remainder).ok()
}

fn point(value: f64) -> Interval {
    Interval::point(value).expect("固定常数或调用前已证有限的中间值")
}
