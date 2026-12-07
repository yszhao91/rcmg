//! 正权NURBS的实际参数区间求值界；同一span内也随区间收缩。
use rcmg_core::{FloatScalar, XYZ};
use rcmg_scalar::Interval64 as I;

/// 对原生闭区间给出向外f64界，复用原控制界准入及唯一局部基函数递推。
/// 每次最多64阶局部基函数、4096个span、65536个控制点；超预算保持未知。
/// 不重新建曲线，不做采样包围盒；不认证浮点求值器的累计舍入。
pub fn interval_evaluation_bounds<T: FloatScalar + Into<f64>>(
    controls: &[XYZ<T>],
    weights: &[T],
    knots: &[T],
    degree: usize,
    range: (T, T),
) -> Option<(XYZ<f64>, XYZ<f64>)> {
    if degree > 63 || controls.len() > 65_536 {
        return None;
    }
    let coarse = super::interval_control_bounds(controls, weights, knots, degree, range)?;
    let low = range.0.min(range.1);
    let high = range.0.max(range.1);
    let first = crate::spline_basis::knot_span::<T, T>(controls.len(), degree, knots, low);
    let last = crate::spline_basis::knot_span::<T, T>(controls.len(), degree, knots, high);
    if last - first > 4095 {
        return None;
    }
    let mut hull: Option<[I; 3]> = None;
    for span in first..=last {
        if knots[span] == knots[span + 1] {
            continue;
        }
        let domain = I::new(
            low.max(knots[span]).into(),
            high.min(knots[span + 1]).into(),
        )
        .ok()?;
        let values = span_bounds(controls, weights, knots, degree, span, domain)?;
        hull = Some(match hull {
            None => values,
            Some(previous) => [0, 1, 2].map(|i| previous[i].hull(values[i])),
        });
    }
    let hull = hull?;
    let coarse_low = [coarse.0.x.into(), coarse.0.y.into(), coarse.0.z.into()];
    let coarse_high = [coarse.1.x.into(), coarse.1.y.into(), coarse.1.z.into()];
    // 原控制凸包也是真实证书；相交收紧避免依赖展开使常量曲线凭空变宽。
    let mut bounded = hull;
    for i in 0..3 {
        bounded[i] = hull[i].intersection(I::new(coarse_low[i], coarse_high[i]).ok()?)?;
    }
    Some((
        XYZ::new(bounded[0].lower(), bounded[1].lower(), bounded[2].lower()),
        XYZ::new(bounded[0].upper(), bounded[1].upper(), bounded[2].upper()),
    ))
}

fn span_bounds<T: FloatScalar + Into<f64>>(
    controls: &[XYZ<T>],
    weights: &[T],
    knots: &[T],
    degree: usize,
    span: usize,
    parameter: I,
) -> Option<[I; 3]> {
    // 无内部节点且两端完整clamped时，原NURBS恰为有理Bezier，直接裁剪齐次控制网。
    if controls.len() == degree + 1
        && knots[..=degree].iter().all(|k| *k == knots[degree])
        && knots[degree + 1..].iter().all(|k| *k == knots[degree + 1])
    {
        return super::clamped::bounds(
            controls,
            weights,
            (knots[degree].into(), knots[degree + 1].into()),
            parameter,
        );
    }
    let zero = I::point(0.).ok()?;
    let one = I::point(1.).ok()?;
    let mut failed = false;
    let basis = crate::spline_basis::basis_recurrence(degree, zero, one, |column, row| {
        let a = knots[span + 1 - column + row].into();
        let b = knots[span + row + 1].into();
        if a == b {
            return (zero, zero);
        }
        let a = I::point(a).expect("原准入已证有限节点");
        let b = I::point(b).expect("原准入已证有限节点");
        match (
            (b - parameter).div_outward(b - a),
            (parameter - a).div_outward(b - a),
        ) {
            (Ok(right), Ok(left)) => (right, left),
            _ => {
                failed = true;
                (zero, zero)
            }
        }
    });
    if failed {
        return None;
    }
    let start = span - degree;
    let scale = weights[start..=span]
        .iter()
        .map(|w| (*w).into())
        .fold(0., f64::max);
    let scale = I::point(scale).ok()?;
    let mut numerator = [zero; 3];
    let mut denominator = zero;
    let mut minimum_weight = f64::INFINITY;
    for (local, value) in basis.into_iter().enumerate() {
        let index = start + local;
        let weight = I::point(weights[index].into())
            .ok()?
            .div_outward(scale)
            .ok()?;
        minimum_weight = minimum_weight.min(weight.lower());
        let value = value.intersection(I::new(0., 1.).ok()?)?;
        let factor = weight * value;
        let point = controls[index];
        for (i, coordinate) in [point.x, point.y, point.z].into_iter().enumerate() {
            numerator[i] = numerator[i] + I::point(coordinate.into()).ok()? * factor;
        }
        denominator = denominator + factor;
    }
    // 正权、partition of unity给出真实分母范围，避免独立区间误含零。
    denominator = denominator.intersection(I::new(minimum_weight, 1.).ok()?)?;
    let answer = [
        numerator[0].div_outward(denominator).ok()?,
        numerator[1].div_outward(denominator).ok()?,
        numerator[2].div_outward(denominator).ok()?,
    ];
    answer
        .iter()
        .all(|v| v.lower().is_finite() && v.upper().is_finite())
        .then_some(answer)
}
