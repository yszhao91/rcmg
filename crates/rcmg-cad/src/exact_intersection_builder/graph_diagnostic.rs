//! 交线图准入失败时记录有限数值上下文，保留原错误而非吞成未命中。
use crate::{ExactIntersectionCurve3, IntersectionGraphError};

pub(super) fn trace(
    curve: &ExactIntersectionCurve3,
    range: (f32, f32),
    tolerance: f32,
    error: &IntersectionGraphError,
) {
    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_none() {
        return;
    }
    let points = [range.0, range.1].map(|parameter| curve.evaluate(parameter));
    let kind = match curve {
        ExactIntersectionCurve3::Line(_) => "line",
        ExactIntersectionCurve3::Circle(_) => "circle",
        ExactIntersectionCurve3::Ellipse(_) => "ellipse",
        ExactIntersectionCurve3::Spline(_) => "spline",
    };
    eprintln!(
        "RCMG graph admission failure: curve={kind}, range={range:?}, points={points:?}, chord={}, tolerance={tolerance:?}, error={error}",
        (points[1] - points[0]).length()
    );
}
