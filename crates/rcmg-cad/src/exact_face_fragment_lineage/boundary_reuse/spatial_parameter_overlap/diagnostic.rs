//! 原空间重叠的有界失败诊断；保持原资格与预算。
use super::*;

pub(super) fn trace_arc_arc_rejection(
    stage: &str,
    first_range: (f32, f32),
    second_range: (f32, f32),
    second_angular_range: Option<(f32, f32)>,
    first_overlap: Option<(f32, f32)>,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        use core::sync::atomic::{AtomicUsize, Ordering};
        static TRACE_COUNT: AtomicUsize = AtomicUsize::new(0);
        if TRACE_COUNT.fetch_add(1, Ordering::Relaxed) < 512 {
            eprintln!(
                "RCMG arc overlap rejected: stage={stage}, first={first_range:?}, second={second_range:?}, second_angles={second_angular_range:?}, overlap={first_overlap:?}"
            );
        }
    }
    #[cfg(not(feature = "std"))]
    let _ = (
        stage,
        first_range,
        second_range,
        second_angular_range,
        first_overlap,
    );
}

pub(super) fn trace_projection_rejection(
    curve: &CurveGeometry,
    range: (f32, f32),
    parameter: f32,
    residual: f32,
    budget: f32,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG spatial containment endpoint rejected: curve={:?}, range={range:?}, parameter={parameter:?}, residual={residual:?}, budget={budget:?}",
            rcmg_topo::diagnostics::curve_kind(curve),
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (curve, range, parameter, residual, budget);
}

pub(super) fn trace_certificate_rejection(
    first: &CurveGeometry,
    first_range: (f32, f32),
    second: &CurveGeometry,
    second_range: (f32, f32),
    reversed: bool,
    certificate: &BoundedSpatialCertificate,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        eprintln!(
            "RCMG spatial containment certificate rejected: first={:?}{first_range:?}, second={:?}{second_range:?}, reversed={reversed}, certificate={certificate:?}",
            rcmg_topo::diagnostics::curve_kind(first),
            rcmg_topo::diagnostics::curve_kind(second),
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (
        first,
        first_range,
        second,
        second_range,
        reversed,
        certificate,
    );
}

pub(super) fn trace_recovery_stage(
    stage: &str,
    first: &CurveGeometry,
    first_range: (f32, f32),
    second: &CurveGeometry,
    second_range: (f32, f32),
    recovered: Option<(f32, f32)>,
) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        use core::sync::atomic::{AtomicUsize, Ordering};
        static TRACE_COUNT: AtomicUsize = AtomicUsize::new(0);
        if TRACE_COUNT.fetch_add(1, Ordering::Relaxed) < 64 {
            eprintln!(
                "RCMG spatial containment stage: stage={stage}, first={:?}{first_range:?}, second={:?}{second_range:?}, recovered={recovered:?}",
                rcmg_topo::diagnostics::curve_kind(first),
                rcmg_topo::diagnostics::curve_kind(second),
            );
        }
    }
    #[cfg(not(feature = "std"))]
    let _ = (stage, first, first_range, second, second_range, recovered);
}
