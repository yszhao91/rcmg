//! CAD冻结节点/权重与活动控制状态投影；样条递推复用Curve。
//! Bezier/有理二次正文仍待同一曲线AD节点归集，不宣称数学迁移全部完成。
use super::*;
pub(super) fn rational_quadratic<S: DifferentiableScalar>(
    start: XYZ<S>,
    control: XYZ<S>,
    end: XYZ<S>,
    weight: f64,
    t: S,
) -> XYZ<S> {
    let inverse = S::constant(1.0) - t.clone();
    let a = inverse.clone() * inverse.clone();
    let b = S::constant(2.0 * weight) * inverse * t.clone();
    let c = t.clone() * t;
    start
        .mul(a.clone())
        .add(control.mul(b.clone()))
        .add(end.mul(c.clone()))
        .mul(S::constant(1.0) / (a + b + c))
}

pub(super) fn de_casteljau<S: DifferentiableScalar>(mut points: Vec<XYZ<S>>, t: S) -> XYZ<S> {
    for level in 1..points.len() {
        for index in 0..points.len() - level {
            points[index] = lerp(points[index].clone(), points[index + 1].clone(), t.clone());
        }
    }
    points.remove(0)
}

pub(super) fn rational_bspline<S: DifferentiableScalar>(
    degree: usize,
    count: usize,
    mut point: impl FnMut(usize) -> Result<XYZ<S>, ConstraintError>,
    knots: &[f32],
    weights: &[f32],
    t: S,
) -> Result<XYZ<S>, ConstraintError> {
    // 作者/布局已由CurveSolverState准入；节点/权重固定，只控制点和参数可微。
    // 只向原Owner投影比较值：参数不窄化到f32，不复制完整节点数组。
    let span = rcmg_curve::spline_basis::knot_span(count, degree, knots, t.value());
    let basis = rcmg_curve::spline_basis::basis_accumulation(
        degree,
        S::constant(0.0),
        S::constant(1.0),
        |column, row, previous| {
            let lower = span + 1 - column + row;
            let upper = span + row + 1;
            // 冻结节点保原作者值，先提升再作差，避免在f64求解链中额外丢掉位数。
            // 原CAD零分母门槛仍是宿主策略，不作为公共递推的通用数值精度。
            let denominator = f64::from(knots[upper]) - f64::from(knots[lower]);
            if denominator.abs() <= 1.0e-8 {
                (S::constant(0.0), S::constant(0.0))
            } else {
                let denominator = S::constant(denominator);
                (
                    (S::constant(f64::from(knots[upper])) - t.clone()) / denominator.clone()
                        * previous.clone(),
                    (t.clone() - S::constant(f64::from(knots[lower]))) / denominator * previous,
                )
            }
        },
    );
    let first = span - degree;
    let mut numerator = XYZ::new(S::constant(0.0), S::constant(0.0), S::constant(0.0));
    let mut denominator = S::constant(0.0);
    for (local, value) in basis.into_iter().enumerate() {
        let index = first + local;
        let weighted = value * S::constant(f64::from(weights[index]));
        // 只投影当前degree+1个活动控制点，不复制完整求解控制网。
        numerator = numerator + point(index)? * weighted.clone();
        denominator = denominator + weighted;
    }
    // 这是原宿主求解退化策略，公共递推不作此回退。
    if denominator.value().abs() <= 1.0e-8 {
        point(0)
    } else {
        Ok(numerator * (S::constant(1.0) / denominator))
    }
}
