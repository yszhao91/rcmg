//! 圆/椭圆二维和CircularArc三维共用原生周期参数；不增加角度容差。

/// 沿原二维参数曲线的f32周期合同归一化；不承诺超大角度的真实相位精度。
pub(crate) fn parameter(value: f32) -> f32 {
    value.rem_euclid(core::f32::consts::TAU)
}

/// 原CircularArc使用f32 TAU周期；不能改为数学2π或忽略跨缝的第二段。
/// 有限角度限制在2^20个原周期以内，使整数乘周期在f64中精确；超限保持未知。
/// 余数发布向外纳入f32舍入，但三角核的libm求值误差仍不属于此数学曲线证书。
pub fn parameter_intervals(range: (f32, f32)) -> Option<[Option<(f64, f64)>; 2]> {
    if !range.0.is_finite() || !range.1.is_finite() {
        return None;
    }
    let low = f64::from(range.0.min(range.1));
    let high = f64::from(range.0.max(range.1));
    let period = f64::from(core::f32::consts::TAU);
    if !low.is_finite() || !high.is_finite() || low.abs().max(high.abs()) > period * 1_048_576. {
        return None;
    }
    let first = rcmg_core::FloatScalar::floor(low / period);
    let last = rcmg_core::FloatScalar::floor(high / period);
    // 上述f32值与小整数*f32周期在f64中精确；显式复核商，禁止错误归约。
    if first * period > low
        || (first + 1.) * period <= low
        || last * period > high
        || (last + 1.) * period <= high
    {
        return None;
    }
    let start = f64::from(((low - first * period) as f32).next_down()).max(0.);
    let end = f64::from(((high - last * period) as f32).next_up()).min(period);
    if first == last {
        Some([Some((start, end)), None])
    } else if last - first == 1. {
        Some([Some((start, period)), Some((0., end))])
    } else {
        Some([Some((0., period)), None])
    }
}

#[cfg(test)]
mod tests;
