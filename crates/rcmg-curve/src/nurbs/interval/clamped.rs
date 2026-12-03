//! 完整clamped单span有理Bezier的原齐次控制网区间裁剪。
use crate::bezier::split_control_polygon_into;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_scalar::Interval64 as I;

/// 调用方已验证正权/完整两端节点；只借用原表示，分割遍历唯一复用Bezier Owner。
pub(super) fn bounds<T: FloatScalar + Into<f64>>(
    controls: &[XYZ<T>],
    weights: &[T],
    domain: (f64, f64),
    range: I,
) -> Option<[I; 3]> {
    let zero = I::point(0.).ok()?;
    let one = I::point(1.).ok()?;
    let scale = weights.iter().map(|w| (*w).into()).fold(0., f64::max);
    let scaled = I::point(scale).ok()?;
    let mut points: Vec<[I; 4]> = controls
        .iter()
        .zip(weights)
        .map(|(point, weight)| {
            let weight = (*weight).into();
            let weight = if weight == scale {
                one
            } else {
                I::point(weight).ok()?.div_outward(scaled).ok()?
            };
            Some([
                I::point(point.x.into()).ok()? * weight,
                I::point(point.y.into()).ok()? * weight,
                I::point(point.z.into()).ok()? * weight,
                weight,
            ])
        })
        .collect::<Option<_>>()?;
    let mut prefix = points.clone();
    let mut right = points.clone();
    let mut scratch = points.clone();
    let relative = |parameter: f64| {
        if parameter == domain.0 {
            return Some(zero);
        }
        if parameter == domain.1 {
            return Some(one);
        }
        (I::point(parameter).ok()? - I::point(domain.0).ok()?)
            .div_outward(I::point(domain.1).ok()? - I::point(domain.0).ok()?)
            .ok()?
            .intersection(I::new(0., 1.).ok()?)
    };
    let start = relative(range.lower())?;
    let end = relative(range.upper())?;
    split_control_polygon_into(&points, &mut prefix, &mut right, &mut scratch, |a, b| {
        lerp(a, b, end)
    })
    .ok()?;
    let ratio = if range.lower() == range.upper() {
        one
    } else {
        start
            .div_outward(end)
            .ok()?
            .intersection(I::new(0., 1.).ok()?)?
    };
    split_control_polygon_into(&prefix, &mut points, &mut right, &mut scratch, |a, b| {
        lerp(a, b, ratio)
    })
    .ok()?;
    let mut result: Option<[I; 3]> = None;
    for point in right {
        if point[3].lower() <= 0. {
            return None;
        }
        let value = [
            point[0].div_outward(point[3]).ok()?,
            point[1].div_outward(point[3]).ok()?,
            point[2].div_outward(point[3]).ok()?,
        ];
        result = Some(match result {
            None => value,
            Some(old) => [0, 1, 2].map(|i| old[i].hull(value[i])),
        });
    }
    result.filter(|values| {
        values
            .iter()
            .all(|v| v.lower().is_finite() && v.upper().is_finite())
    })
}

fn lerp(a: [I; 4], b: [I; 4], parameter: I) -> [I; 4] {
    let complement = I::point(1.).expect("固定有限数") - parameter;
    [0, 1, 2, 3].map(|i| a[i] * complement + b[i] * parameter)
}
