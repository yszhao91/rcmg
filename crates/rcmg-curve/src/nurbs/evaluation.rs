//! 借用原控制点/权重/节点的NURBS求值；不复制整条作者曲线。
use rcmg_core::XYZ;
use rcmg_traits::DifferentiableScalar;

#[inline]
pub(crate) fn evaluate<T: DifferentiableScalar>(
    points: &[XYZ<T>],
    weights: &[T],
    knots: &[T],
    degree: usize,
    t: T,
) -> XYZ<T> {
    let span =
        crate::spline_basis::knot_span_by(points.len(), degree, |i| knots[i].value(), t.value());
    let basis = crate::spline_basis::local_basis(span, degree, knots, t);
    let first = span - degree;
    // 齐次加权前移到局部参考点，避免大原点参与权重消去；导数复用同一合同。
    let scale = weights[first..=span].iter().fold(T::constant(0.0), |m, w| {
        let absolute = w.clone().abs_value();
        if absolute.value() > m.value() {
            absolute
        } else {
            m
        }
    });
    let origin = active_origin(
        &points[first..=span],
        &weights[first..=span],
        &basis,
        scale.clone(),
    );
    let mut numerator = XYZ::new(T::constant(0.0), T::constant(0.0), T::constant(0.0));
    let mut denominator = T::constant(0.0);
    for (local, value) in basis.into_iter().enumerate() {
        let index = first + local;
        let weighted_basis = value * (weights[index].clone() / scale.clone());
        let point = points[index].clone() - origin.clone();
        numerator = numerator + point * weighted_basis.clone();
        denominator = denominator + weighted_basis;
    }
    let point = numerator / denominator;
    point + origin
}

/// 用贡献最大的原控制点作参考，端点也选其自身，避免恢复坐标时消去小端点。
/// 复用本次基函数及局部权重尺度；只额外O(degree)遍历，不重新求基/分配。
pub(super) fn active_origin<T: DifferentiableScalar>(
    points: &[XYZ<T>],
    weights: &[T],
    basis: &[T],
    scale: T,
) -> XYZ<T> {
    let mut pivot = 0;
    let mut magnitude = 0.0;
    for (index, value) in basis.iter().enumerate() {
        let contribution = (value.clone() * (weights[index].clone() / scale.clone()))
            .value()
            .abs();
        if contribution > magnitude {
            magnitude = contribution;
            pivot = index;
        }
    }
    points[pivot].clone()
}
