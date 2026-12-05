//! 圆/椭圆二维和CircularArc三维共用原生周期参数；不增加角度容差。

/// 沿原二维参数曲线的f32周期合同归一化；不承诺超大角度的真实相位精度。
pub(crate) fn parameter(value: f32) -> f32 {
    value.rem_euclid(core::f32::consts::TAU)
}

/// 原CircularArc使用f32 TAU周期；不能改为数学2π或忽略跨缝的第二段。
/// 有限角度限制在2^20个原周期以内，使整数乘周期在f64中精确；超限保持未知。
/// 余数发布向外纳入f32舍入，但三角核的libm求值误差仍不属于此数学曲线证书。
pub fn parameter_intervals(range: (f32, f32)) -> Option<[Option<(f64, f64)>; 2]> {
    parameter_intervals_with_rounding((f64::from(range.0), f64::from(range.1)), |value, lower| {
        f64::from(if lower {
            (value as f32).next_down()
        } else {
            (value as f32).next_up()
        })
    })
}

/// 宽求值沿用原f32 TAU的原生周期身份；只提升参数和算术，不替换为另一套2π。
pub fn parameter_f64(value: f64) -> f64 {
    value.rem_euclid(f64::from(core::f32::consts::TAU))
}

/// 连续f64参数求值的保守归约域；不再把细分端点量化回f32网格。
/// 保留跨缝两段及原有限周期预算；它不宣称包围旧f32求值的舍入。
pub fn parameter_intervals_f64(range: (f64, f64)) -> Option<[Option<(f64, f64)>; 2]> {
    parameter_intervals_with_rounding(range, |value, lower| {
        if lower {
            value.next_down()
        } else {
            value.next_up()
        }
    })
}

fn parameter_intervals_with_rounding(
    range: (f64, f64),
    round: impl Fn(f64, bool) -> f64,
) -> Option<[Option<(f64, f64)>; 2]> {
    if !range.0.is_finite() || !range.1.is_finite() {
        return None;
    }
    let low = range.0.min(range.1);
    let high = range.0.max(range.1);
    let period = f64::from(core::f32::consts::TAU);
    if !low.is_finite() || !high.is_finite() || low.abs().max(high.abs()) > period * 1_048_576. {
        return None;
    }
    // 原生首个正周期内rem_euclid就是恒等映射，没有归约舍入。
    // 额外扩一格f32会让大半径母线的保守界永远无法缩入调用方的几何预算。
    // 其它周期仍保留原来的向外余数包围，尤其不能丢掉微负数归到TAU的端点。
    if low >= 0. && high < period {
        return Some([Some((low, high)), None]);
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
    let start = round(low - first * period, true).max(0.);
    let end = round(high - last * period, false).min(period);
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
