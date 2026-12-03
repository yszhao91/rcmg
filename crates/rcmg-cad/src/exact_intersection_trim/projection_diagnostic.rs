use core::fmt::{Debug, Display};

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
