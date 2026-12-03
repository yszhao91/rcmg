//! 有限f32/f64原表示的子区间控制凸包，复用原分割遍历与向外区间算术。
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_scalar::Interval64;

use super::subdivision::split_control_polygon_into;

/// 子区间证书最多64个控制点（degree<=63），超过只保持未知，不改曲线原准入。
pub const MAX_INTERVAL_CONTROL_POINTS: usize = 64;

/// 返回完整闭区间的保守XYZ控制盒；反向范围得到同一几何界。
///
/// 输入为原生[0,1]域的有限f32/f64控制点，不接受零跨度/域外/非有限参数。
/// 工作量至多两次O(n²)分割，四个长度n的XYZ<Interval64>工作数组；先验预算后分配。
/// 界包住表示的数学子曲线，不宣称覆盖求值/jet舍入、长度或求交误差。
/// 无法给出有限界时返回None；盒过宽也不能推断曲线非退化。
pub fn interval_control_bounds<T: FloatScalar + Into<f64>>(
    controls: &[XYZ<T>],
    range: (T, T),
) -> Option<(XYZ<f64>, XYZ<f64>)> {
    if !(2..=MAX_INTERVAL_CONTROL_POINTS).contains(&controls.len())
        || !range.0.into().is_finite()
        || !range.1.into().is_finite()
        || range.0 == range.1
        || range.0.min(range.1) < T::zero()
        || range.0.max(range.1) > T::one()
        || controls.iter().any(|point| {
            !point.x.into().is_finite()
                || !point.y.into().is_finite()
                || !point.z.into().is_finite()
        })
    {
        return None;
    }
    let start = range.0.min(range.1).into();
    let end = range.0.max(range.1).into();
    let mut original: Vec<_> = controls
        .iter()
        .map(|point| XYZ {
            x: Interval64::point(point.x.into()).expect("前置已证有限"),
            y: Interval64::point(point.y.into()).expect("前置已证有限"),
            z: Interval64::point(point.z.into()).expect("前置已证有限"),
        })
        .collect();
    let mut prefix = original.clone();
    let mut right = original.clone();
    let mut scratch = original.clone();
    let end = Interval64::point(end).ok()?;
    split_control_polygon_into(&original, &mut prefix, &mut right, &mut scratch, |a, b| {
        interpolate(a, b, end)
    })
    .ok()?;
    // 原range有start<end，分母严格正；不使用epsilon、max钳位或浮点商充当精确比例。
    let ratio = Interval64::point(start).ok()?.div_outward(end).ok()?;
    split_control_polygon_into(&prefix, &mut original, &mut right, &mut scratch, |a, b| {
        interpolate(a, b, ratio)
    })
    .ok()?;
    let mut minimum = XYZ::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let mut maximum = XYZ::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for point in right {
        for (value, low, high) in [
            (point.x, &mut minimum.x, &mut maximum.x),
            (point.y, &mut minimum.y, &mut maximum.y),
            (point.z, &mut minimum.z, &mut maximum.z),
        ] {
            if !value.lower().is_finite() || !value.upper().is_finite() {
                return None;
            }
            *low = (*low).min(value.lower());
            *high = (*high).max(value.upper());
        }
    }
    Some((minimum, maximum))
}

fn interpolate(a: XYZ<Interval64>, b: XYZ<Interval64>, t: Interval64) -> XYZ<Interval64> {
    let inverse = Interval64::point(1.0).expect("固定有限数") - t;
    XYZ {
        x: a.x * inverse + b.x * t,
        y: a.y * inverse + b.y * t,
        z: a.z * inverse + b.z * t,
    }
}

#[cfg(test)]
mod tests;
