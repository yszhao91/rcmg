//! 旋转最小化标架扫掠规律的统一求值与网格化。

extern crate alloc;
use super::{TessellationError, TessellationOptions, curve};
use crate::{CurveGeometry, SweepFrame, SweepLaw};
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

/// 路径参数自适应细分共享的只读策略与有序参数输出。
struct PathSubdivision<'a> {
    curve: &'a CurveGeometry,
    options: TessellationOptions,
    output: &'a mut Vec<f32>,
}

pub(super) fn evaluate_rail(law: &SweepLaw, offset: XYZ<f32>, parameter: f32) -> XYZ<f32> {
    let frame = frame_at(law, parameter);
    frame.origin
        + frame.x_axis * (offset.x * frame.scale)
        + frame.y_axis * (offset.y * frame.scale)
        + frame.tangent * offset.z
}

pub(super) fn tessellate(
    profile: &CurveGeometry,
    profile_range: (f32, f32),
    law: &SweepLaw,
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    validate(law)?;
    let profile = curve::sample_curve(profile, profile_range, options)?;
    let parameters = adaptive_parameters(law.path.as_ref(), law.path_parameter_range, options);
    if profile.len() < 2 || parameters.len() < 2 {
        return Err(TessellationError::InvalidTrim("扫掠截面或路径退化"));
    }
    let frames = parameters
        .iter()
        .map(|parameter| frame_at(law, *parameter))
        .collect::<Vec<_>>();
    let mut output = Vec::with_capacity((profile.len() - 1) * (frames.len() - 1) * 2);
    for stations in frames.windows(2) {
        for pair in profile.windows(2) {
            let a0 = transform(stations[0], pair[0]);
            let b0 = transform(stations[0], pair[1]);
            let a1 = transform(stations[1], pair[0]);
            let b1 = transform(stations[1], pair[1]);
            push(&mut output, [a0, b0, b1]);
            push(&mut output, [a0, b1, a1]);
        }
    }
    Ok(output)
}

pub(super) fn frame_at(law: &SweepLaw, parameter: f32) -> SweepFrame {
    let (start, end) = law.path_parameter_range;
    let span = end - start;
    let fraction = if span.abs() <= 1.0e-12 {
        0.0
    } else {
        ((parameter - start) / span).clamp(0.0, 1.0)
    };
    let integration_steps = (fraction * 64.0).ceil().max(1.0) as usize;
    let mut previous_tangent = tangent(law.path.as_ref(), start, law.path_parameter_range);
    let mut x_axis = perpendicular(law.initial_x_axis, previous_tangent);
    for step in 1..=integration_steps {
        let current = start + span * fraction * step as f32 / integration_steps as f32;
        let current_tangent = tangent(law.path.as_ref(), current, law.path_parameter_range);
        x_axis = transport(x_axis, previous_tangent, current_tangent);
        previous_tangent = current_tangent;
    }
    x_axis = rotate(x_axis, previous_tangent, law.twist_radians * fraction);
    x_axis = perpendicular(x_axis, previous_tangent);
    let y_axis =
        normalized(previous_tangent.cross(x_axis)).unwrap_or_else(|| fallback(previous_tangent));
    SweepFrame {
        origin: curve::evaluate(law.path.as_ref(), parameter),
        tangent: previous_tangent,
        x_axis,
        y_axis,
        scale: law.start_scale + (law.end_scale - law.start_scale) * fraction,
    }
}

fn adaptive_parameters(
    curve_value: &CurveGeometry,
    range: (f32, f32),
    options: TessellationOptions,
) -> Vec<f32> {
    let (a, b) = range;
    let mut output = vec![a];
    let p0 = curve::evaluate(curve_value, a);
    let p1 = curve::evaluate(curve_value, b);
    let mut subdivision = PathSubdivision {
        curve: curve_value,
        options,
        output: &mut output,
    };
    subdivide(&mut subdivision, a, b, p0, p1, 0);
    output
}
fn subdivide(
    subdivision: &mut PathSubdivision<'_>,
    a: f32,
    b: f32,
    p0: XYZ<f32>,
    p1: XYZ<f32>,
    depth: usize,
) {
    let middle = (a + b) * 0.5;
    let point = curve::evaluate(subdivision.curve, middle);
    if depth < subdivision.options.max_curve_depth
        && (point - (p0 + p1) * 0.5).length() > subdivision.options.chord_tolerance
    {
        subdivide(subdivision, a, middle, p0, point, depth + 1);
        subdivide(subdivision, middle, b, point, p1, depth + 1);
    } else {
        subdivision.output.push(b);
    }
}
fn tangent(curve_value: &CurveGeometry, parameter: f32, range: (f32, f32)) -> XYZ<f32> {
    let span = range.1 - range.0;
    let h = (span.abs() * 1.0e-4).max(1.0e-5);
    let minimum = range.0.min(range.1);
    let maximum = range.0.max(range.1);
    let before = (parameter - h).max(minimum);
    let after = (parameter + h).min(maximum);
    normalized(curve::evaluate(curve_value, after) - curve::evaluate(curve_value, before))
        .unwrap_or(XYZ::new(0.0, 0.0, 1.0))
}
fn transform(frame: SweepFrame, point: XYZ<f32>) -> XYZ<f32> {
    frame.origin
        + frame.x_axis * (point.x * frame.scale)
        + frame.y_axis * (point.y * frame.scale)
        + frame.tangent * point.z
}
fn transport(value: XYZ<f32>, from: XYZ<f32>, to: XYZ<f32>) -> XYZ<f32> {
    let axis = from.cross(to);
    let sine = axis.length();
    let cosine = from.dot(to).clamp(-1.0, 1.0);
    if sine <= 1.0e-8 {
        if cosine >= 0.0 { value } else { -value }
    } else {
        rotate(value, axis / sine, sine.atan2(cosine))
    }
}
fn rotate(value: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    value * angle.cos()
        + axis.cross(value) * angle.sin()
        + axis * value.dot(axis) * (1.0 - angle.cos())
}
fn perpendicular(value: XYZ<f32>, normal: XYZ<f32>) -> XYZ<f32> {
    normalized(value - normal * value.dot(normal)).unwrap_or_else(|| fallback(normal))
}
fn fallback(normal: XYZ<f32>) -> XYZ<f32> {
    let seed = if normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    normalized(normal.cross(seed)).unwrap_or(XYZ::new(0.0, 0.0, 1.0))
}
fn normalized(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let size = value.length();
    (size > 1.0e-12).then(|| value / size)
}
fn push(output: &mut Vec<[XYZ<f32>; 3]>, triangle: [XYZ<f32>; 3]) {
    if (triangle[1] - triangle[0])
        .cross(triangle[2] - triangle[0])
        .length()
        > 1.0e-10
    {
        output.push(triangle);
    }
}
fn validate(law: &SweepLaw) -> Result<(), TessellationError> {
    if !law.start_scale.is_finite()
        || !law.end_scale.is_finite()
        || law.start_scale <= 0.0
        || law.end_scale <= 0.0
    {
        Err(TessellationError::InvalidTopology("扫掠比例必须为正有限数"))
    } else if !law.twist_radians.is_finite() {
        Err(TessellationError::InvalidTopology("扫掠扭转角必须为有限数"))
    } else {
        Ok(())
    }
}
