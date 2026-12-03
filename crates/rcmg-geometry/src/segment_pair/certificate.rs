//! 对同一次候选参数签发凸目标的支持超平面下界与可行点上界。

use rcmg_core::XYZ;
use rcmg_scalar::Interval64;

use super::{SegmentClosestPair, SegmentPairError};

type Vector = [Interval64; 3];

pub(super) fn bound(
    endpoints: [XYZ<f64>; 4],
    pair: &SegmentClosestPair<f64>,
) -> Result<(Interval64, f64), SegmentPairError> {
    let [a0, a1, b0, b1] = endpoints.map(vector);
    let [s, t] = pair.parameters;
    let on_a = add(scale(a0, point(1.0) - point(s)), scale(a1, point(s)));
    let on_b = add(scale(b0, point(1.0) - point(t)), scale(b1, point(t)));
    let delta = sub(on_a, on_b);
    let squared = delta
        .into_iter()
        .fold(point(0.0), |sum, x| sum + x.square());
    let derivative_a = dot(sub(a1, a0), delta) * point(2.0);
    let derivative_b = dot(sub(b1, b0), delta) * point(-2.0);
    // 凸函数 f(y)>=f(x)+grad(f(x))·(y-x)，对参数方形取线性最小值。
    // 端点/平行/退化都适用，不依赖求根分支是否有良好条件数。
    let lower = squared + linear_minimum(derivative_a, s) + linear_minimum(derivative_b, t);
    let low = lower.lower().max(0.0);
    let high = squared.upper();
    if !lower.lower().is_finite() || !low.is_finite() || !high.is_finite() || high < low {
        return Err(SegmentPairError::NumericRange);
    }
    let mut error = point(0.0);
    for (coordinates, returned) in [on_a, on_b].into_iter().zip(pair.points) {
        for (exact, rounded) in coordinates
            .into_iter()
            .zip([returned.x, returned.y, returned.z])
        {
            let difference = exact - point(rounded);
            let upper = difference.lower().abs().max(difference.upper().abs());
            error = error.hull(point(upper));
        }
    }
    if !error.upper().is_finite() {
        return Err(SegmentPairError::NumericRange);
    }
    Ok((
        Interval64::new(low, high).map_err(|_| SegmentPairError::NumericRange)?,
        error.upper(),
    ))
}

fn linear_minimum(derivative: Interval64, parameter: f64) -> Interval64 {
    let from_zero = derivative * (point(0.0) - point(parameter));
    let from_one = derivative * (point(1.0) - point(parameter));
    from_zero.hull(from_one).hull(point(0.0))
}

fn point(value: f64) -> Interval64 {
    // 所有调用由已验证有限端点、有限参数或固定常量构成。
    Interval64::point(value).expect("内部区间端点已验证有限")
}

fn vector(value: XYZ<f64>) -> Vector {
    [point(value.x), point(value.y), point(value.z)]
}

fn add(a: Vector, b: Vector) -> Vector {
    core::array::from_fn(|i| a[i] + b[i])
}

fn sub(a: Vector, b: Vector) -> Vector {
    core::array::from_fn(|i| a[i] - b[i])
}

fn scale(a: Vector, factor: Interval64) -> Vector {
    a.map(|x| x * factor)
}

fn dot(a: Vector, b: Vector) -> Interval64 {
    (0..3).fold(point(0.0), |sum, i| sum + a[i] * b[i])
}
