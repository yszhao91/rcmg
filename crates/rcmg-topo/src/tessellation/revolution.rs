//! 精确母线旋转曲面的弦高受控网格化。

extern crate alloc;
use super::{TessellationError, TessellationOptions, curve};
use crate::CurveGeometry;
use alloc::vec::Vec;
use rcmg_core::XYZ;

pub(super) fn tessellate(
    profile: &CurveGeometry,
    range: (f32, f32),
    axis_origin: XYZ<f32>,
    axis_direction: XYZ<f32>,
    start_angle: f32,
    end_angle: f32,
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    let axis =
        normalized(axis_direction).ok_or(TessellationError::InvalidTopology("旋转轴退化"))?;
    let profile = curve::sample_curve(profile, range, options)?;
    if profile.len() < 2 {
        return Err(TessellationError::InvalidTrim("旋转母线退化"));
    }
    let sweep = end_angle - start_angle;
    if !sweep.is_finite() || sweep.abs() <= 1.0e-7 {
        return Err(TessellationError::InvalidTrim("旋转角退化"));
    }
    let radius = profile
        .iter()
        .map(|point| radial_distance(*point, axis_origin, axis))
        .fold(0.0_f32, f32::max);
    if radius <= options.chord_tolerance {
        return Ok(Vec::new());
    }
    let cosine = (1.0 - options.chord_tolerance / radius).clamp(-1.0, 1.0);
    let angular_limit = (2.0 * cosine.acos()).max(1.0e-4);
    let budget = (1_usize << options.max_curve_depth.min(12)).max(8);
    let steps = ((sweep.abs() / angular_limit).ceil() as usize).clamp(1, budget);
    let mut output = Vec::with_capacity((profile.len() - 1) * steps * 2);
    for pair in profile.windows(2) {
        for step in 0..steps {
            let t0 = start_angle + sweep * step as f32 / steps as f32;
            let t1 = start_angle + sweep * (step + 1) as f32 / steps as f32;
            let a0 = rotate(pair[0], axis_origin, axis, t0);
            let b0 = rotate(pair[1], axis_origin, axis, t0);
            let a1 = rotate(pair[0], axis_origin, axis, t1);
            let b1 = rotate(pair[1], axis_origin, axis, t1);
            if sweep > 0.0 {
                push(&mut output, [a0, b0, b1]);
                push(&mut output, [a0, b1, a1]);
            } else {
                push(&mut output, [a0, b1, b0]);
                push(&mut output, [a0, a1, b1]);
            }
        }
    }
    Ok(output)
}

fn push(output: &mut Vec<[XYZ<f32>; 3]>, value: [XYZ<f32>; 3]) {
    if (value[1] - value[0]).cross(value[2] - value[0]).length() > 1.0e-10 {
        output.push(value);
    }
}
fn radial_distance(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>) -> f32 {
    let value = point - origin;
    (value - axis * value.dot(axis)).length()
}
fn rotate(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let value = point - origin;
    origin
        + value * angle.cos()
        + axis.cross(value) * angle.sin()
        + axis * value.dot(axis) * (1.0 - angle.cos())
}
fn normalized(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let size = value.length();
    (size > 1.0e-12).then(|| value / size)
}
