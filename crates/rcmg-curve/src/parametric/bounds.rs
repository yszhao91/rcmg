//! 原表示的完整保守界政策；复用唯一Bezier/NURBS正文，真实周期端点并入同一界。
use super::ParametricCurve;
use rcmg_core::{FloatScalar, XYZ};
pub(crate) fn curve_bounds<T: FloatScalar>(
    curve: &ParametricCurve<T>,
    range: (T, T),
) -> Option<(XYZ<f64>, XYZ<f64>)> {
    match curve {
        ParametricCurve::Line { start, end } => {
            crate::bezier::interval_control_bounds(&[*start, *end], range)
        }
        ParametricCurve::Bezier { control_points } => {
            crate::bezier::interval_control_bounds(control_points, range)
        }
        ParametricCurve::BSpline {
            degree,
            control_points,
            knots,
            weights,
            closed,
        } => {
            let (mut low, mut high) = crate::nurbs::interval_evaluation_bounds(
                control_points,
                weights,
                knots,
                *degree,
                range,
            )?;
            // 以上核已验证来源/原生区间，才能索引domain及求值；不重复O(n)构造/复制作者。
            let domain = curve.domain();
            if *closed && range.0.max(range.1) == domain.1 {
                let p = curve.point_at(domain.0);
                let p = XYZ::new(p.x.value(), p.y.value(), p.z.value());
                if ![p.x, p.y, p.z].into_iter().all(f64::is_finite) {
                    return None;
                }
                low.x = low.x.min(p.x);
                low.y = low.y.min(p.y);
                low.z = low.z.min(p.z);
                high.x = high.x.max(p.x);
                high.y = high.y.max(p.y);
                high.z = high.z.max(p.z);
            }
            Some((low, high))
        }
        // 其它表示未获完整界，不因可求值而伪造证书。
        _ => None,
    }
}
