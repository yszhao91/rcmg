//! 横截曲线在平面上的分段三次投影与误差认证。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, evaluate_curve};

/// 将截面曲线投影为连续三次 Bezier 段。
///
/// 每一段都执行递归采样误差认证，不能证明误差受控时拒绝生成近似交线。
pub(super) fn project_segments(
    profile: &CurveGeometry,
    native_range: (f32, f32),
    breakpoints: &[f32],
    project: impl Copy + Fn(XYZ<f32>) -> XYZ<f32>,
    tolerance: f32,
) -> Option<Vec<[XYZ<f32>; 4]>> {
    let mut output = Vec::new();
    for interval in breakpoints.windows(2) {
        let interval = (interval[0], interval[1]);
        if !append_certified_segments(
            profile,
            native_range,
            interval,
            project,
            tolerance,
            0,
            &mut output,
        ) {
            return None;
        }
    }
    (!output.is_empty()).then_some(output)
}

fn append_certified_segments(
    profile: &CurveGeometry,
    native_range: (f32, f32),
    interval: (f32, f32),
    project: impl Copy + Fn(XYZ<f32>) -> XYZ<f32>,
    tolerance: f32,
    depth: u8,
    output: &mut Vec<[XYZ<f32>; 4]>,
) -> bool {
    let segment = projected_segment(profile, native_range, interval, project);
    let span = interval.1 - interval.0;
    let maximum_error = [0.125_f32, 0.25, 0.375, 0.5, 0.625, 0.75, 0.875]
        .into_iter()
        .map(|fraction| {
            let parameter = interval.0 + span * fraction;
            let actual = project(evaluate_curve(profile, parameter));
            (actual - evaluate_bezier(segment, fraction)).length()
        })
        .fold(0.0_f32, f32::max);
    if maximum_error <= tolerance {
        output.push(segment);
        return true;
    }
    if depth >= 16 {
        return false;
    }
    let middle = (interval.0 + interval.1) * 0.5;
    append_certified_segments(
        profile,
        native_range,
        (interval.0, middle),
        project,
        tolerance,
        depth + 1,
        output,
    ) && append_certified_segments(
        profile,
        native_range,
        (middle, interval.1),
        project,
        tolerance,
        depth + 1,
        output,
    )
}

fn projected_segment(
    profile: &CurveGeometry,
    native_range: (f32, f32),
    interval: (f32, f32),
    project: impl Fn(XYZ<f32>) -> XYZ<f32>,
) -> [XYZ<f32>; 4] {
    let start = project(evaluate_curve(profile, interval.0));
    let end = project(evaluate_curve(profile, interval.1));
    let span = interval.1 - interval.0;
    let start_tangent = projected_derivative(profile, native_range, interval.0, &project);
    let end_tangent = projected_derivative(profile, native_range, interval.1, &project);
    [
        start,
        start + start_tangent * (span / 3.0),
        end - end_tangent * (span / 3.0),
        end,
    ]
}

pub(super) fn projected_derivative(
    profile: &CurveGeometry,
    range: (f32, f32),
    parameter: f32,
    project: impl Fn(XYZ<f32>) -> XYZ<f32>,
) -> XYZ<f32> {
    if let CurveGeometry::Nurbs(curve) = profile {
        let base = evaluate_curve(profile, parameter);
        return project(base + curve.regular_tangent_derivative(parameter)) - project(base);
    }
    let h = ((range.1 - range.0).abs() * 1.0e-4).max(1.0e-6);
    let lower = (parameter - h).max(range.0.min(range.1));
    let upper = (parameter + h).min(range.0.max(range.1));
    if upper - lower <= f32::EPSILON {
        return XYZ::ZERO;
    }
    (project(evaluate_curve(profile, upper)) - project(evaluate_curve(profile, lower)))
        / (upper - lower)
}

fn evaluate_bezier(points: [XYZ<f32>; 4], parameter: f32) -> XYZ<f32> {
    let inverse = 1.0 - parameter;
    points[0] * (inverse * inverse * inverse)
        + points[1] * (3.0 * inverse * inverse * parameter)
        + points[2] * (3.0 * inverse * parameter * parameter)
        + points[3] * (parameter * parameter * parameter)
}
