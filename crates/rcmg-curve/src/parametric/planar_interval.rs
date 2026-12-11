//! 仅认证原表示可证明的完整区间；不以端点/四分样点相等推断常量。
use super::ParametricCurve;
use crate::scalar::is_finite;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_scalar::{Expansion64, Interval64};

pub(super) fn is_degenerate<T: FloatScalar>(
    curve: &ParametricCurve<T>,
    range: (T, T),
    tolerance: T,
) -> Option<bool> {
    // 所有来源先校验，不能因XY恒定而给非有限Z或畸形节点发证。
    if !curve.is_valid() {
        return None;
    }
    let domain = curve.domain();
    if !is_finite(tolerance)
        || tolerance <= T::zero()
        || !is_finite(range.0)
        || !is_finite(range.1)
        || range.0 == range.1
        || !is_finite(domain.0)
        || !is_finite(domain.1)
        || range.0.min(range.1) < domain.0.min(domain.1)
        || range.0.max(range.1) > domain.0.max(domain.1)
    {
        return None;
    }
    match curve {
        ParametricCurve::Line { start, end } => {
            if start.x == end.x && start.y == end.y {
                return Some(true);
            }
            let exact_domain = T::precision_bits() == f32::MANTISSA_DIGITS
                || exact_line_domain([
                    start.x.value(),
                    start.y.value(),
                    end.x.value(),
                    end.y.value(),
                    range.0.value(),
                    range.1.value(),
                    tolerance.value(),
                ]);
            if exact_domain {
                // 保原f32指数域；f64仅在已证的四因子运算域用同一EFT，阈值不猜测。
                let span = Expansion64::difference(range.1.value(), range.0.value());
                let x = Expansion64::difference(end.x.value(), start.x.value()).mul(&span);
                let y = Expansion64::difference(end.y.value(), start.y.value()).mul(&span);
                return Some(exact_within(x, y, tolerance.value()));
            }
            let point = |x| Interval64::point(x).ok();
            let span = point(range.1.value())? - point(range.0.value())?;
            let x = (point(end.x.value())? - point(start.x.value())?) * span;
            let y = (point(end.y.value())? - point(start.y.value())?) * span;
            let squared = normalized_squared(x, y, tolerance.value())?;
            if squared.upper() <= 1.0 {
                Some(true)
            } else if squared.lower() > 1.0 {
                Some(false)
            } else {
                None
            }
        }
        ParametricCurve::Bezier { control_points } => {
            let first = control_points.first()?;
            if control_points
                .iter()
                .all(|p| p.x == first.x && p.y == first.y)
            {
                return Some(true); // 保原XY恒定快路；有限z不属于二维尺寸。
            }
            let (minimum, maximum) = crate::bezier::interval_control_bounds(control_points, range)?;
            if T::precision_bits() == f32::MANTISSA_DIGITS {
                // 保原f32证书的区间平方政策，不将一般f64端点套EFT安全指数域。
                let point = |x| Interval64::point(x).ok();
                let x = point(maximum.x)? - point(minimum.x)?;
                let y = point(maximum.y)? - point(minimum.y)?;
                return ((x.square() + y.square()).upper()
                    <= point(tolerance.value())?.square().lower())
                .then_some(true);
            }
            box_within(minimum, maximum, tolerance.value())
        }
        ParametricCurve::BSpline {
            degree,
            control_points,
            knots,
            weights,
            closed,
        } => {
            let (mut minimum, mut maximum) = crate::nurbs::interval_control_bounds(
                control_points,
                weights,
                knots,
                *degree,
                range,
            )?;
            // 原周期求值在合法domain end处也回到start；只在跨该端点时并入真实原策略值。
            if *closed && range.0.max(range.1) == domain.1 {
                let endpoint = curve.point_at(domain.0);
                if !is_finite(endpoint.x) || !is_finite(endpoint.y) {
                    return None;
                }
                minimum.x = minimum.x.min(endpoint.x);
                minimum.y = minimum.y.min(endpoint.y);
                maximum.x = maximum.x.max(endpoint.x);
                maximum.y = maximum.y.max(endpoint.y);
            }
            if T::precision_bits() == f32::MANTISSA_DIGITS {
                let x = Expansion64::difference(maximum.x.value(), minimum.x.value());
                let y = Expansion64::difference(maximum.y.value(), minimum.y.value());
                return exact_within(x, y, tolerance.value()).then_some(true);
            }
            let widen = |p: XYZ<T>| XYZ::new(p.x.value(), p.y.value(), p.z.value());
            box_within(widen(minimum), widen(maximum), tolerance.value())
        }
        ParametricCurve::CircularArc { .. } => {
            // 复用point_at唯一显式端点plateau；普通微弧没有完整界则仍未知。
            let first = super::endpoint::arc_endpoint(range.0);
            (first.is_some() && first == super::endpoint::arc_endpoint(range.1)).then_some(true)
        }
        _ => None,
    }
}

// 仅已证指数域调用：原f32控制域或经过exact_line_domain的f64，平方无上下溢。
fn exact_within(x: Expansion64, y: Expansion64, tolerance: f64) -> bool {
    let r = Expansion64::scalar(tolerance);
    x.mul(&x).add(&y.mul(&y)).sub(&r.mul(&r)).sign() <= 0
}
// 本谓词最多四个原量相乘：差×参数差再平方。原量为0或2^-100..2^100时，
// 精确二进制格最小2^-608，最大量级<=2^203；splitter中间量也不溢出。
// 因而原Expansion64无上下溢；范围外仍走区间，不抬高容差或拒绝来源。
fn exact_line_domain(values: [f64; 7]) -> bool {
    const MIN: f64 = f64::from_bits(923_u64 << 52);
    const MAX: f64 = f64::from_bits(1123_u64 << 52);
    values
        .into_iter()
        .all(|x| x == 0.0 || (MIN..=MAX).contains(&x.abs()))
}
// 正容差归一化避免直接tolerance²溢出/下溢。区间不定时不能猜布尔结果。
fn normalized_squared(x: Interval64, y: Interval64, tolerance: f64) -> Option<Interval64> {
    let r = Interval64::point(tolerance).ok()?;
    let x = x.div_outward(r).ok()?;
    let y = y.div_outward(r).ok()?;
    Some(x.square() + y.square())
}
fn box_within(minimum: XYZ<f64>, maximum: XYZ<f64>, tolerance: f64) -> Option<bool> {
    if minimum.x == maximum.x && minimum.y == maximum.y {
        return Some(true);
    }
    let point = |x| Interval64::point(x).ok();
    let squared = normalized_squared(
        point(maximum.x)? - point(minimum.x)?,
        point(maximum.y)? - point(minimum.y)?,
        tolerance,
    )?;
    (squared.upper() <= 1.0).then_some(true)
}
