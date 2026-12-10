//! 支撑轴下估计与单纯形上估计协同终止；额度/停滞均保留未决。
use super::simplex::Simplex;
use super::support::finite;
use super::{GjkError, GjkOptions, GjkReport, GjkStatus, GjkStopReason, SupportFunction};
use rcmg_core::{XYZ, reduction::norm};

pub(super) fn run<A: SupportFunction, B: SupportFunction>(
    a: &A,
    b: &B,
    options: GjkOptions,
) -> Result<GjkReport, GjkError> {
    if !options.tolerance_m.is_finite() || options.tolerance_m < 0.0 {
        return Err(GjkError::InvalidTolerance);
    }
    if !a.is_valid() || !b.is_valid() {
        return Err(GjkError::InvalidShape);
    }
    let mut report = GjkReport {
        status: GjkStatus::Unresolved(GjkStopReason::IterationLimit),
        iterations: 0,
        lower_distance_m: 0.0,
        upper_distance_m: None,
    };
    if options.maximum_iterations == 0 {
        return Ok(report);
    }
    let origin = a.reference_point();
    let reference = b.reference_point();
    if !finite(origin) || !finite(reference) {
        return Err(GjkError::NonFiniteSupport);
    }
    let initial = reference - origin;
    let mut direction = if norm(initial.into_iter()) > 0.0 {
        initial / norm(initial.into_iter())
    } else {
        XYZ::new(1.0, 0.0, 0.0)
    };
    let mut simplex = Simplex::new();
    for iteration in 1..=options.maximum_iterations {
        let first = a.support_relative(direction, origin);
        let second = b.support_relative(-direction, origin);
        let point = first - second;
        if !finite(first) || !finite(second) || !finite(point) {
            return Err(GjkError::NonFiniteSupport);
        }
        report.iterations = iteration;
        if !norm(point.into_iter()).is_finite() {
            report.status = GjkStatus::Unresolved(GjkStopReason::NumericRange);
            return Ok(report);
        }
        // 单位方向上极值为负意味着整凸集处于同一分离半空间。
        let lower = -point.dot(direction);
        let padding = norm(point.into_iter()) * (64.0 * f64::EPSILON);
        report.lower_distance_m = report.lower_distance_m.max(lower.max(0.0));
        if lower > options.tolerance_m + padding {
            report.status = GjkStatus::Separated;
            return Ok(report);
        }
        if simplex.contains(point) {
            report.status = GjkStatus::Unresolved(GjkStopReason::Stalled);
            return Ok(report);
        }
        simplex.points[simplex.len] = point;
        simplex.len += 1;
        let Ok(closest) = simplex.project_reduce() else {
            report.status = GjkStatus::Unresolved(GjkStopReason::NumericRange);
            return Ok(report);
        };
        let upper = norm(closest.into_iter());
        let previous = report.upper_distance_m;
        if !upper.is_finite() {
            report.status = GjkStatus::Unresolved(GjkStopReason::NumericRange);
            return Ok(report);
        }
        report.upper_distance_m = Some(upper);
        if upper <= options.tolerance_m {
            report.status = GjkStatus::WithinTolerance;
            return Ok(report);
        }
        if previous.is_some_and(|old| upper >= old) {
            report.status = GjkStatus::Unresolved(GjkStopReason::Stalled);
            return Ok(report);
        }
        direction = -closest / upper;
    }
    Ok(report)
}
