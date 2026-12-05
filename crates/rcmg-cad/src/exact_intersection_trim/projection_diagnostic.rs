use core::fmt::{Debug, Display};

use super::{ExactIntersectionCurve3, ExactIntersectionTrimOptions};

/// 失败诊断仅含数值预算与曲线种类，不打印可能很大的样条载荷。
pub(super) fn trace_subdivision(
    curve: &ExactIntersectionCurve3,
    surfaces: [&str; 2],
    range: (f32, f32),
    errors: [f64; 3],
    options: ExactIntersectionTrimOptions,
) {
    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_none() {
        return;
    }
    let kind = match curve {
        ExactIntersectionCurve3::Line(_) => "line",
        ExactIntersectionCurve3::Circle(_) => "circle",
        ExactIntersectionCurve3::Ellipse(_) => "ellipse",
        ExactIntersectionCurve3::Spline(_) => "spline",
    };
    eprintln!(
        "RCMG trim subdivision limit: curve={kind}, surfaces={surfaces:?}, range={range:?}, errors={errors:?}, options={options:?}"
    );
}

/// 只在显式布尔追踪中记录投影奇点的数值上下文。
pub(super) fn trace_failure(
    stage: &str,
    side: &str,
    curve_parameter: f32,
    point: impl Debug,
    tolerance: f32,
    error: &impl Display,
) {
    if std::env::var_os("RCMG_TRACE_BOOLEAN").is_none() {
        return;
    }
    eprintln!(
        "RCMG trim projection failure: stage={stage}, side={side}, curve_parameter={curve_parameter:.9e}, point={point:?}, tolerance={tolerance:.9e}, error={error}"
    );
}
