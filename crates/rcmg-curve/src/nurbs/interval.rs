//! 正权NURBS原生区间的活动控制凸包界；借用数据，不构造曲线副本或重新参数化。
use rcmg_core::{FloatScalar, XYZ};
mod clamped;
mod tight;
pub use tight::interval_evaluation_bounds;

/// 返回覆盖完整闭区间的控制凸包轴对齐界；使用现有XYZ，不引入领域作者。
///
/// 只接受有限控制点/节点、正有限权重、合法次数/重数和原生域内非零区间。
/// 依据正权有理基函数的局部非负性与partition of unity，闭区间端点的原span也纳入。
/// 这是数学表示的保守几何界，不是求值器舍入误差、曲线长度或求交误差证书。
/// 无法建立前置条件返回None；结果过宽时调用方必须保持未知，不能反推非退化。
/// 支持项目FloatScalar的f32/f64；只读O(n)验证+O(log n)原span查询，无分配。
pub fn interval_control_bounds<T: FloatScalar>(
    controls: &[XYZ<T>],
    weights: &[T],
    knots: &[T],
    degree: usize,
    range: (T, T),
) -> Option<(XYZ<T>, XYZ<T>)> {
    let count = controls.len();
    let expected = count.checked_add(degree)?.checked_add(1)?;
    if degree == 0
        || count <= degree
        || weights.len() != count
        || knots.len() != expected
        || !finite(range.0)
        || !finite(range.1)
        || range.0 == range.1
        || controls
            .iter()
            .any(|p| !finite(p.x) || !finite(p.y) || !finite(p.z))
        || weights.iter().any(|w| !finite(*w) || *w <= T::zero())
        || knots.iter().any(|k| !finite(*k))
        || knots.windows(2).any(|pair| pair[0] > pair[1])
    {
        return None;
    }
    let mut multiplicity = 1;
    for pair in knots.windows(2) {
        multiplicity = if pair[0] == pair[1] {
            multiplicity + 1
        } else {
            1
        };
        if multiplicity > degree + 1 {
            return None;
        }
    }
    let (minimum_parameter, maximum_parameter) = (range.0.min(range.1), range.0.max(range.1));
    if knots[degree] >= knots[count]
        || minimum_parameter < knots[degree]
        || maximum_parameter > knots[count]
    {
        return None;
    }
    // 求值、导数及区间界共用原生节点span选择。
    let first_span = crate::spline_basis::knot_span(count, degree, knots, minimum_parameter);
    let last_span = crate::spline_basis::knot_span(count, degree, knots, maximum_parameter);
    let selected = controls.get(first_span.checked_sub(degree)?..=last_span)?;
    let mut minimum = *selected.first()?;
    let mut maximum = minimum;
    for point in selected.iter().skip(1) {
        minimum.x = minimum.x.min(point.x);
        minimum.y = minimum.y.min(point.y);
        minimum.z = minimum.z.min(point.z);
        maximum.x = maximum.x.max(point.x);
        maximum.y = maximum.y.max(point.y);
        maximum.z = maximum.z.max(point.z);
    }
    Some((minimum, maximum))
}

fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::from_f32(f32::INFINITY)
}

#[cfg(test)]
mod tests;
