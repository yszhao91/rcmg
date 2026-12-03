//! 仅认证原表示可证明的完整区间；不以端点/四分样点相等推断常量。
use super::ParametricCurve;
use rcmg_scalar::Expansion64;

pub(super) fn is_degenerate(
    curve: &ParametricCurve,
    range: (f32, f32),
    tolerance: f32,
) -> Option<bool> {
    // malformed B-Spline的domain会索引节点；先走原表示合法性，不能在checked策略中panic。
    if matches!(curve, ParametricCurve::BSpline { .. }) && !curve.is_valid() {
        return None;
    }
    let domain = curve.domain();
    if !tolerance.is_finite()
        || tolerance <= 0.0
        || !range.0.is_finite()
        || !range.1.is_finite()
        || range.0 == range.1
        || !domain.0.is_finite()
        || !domain.1.is_finite()
        || range.0.min(range.1) < domain.0.min(domain.1)
        || range.0.max(range.1) > domain.0.max(domain.1)
    {
        return None;
    }
    match curve {
        ParametricCurve::Line { start, end } => {
            if [start.x, start.y, end.x, end.y]
                .into_iter()
                .any(|v| !v.is_finite())
            {
                return None;
            }
            // 原Line域[0,1]；有限f32转f64无损。两坐标差乘参数跨度再平方，
            // 数量级位于f64正常数安全范围，复用原EFT而非舍入的长度阈值。
            let span = Expansion64::difference(f64::from(range.1), f64::from(range.0));
            let x = Expansion64::difference(f64::from(end.x), f64::from(start.x)).mul(&span);
            let y = Expansion64::difference(f64::from(end.y), f64::from(start.y)).mul(&span);
            let radius = Expansion64::scalar(f64::from(tolerance));
            let sign = x.mul(&x).add(&y.mul(&y)).sub(&radius.mul(&radius)).sign();
            Some(sign <= 0)
        }
        ParametricCurve::Bezier { control_points } if curve.is_valid() => {
            let first = control_points.first()?;
            if control_points
                .iter()
                .all(|p| p.x == first.x && p.y == first.y)
            {
                return Some(true); // 保原XY恒定快路；有限z不属于二维尺寸。
            }
            let (minimum, maximum) =
                rcmg_curve::bezier::interval_control_bounds(control_points, range)?;
            // 子区间界是一般f64向外端点，不套仅已证f32升f64指数域的EFT平方。
            // 宽度/平方/和取向外上界，原f32容差平方取下界；跨阈值保持未知。
            let point = |value| rcmg_scalar::Interval64::point(value).ok();
            let x = point(maximum.x)? - point(minimum.x)?;
            let y = point(maximum.y)? - point(minimum.y)?;
            let distance_squared = x.square() + y.square();
            let tolerance_squared = point(f64::from(tolerance))?.square();
            (distance_squared.upper() <= tolerance_squared.lower()).then_some(true)
        }
        ParametricCurve::BSpline {
            degree,
            control_points,
            knots,
            weights,
            closed,
        } => {
            let (mut minimum, mut maximum) = rcmg_curve::nurbs::interval_control_bounds(
                control_points,
                weights,
                knots,
                *degree,
                range,
            )?;
            // 原周期求值在合法domain end处也回到start；只在跨该端点时并入真实原策略值。
            if *closed && range.0.max(range.1) == domain.1 {
                let endpoint = curve.point_at(domain.0);
                if !endpoint.x.is_finite() || !endpoint.y.is_finite() {
                    return None;
                }
                minimum.x = minimum.x.min(endpoint.x);
                minimum.y = minimum.y.min(endpoint.y);
                maximum.x = maximum.x.max(endpoint.x);
                maximum.y = maximum.y.max(endpoint.y);
            }
            let x = Expansion64::difference(f64::from(maximum.x), f64::from(minimum.x));
            let y = Expansion64::difference(f64::from(maximum.y), f64::from(minimum.y));
            let radius = Expansion64::scalar(f64::from(tolerance));
            // 正权完整局部控制凸包的XY盒对角界；超界不等于真实非退化，仍保None。
            (x.mul(&x).add(&y.mul(&y)).sub(&radius.mul(&radius)).sign() <= 0).then_some(true)
        }
        ParametricCurve::CircularArc { .. } if curve.is_valid() => {
            // 复用point_at唯一显式端点plateau；普通微弧没有完整界则仍未知。
            let first = super::super::endpoint::arc_endpoint(range.0);
            (first.is_some() && first == super::super::endpoint::arc_endpoint(range.1))
                .then_some(true)
        }
        _ => None,
    }
}
