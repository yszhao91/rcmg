//! Interval64包围与精确比较oracle到f32的唯一最近值/恰中点取偶裁决。
use crate::Interval64;
use core::cmp::Ordering;

/// f32报告舍入无法取得资格；不允许把oracle失败当相等。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum F32RoundError {
    /// 原f64区间含无穷边界。
    NonFiniteBounds,
    /// f32表示、相邻界或精确oracle不足以证明正确舍入。
    Uncertain,
}

/// 由真实值的有限区间及精确比较oracle返回最近f32，恰中点取偶；不取区间中点猜值。
///
/// oracle必须比较同一真实值与给定有限f64阈值，可收到0或相邻f32的精确中点；错误原样返回。
/// 相同RN位型快路不访问oracle；精确零可突破非相邻界限制，非零宽界必须明确拒绝。
/// oracle证实的数学零规范为+0，负下溢保-0；作者端点/同位型常量bit政策留调用者Owner。
/// 本核无堆分配、静态分派；调用者可懒构造并缓存同一次精确证据。
pub fn round_interval_f32_with_cmp(
    interval: Interval64,
    mut exact_cmp: impl FnMut(f64) -> Result<Ordering, F32RoundError>,
) -> Result<f32, F32RoundError> {
    if !interval.lower().is_finite() || !interval.upper().is_finite() {
        return Err(F32RoundError::NonFiniteBounds);
    }
    let lo = interval.lower() as f32;
    let hi = interval.upper() as f32;
    if !lo.is_finite() || !hi.is_finite() {
        return Err(F32RoundError::Uncertain);
    }
    if lo.to_bits() == hi.to_bits() {
        return Ok(lo);
    }
    let negative = if interval.contains_zero() {
        match exact_cmp(0.)? {
            Ordering::Equal => return Ok(0.),
            Ordering::Less => true,
            Ordering::Greater => false,
        }
    } else {
        interval.upper() < 0.
    };
    if lo == hi {
        return Ok(if negative { -0. } else { 0. });
    }
    if lo.next_up() != hi {
        return Err(F32RoundError::Uncertain);
    }
    // 相邻有限f32的中点能被f64精确表达；这里只创建比较阈值，不用它估计真实值。
    let midpoint = (f64::from(lo) + f64::from(hi)) * 0.5;
    let rounded = match exact_cmp(midpoint)? {
        Ordering::Less => lo,
        Ordering::Greater => hi,
        Ordering::Equal if lo.to_bits() & 1 == 0 => lo,
        Ordering::Equal => hi,
    };
    Ok(if rounded == 0. && negative {
        -0.
    } else {
        rounded
    })
}

#[cfg(test)]
mod tests;
