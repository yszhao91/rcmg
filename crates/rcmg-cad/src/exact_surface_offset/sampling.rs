//! 曲面 p-curve 边界的自适应空间采样。

use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::{ParametricCurve2D, SurfaceGeometry};

use crate::exact_surface_differential::evaluate_surface_point;

use super::{ExactSurfaceOffsetError, ExactSurfaceOffsetOptions};

pub(super) fn sample_boundary(
    support: &SurfaceGeometry,
    pcurve: &ParametricCurve2D,
    range: (f32, f32),
    options: ExactSurfaceOffsetOptions,
) -> Result<Vec<(f32, XYZ<f32>)>, ExactSurfaceOffsetError> {
    let start = boundary_point(support, pcurve, range.0)?;
    let end = boundary_point(support, pcurve, range.1)?;
    let mut output = alloc::vec![(range.0, start)];
    sample_interval(
        BoundarySampleContext {
            support,
            pcurve,
            options,
        },
        BoundarySampleInterval {
            start_parameter: range.0,
            end_parameter: range.1,
            start,
            end,
            depth: 0,
        },
        &mut output,
    )?;
    Ok(output)
}

#[derive(Debug, Clone, Copy)]
struct BoundarySampleContext<'a> {
    support: &'a SurfaceGeometry,
    pcurve: &'a ParametricCurve2D,
    options: ExactSurfaceOffsetOptions,
}

#[derive(Debug, Clone, Copy)]
struct BoundarySampleInterval {
    start_parameter: f32,
    end_parameter: f32,
    start: XYZ<f32>,
    end: XYZ<f32>,
    depth: u8,
}

fn sample_interval(
    context: BoundarySampleContext<'_>,
    interval: BoundarySampleInterval,
    output: &mut Vec<(f32, XYZ<f32>)>,
) -> Result<(), ExactSurfaceOffsetError> {
    let BoundarySampleContext {
        support,
        pcurve,
        options,
    } = context;
    let BoundarySampleInterval {
        start_parameter,
        end_parameter,
        start,
        end,
        depth,
    } = interval;
    let middle_parameter = (start_parameter + end_parameter) * 0.5;
    let middle = boundary_point(support, pcurve, middle_parameter)?;
    let chord_middle = XYZ::new(
        (start.x + end.x) * 0.5,
        (start.y + end.y) * 0.5,
        (start.z + end.z) * 0.5,
    );
    let deviation = (middle - chord_middle).length();
    if deviation > options.tolerance && depth < options.max_depth {
        sample_interval(
            context,
            BoundarySampleInterval {
                start_parameter,
                end_parameter: middle_parameter,
                start,
                end: middle,
                depth: depth + 1,
            },
            output,
        )?;
        sample_interval(
            context,
            BoundarySampleInterval {
                start_parameter: middle_parameter,
                end_parameter,
                start: middle,
                end,
                depth: depth + 1,
            },
            output,
        )?;
    } else {
        output.push((end_parameter, end));
    }
    Ok(())
}

fn boundary_point(
    support: &SurfaceGeometry,
    pcurve: &ParametricCurve2D,
    parameter: f32,
) -> Result<XYZ<f32>, ExactSurfaceOffsetError> {
    let uv = pcurve
        .evaluate(parameter)
        .map_err(|_| ExactSurfaceOffsetError::SurfaceEvaluation)?;
    evaluate_surface_point(support, uv).map_err(|_| ExactSurfaceOffsetError::SurfaceEvaluation)
}
