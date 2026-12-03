//! 解析直线、圆和椭圆在凸平面面域中的精确参数裁剪。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;

use crate::{ConvexPlanarLoop, ExactCircle3, ExactEllipse3, ExactLine};

/// 一段保留的原生曲线参数区间。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactTrimInterval {
    /// 起始参数。
    pub start: f32,
    /// 结束参数；周期跨缝区间允许大于 `2π`。
    pub end: f32,
}

/// 平面解析曲线裁剪错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactPlanarTrimError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 曲线不位于目标面域平面内。
    CurveOffPlane,
    /// 曲线方向或半轴退化。
    DegenerateCurve,
    /// 圆或椭圆法向与面域平面不平行。
    PlaneMismatch,
}

impl fmt::Display for ExactPlanarTrimError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTolerance => "解析曲线裁剪容差必须是有限正数",
            Self::CurveOffPlane => "解析曲线不位于目标面域平面内",
            Self::DegenerateCurve => "解析曲线方向或半轴退化",
            Self::PlaneMismatch => "解析曲线平面与目标面域平面不一致",
        };
        formatter.write_str(message)
    }
}

/// 把无限直线裁剪到凸平面外环内部。
pub fn trim_line_to_convex_loop(
    line: ExactLine,
    boundary: &ConvexPlanarLoop,
    tolerance: f32,
) -> Result<Vec<ExactTrimInterval>, ExactPlanarTrimError> {
    validate_tolerance(tolerance)?;
    let direction_length = magnitude(line.direction);
    if direction_length <= tolerance {
        return Err(ExactPlanarTrimError::DegenerateCurve);
    }
    if boundary.plane.signed_distance(line.origin).abs() > tolerance
        || dot(boundary.plane.normal, line.direction).abs() > tolerance
    {
        return Err(ExactPlanarTrimError::CurveOffPlane);
    }
    let orientation = loop_orientation(boundary, tolerance);
    let mut lower = f32::NEG_INFINITY;
    let mut upper = f32::INFINITY;
    for index in 0..boundary.vertices.len() {
        let start = boundary.vertices[index];
        let end = boundary.vertices[(index + 1) % boundary.vertices.len()];
        let edge = end - start;
        let constant = orientation * dot(cross(edge, line.origin - start), boundary.plane.normal);
        let slope = orientation * dot(cross(edge, line.direction), boundary.plane.normal);
        if slope.abs() <= tolerance {
            if constant < -tolerance {
                return Ok(Vec::new());
            }
            continue;
        }
        let crossing = (-tolerance - constant) / slope;
        if slope > 0.0 {
            lower = lower.max(crossing);
        } else {
            upper = upper.min(crossing);
        }
        if lower > upper + tolerance {
            return Ok(Vec::new());
        }
    }
    Ok(vec![ExactTrimInterval {
        start: lower,
        end: upper,
    }])
}

/// 把完整空间圆裁剪到凸平面外环内部。
pub fn trim_circle_to_convex_loop(
    circle: ExactCircle3,
    boundary: &ConvexPlanarLoop,
    tolerance: f32,
) -> Result<Vec<ExactTrimInterval>, ExactPlanarTrimError> {
    validate_tolerance(tolerance)?;
    if !circle.radius.is_finite() || circle.radius <= tolerance {
        return Err(ExactPlanarTrimError::DegenerateCurve);
    }
    validate_periodic_plane(circle.center, circle.normal, boundary, tolerance)?;
    let reference = if circle.normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let axis_u = normalized(cross(reference, circle.normal)) * circle.radius;
    let axis_v = cross(circle.normal, normalized(axis_u)) * circle.radius;
    trim_periodic(circle.center, axis_u, axis_v, boundary, tolerance)
}

/// 把完整空间椭圆裁剪到凸平面外环内部。
pub fn trim_ellipse_to_convex_loop(
    ellipse: ExactEllipse3,
    boundary: &ConvexPlanarLoop,
    tolerance: f32,
) -> Result<Vec<ExactTrimInterval>, ExactPlanarTrimError> {
    validate_tolerance(tolerance)?;
    if magnitude(ellipse.axis_u) <= tolerance || magnitude(ellipse.axis_v) <= tolerance {
        return Err(ExactPlanarTrimError::DegenerateCurve);
    }
    let normal = normalized(cross(ellipse.axis_u, ellipse.axis_v));
    validate_periodic_plane(ellipse.center, normal, boundary, tolerance)?;
    trim_periodic(
        ellipse.center,
        ellipse.axis_u,
        ellipse.axis_v,
        boundary,
        tolerance,
    )
}

