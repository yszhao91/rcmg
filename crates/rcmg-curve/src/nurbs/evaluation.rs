//! 借用原控制点/权重/节点的NURBS求值；不复制整条作者曲线。
use rcmg_core::{FloatScalar, XYZ};

#[inline]
pub(crate) fn evaluate<T: FloatScalar>(
    points: &[XYZ<T>],
    weights: &[T],
    knots: &[T],
    degree: usize,
    t: T,
) -> XYZ<T> {
    let span = crate::spline_basis::knot_span(points.len(), degree, knots, t);
    let basis = crate::spline_basis::local_basis(span, degree, knots, t);
    let first = span - degree;
    let high_precision = T::MANTISSA_DIGITS > f32::MANTISSA_DIGITS;
    // 齐次加权前移到局部参考点，避免大原点参与权重消去；导数复用同一合同。
    let scale = weights[first..=span]
        .iter()
        .fold(T::zero(), |m, &w| m.max(w.abs()));
    let origin = active_origin(&points[first..=span], &weights[first..=span], &basis, scale);
    let mut numerator = XYZ::new(T::zero(), T::zero(), T::zero());
    let mut denominator = T::zero();
    for (local, value) in basis.into_iter().enumerate() {
        let index = first + local;
        let weighted_basis = value * (weights[index] / scale);
        let point = if high_precision {
            points[index] - origin
        } else {
            points[index]
        };
        numerator = numerator + point * weighted_basis;
        denominator = denominator + weighted_basis;
    }
    let point = numerator / denominator;
    if high_precision {
        point + origin
    } else {
        point
    }
}

/// 用贡献最大的原控制点作参考，端点也选其自身，避免恢复坐标时消去小端点。
/// 复用本次基函数及局部权重尺度；只额外O(degree)遍历，不重新求基/分配。
pub(super) fn active_origin<T: FloatScalar>(
    points: &[XYZ<T>],
    weights: &[T],
    basis: &[T],
    scale: T,
) -> XYZ<T> {
    let mut pivot = 0;
    let mut magnitude = T::ZERO;
    if T::MANTISSA_DIGITS > f32::MANTISSA_DIGITS {
        for (index, &value) in basis.iter().enumerate() {
            let contribution = (value * (weights[index] / scale)).abs();
            if contribution > magnitude {
                magnitude = contribution;
                pivot = index;
            }
        }
    }
    points[pivot]
}
