//! 原放样上下文、曲面求值与派生网格。

use super::interpolation::{interpolate_conditioned, normalized};
use crate::tessellation::{TessellationError, TessellationOptions, curve};
use crate::{CurveGeometry, LoftContinuity, LoftEndCondition};
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

/// 放样求值、法向计算和网格化共享的只读几何上下文。
pub(in crate::tessellation) struct LoftEvaluationContext<'a> {
    sections: &'a [CurveGeometry],
    ranges: &'a [(f32, f32)],
    section_parameters: &'a [f32],
    closed: bool,
    ruled: bool,
    start: LoftEndCondition,
    end: LoftEndCondition,
}

impl<'a> LoftEvaluationContext<'a> {
    pub(in crate::tessellation) const fn new(
        sections: &'a [CurveGeometry],
        ranges: &'a [(f32, f32)],
        section_parameters: &'a [f32],
        closed: bool,
        ruled: bool,
        start: LoftEndCondition,
        end: LoftEndCondition,
    ) -> Self {
        Self {
            sections,
            ranges,
            section_parameters,
            closed,
            ruled,
            start,
            end,
        }
    }

    fn validate(&self) -> Result<(), TessellationError> {
        let minimum = if self.closed { 3 } else { 2 };
        if self.sections.len() < minimum
            || self.sections.len() != self.ranges.len()
            || self.sections.len() != self.section_parameters.len()
        {
            return Err(TessellationError::InvalidTopology("放样截面或参数域无效"));
        }
        validate_section_parameters(self.section_parameters, self.closed)?;
        validate_conditions(self.closed, self.ruled, self.start, self.end)
    }

    fn evaluate_surface(&self, u: f32, v: f32) -> XYZ<f32> {
        let points = self
            .sections
            .iter()
            .zip(self.ranges)
            .map(|(section, range)| curve::evaluate(section, range.0 + (range.1 - range.0) * v))
            .collect::<Vec<_>>();
        interpolate_conditioned(
            &points,
            self.section_parameters,
            self.closed,
            !self.ruled,
            self.start,
            self.end,
            u,
        )
    }
}

pub(in crate::tessellation) fn evaluate_surface_geometry(
    context: &LoftEvaluationContext<'_>,
    uv: [f32; 2],
) -> Result<(XYZ<f32>, XYZ<f32>), TessellationError> {
    context.validate()?;
    if uv.iter().any(|value| !value.is_finite()) {
        return Err(TessellationError::InvalidTopology(
            "放样求值参数必须是有限数",
        ));
    }
    let u = uv[0].clamp(0.0, 1.0);
    let v = uv[1].clamp(0.0, 1.0);
    let delta = 1.0e-4;
    let point = context.evaluate_surface(u, v);
    let u0 = (u - delta).max(0.0);
    let u1 = (u + delta).min(1.0);
    let v0 = (v - delta).max(0.0);
    let v1 = (v + delta).min(1.0);
    let du = context.evaluate_surface(u1, v) - context.evaluate_surface(u0, v);
    let dv = context.evaluate_surface(u, v1) - context.evaluate_surface(u, v0);
    let normal = du.cross(dv);
    let length = normal.length();
    if length <= 1.0e-12 {
        return Err(TessellationError::InvalidTopology("放样曲面法向退化"));
    }
    Ok((point, normal / length))
}
pub(in crate::tessellation) fn tessellate(
    context: &LoftEvaluationContext<'_>,
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    context.validate()?;
    let profile_parameters = profile_parameters(context, options);
    let span_count = if context.closed {
        context.sections.len()
    } else {
        context.sections.len() - 1
    };
    let span_steps = if context.ruled {
        1
    } else {
        (1_usize << options.max_curve_depth.min(4)).max(2)
    };
    let mut output = Vec::new();
    for span in 0..span_count {
        for step in 0..span_steps {
            let span_start = context.section_parameters[span];
            let span_end = if span + 1 < context.section_parameters.len() {
                context.section_parameters[span + 1]
            } else {
                1.0
            };
            let u0 = span_start + (span_end - span_start) * step as f32 / span_steps as f32;
            let u1 = span_start + (span_end - span_start) * (step + 1) as f32 / span_steps as f32;
            for pair in profile_parameters.windows(2) {
                let a0 = context.evaluate_surface(u0, pair[0]);
                let b0 = context.evaluate_surface(u0, pair[1]);
                let a1 = context.evaluate_surface(u1, pair[0]);
                let b1 = context.evaluate_surface(u1, pair[1]);
                push(&mut output, [a0, b0, b1]);
                push(&mut output, [a0, b1, a1]);
            }
        }
    }
    Ok(output)
}
fn validate_conditions(
    closed: bool,
    ruled: bool,
    start: LoftEndCondition,
    end: LoftEndCondition,
) -> Result<(), TessellationError> {
    if closed && (start.continuity != LoftContinuity::G0 || end.continuity != LoftContinuity::G0) {
        return Err(TessellationError::InvalidTopology(
            "闭合放样不能设置开放端连续性",
        ));
    }
    if ruled && (start.continuity != LoftContinuity::G0 || end.continuity != LoftContinuity::G0) {
        return Err(TessellationError::InvalidTopology("直纹放样只支持 G0 端部"));
    }
    for value in [start, end] {
        if !value.weight.is_finite() || value.weight <= 0.0 {
            return Err(TessellationError::InvalidTopology(
                "放样端部权重必须为正有限数",
            ));
        }
        if value.continuity != LoftContinuity::G0 && normalized(value.direction).is_none() {
            return Err(TessellationError::InvalidTopology("G1/G2 放样端部方向退化"));
        }
    }
    Ok(())
}
fn validate_section_parameters(values: &[f32], closed: bool) -> Result<(), TessellationError> {
    if values
        .first()
        .is_none_or(|value| !value.is_finite() || value.abs() > 1.0e-6)
        || values.iter().any(|value| !value.is_finite())
        || values.windows(2).any(|pair| pair[1] <= pair[0])
    {
        return Err(TessellationError::InvalidTopology(
            "放样截面参数必须从 0 开始并严格递增",
        ));
    }
    let last = *values.last().unwrap_or(&0.0);
    if (!closed && (last - 1.0).abs() > 1.0e-6) || (closed && last >= 1.0) {
        return Err(TessellationError::InvalidTopology(
            "开放放样末参数必须为 1，闭合放样末参数必须小于 1",
        ));
    }
    Ok(())
}
fn profile_parameters(
    context: &LoftEvaluationContext<'_>,
    options: TessellationOptions,
) -> Vec<f32> {
    let mut output = vec![0.0];
    subdivide_profile(context, 0.0, 1.0, 0, options, &mut output);
    output
}
fn subdivide_profile(
    context: &LoftEvaluationContext<'_>,
    a: f32,
    b: f32,
    depth: usize,
    options: TessellationOptions,
    output: &mut Vec<f32>,
) {
    let middle = (a + b) * 0.5;
    let split = context
        .sections
        .iter()
        .zip(context.ranges)
        .any(|(curve_value, range)| {
            let point = |v: f32| curve::evaluate(curve_value, range.0 + (range.1 - range.0) * v);
            (point(middle) - (point(a) + point(b)) * 0.5).length() > options.chord_tolerance
        });
    if split && depth < options.max_curve_depth {
        subdivide_profile(context, a, middle, depth + 1, options, output);
        subdivide_profile(context, middle, b, depth + 1, options, output);
    } else {
        output.push(b);
    }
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