fn trim_periodic(
    center: XYZ<f32>,
    axis_u: XYZ<f32>,
    axis_v: XYZ<f32>,
    boundary: &ConvexPlanarLoop,
    tolerance: f32,
) -> Result<Vec<ExactTrimInterval>, ExactPlanarTrimError> {
    let mut events = alloc::vec![0.0, core::f32::consts::TAU];
    for index in 0..boundary.vertices.len() {
        let start = boundary.vertices[index];
        let end = boundary.vertices[(index + 1) % boundary.vertices.len()];
        let edge = end - start;
        let coefficient_u = dot(cross(edge, axis_u), boundary.plane.normal);
        let coefficient_v = dot(cross(edge, axis_v), boundary.plane.normal);
        let constant = dot(cross(edge, center - start), boundary.plane.normal);
        let amplitude = (coefficient_u * coefficient_u + coefficient_v * coefficient_v).sqrt();
        if amplitude <= tolerance {
            continue;
        }
        let ratio = (-constant / amplitude).clamp(-1.0, 1.0);
        if constant.abs() > amplitude + tolerance {
            continue;
        }
        let phase = coefficient_v.atan2(coefficient_u);
        let angle = ratio.acos();
        push_angle(&mut events, phase + angle, tolerance);
        push_angle(&mut events, phase - angle, tolerance);
    }
    events.sort_by(f32::total_cmp);
    events.dedup_by(|a, b| (*a - *b).abs() <= tolerance);
    let mut intervals = Vec::new();
    for pair in events.windows(2) {
        let middle = (pair[0] + pair[1]) * 0.5;
        let point = center + axis_u * middle.cos() + axis_v * middle.sin();
        if inside_convex(point, boundary, tolerance) {
            intervals.push(ExactTrimInterval {
                start: pair[0],
                end: pair[1],
            });
        }
    }
    merge_periodic_seam(&mut intervals, tolerance);
    Ok(intervals)
}

fn validate_periodic_plane(
    center: XYZ<f32>,
    normal: XYZ<f32>,
    boundary: &ConvexPlanarLoop,
    tolerance: f32,
) -> Result<(), ExactPlanarTrimError> {
    if boundary.plane.signed_distance(center).abs() > tolerance {
        return Err(ExactPlanarTrimError::CurveOffPlane);
    }
    if dot(normal, boundary.plane.normal).abs() < 1.0 - tolerance {
        return Err(ExactPlanarTrimError::PlaneMismatch);
    }
    Ok(())
}

fn inside_convex(point: XYZ<f32>, boundary: &ConvexPlanarLoop, tolerance: f32) -> bool {
    let orientation = loop_orientation(boundary, tolerance);
    (0..boundary.vertices.len()).all(|index| {
        let start = boundary.vertices[index];
        let end = boundary.vertices[(index + 1) % boundary.vertices.len()];
        orientation * dot(cross(end - start, point - start), boundary.plane.normal) >= -tolerance
    })
}

fn loop_orientation(boundary: &ConvexPlanarLoop, tolerance: f32) -> f32 {
    for index in 0..boundary.vertices.len() {
        let a = boundary.vertices[index];
        let b = boundary.vertices[(index + 1) % boundary.vertices.len()];
        let c = boundary.vertices[(index + 2) % boundary.vertices.len()];
        let turn = dot(cross(b - a, c - b), boundary.plane.normal);
        if turn.abs() > tolerance {
            return turn.signum();
        }
    }
    1.0
}

fn push_angle(events: &mut Vec<f32>, angle: f32, tolerance: f32) {
    let normalized = angle.rem_euclid(core::f32::consts::TAU);
    if events
        .iter()
        .all(|event| (*event - normalized).abs() > tolerance)
    {
        events.push(normalized);
    }
}

fn merge_periodic_seam(intervals: &mut Vec<ExactTrimInterval>, tolerance: f32) {
    if intervals.len() < 2 {
        return;
    }
    let first = intervals[0];
    let last = intervals[intervals.len() - 1];
    if first.start <= tolerance && last.end >= core::f32::consts::TAU - tolerance {
        intervals[0] = ExactTrimInterval {
            start: last.start,
            end: core::f32::consts::TAU + first.end,
        };
        intervals.pop();
    }
}

fn validate_tolerance(tolerance: f32) -> Result<(), ExactPlanarTrimError> {
    if tolerance.is_finite() && tolerance > 0.0 {
        Ok(())
    } else {
        Err(ExactPlanarTrimError::InvalidTolerance)
    }
}

fn normalized(value: XYZ<f32>) -> XYZ<f32> {
    value / magnitude(value)
}

fn magnitude(value: XYZ<f32>) -> f32 {
    dot(value, value).sqrt()
}

fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: XYZ<f32>, b: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
