//! 有限f32/f64原表示的子区间控制凸包，复用原分割遍历与向外区间算术。
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_scalar::Interval64;

use super::subdivision::split_control_polygon_into;

/// 子区间证书最多64个控制点（degree<=63），超过只保持未知，不改曲线原准入。
pub const MAX_INTERVAL_CONTROL_POINTS: usize = 64;

/// 返回完整闭区间的保守XYZ控制盒；反向范围得到同一几何界。
///
/// 输入为原生`[0,1]`域的有限f32/f64控制点，不接受零跨度/域外/非有限参数。
/// 完整`[0,1]`域直接取控制凸包，O(n)且不分配；子区间最多两次O(n²)分割，
/// 四个长度n的`XYZ<Interval64>`工作数组。64点预算仅限制子区间，不限制全域凸包。
/// 界包住表示的数学子曲线，不宣称覆盖求值/jet舍入、长度或求交误差。
/// 无法给出有限界时返回None；盒过宽也不能推断曲线非退化。
pub fn interval_control_bounds<T: FloatScalar>(
    controls: &[XYZ<T>],
    range: (T, T),
) -> Option<(XYZ<f64>, XYZ<f64>)> {
    if controls.len() < 2
        || !range.0.value().is_finite()
        || !range.1.value().is_finite()
        || range.0 == range.1
        || range.0.min(range.1) < T::zero()
        || range.0.max(range.1) > T::one()
    {
        return None;
    }
    let start = range.0.min(range.1).value();
    let end = range.0.max(range.1).value();
    let whole = start == 0.0 && end == 1.0;
    if !whole && controls.len() > MAX_INTERVAL_CONTROL_POINTS {
        return None;
    }
    if controls.iter().any(|point| {
        !point.x.value().is_finite() || !point.y.value().is_finite() || !point.z.value().is_finite()
    }) {
        return None;
    }
    if whole {
        // 全域Bezier位于原控制凸包内；只做有限原值选择，不需要在0/1上分割，
        // 也不会因不必要的区间乘加把有限极值扩成无穷。
        return finite_bounds(controls.iter().map(|p| {
            let value = XYZ::new(p.x.value(), p.y.value(), p.z.value());
            (value, value)
        }));
    }
    let mut original: Vec<_> = controls
        .iter()
        .map(|point| XYZ {
            x: Interval64::point(point.x.value()).expect("前置已证有限"),
            y: Interval64::point(point.y.value()).expect("前置已证有限"),
            z: Interval64::point(point.z.value()).expect("前置已证有限"),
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
    finite_bounds(right.into_iter().map(|p| {
        (
            XYZ::new(p.x.lower(), p.y.lower(), p.z.lower()),
            XYZ::new(p.x.upper(), p.y.upper(), p.z.upper()),
        )
    }))
}

fn finite_bounds(
    values: impl Iterator<Item = (XYZ<f64>, XYZ<f64>)>,
) -> Option<(XYZ<f64>, XYZ<f64>)> {
    let mut minimum = XYZ::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let mut maximum = XYZ::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut present = false;
    for (lower, upper) in values {
        for (a, b, low, high) in [
            (lower.x, upper.x, &mut minimum.x, &mut maximum.x),
            (lower.y, upper.y, &mut minimum.y, &mut maximum.y),
            (lower.z, upper.z, &mut minimum.z, &mut maximum.z),
        ] {
            if !a.is_finite() || !b.is_finite() {
                return None;
            }
            *low = (*low).min(a);
            *high = (*high).max(b);
        }
        present = true;
    }
    present.then_some((minimum, maximum))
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
