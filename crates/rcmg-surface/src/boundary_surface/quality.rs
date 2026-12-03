//! 生成边界面的四边微分轨迹重建与连续性后验验收。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::{BoundarySurfaceDefinition, BoundarySurfaceError};
use crate::{
    NurbsSurface, SurfaceBoundaryDifferential, SurfaceBoundaryTrace, SurfaceContinuityLevel,
    SurfaceContinuityOptions, SurfaceContinuityReport, analyze_surface_continuity,
    evaluate_nurbs_surface_jet,
};

pub(super) fn verify(
    surface: &NurbsSurface,
    source: &[Vec<SurfaceBoundaryDifferential>; 4],
    definition: &BoundarySurfaceDefinition,
    options: SurfaceContinuityOptions,
) -> Result<[SurfaceContinuityReport; 4], BoundarySurfaceError> {
    let levels = [
        definition.bottom.continuity,
        definition.right.continuity,
        definition.top.continuity,
        definition.left.continuity,
    ];
    let mut reports = Vec::with_capacity(4);
    for side in 0..4 {
        let generated = generated_trace(surface, side, source[side].len())?;
        let (source_trace, generated_trace) =
            comparison_traces(&source[side], &generated.samples, levels[side]);
        reports.push(
            analyze_surface_continuity(&source_trace, &generated_trace, options)
                .map_err(|_| BoundarySurfaceError::Verification)?,
        );
    }
    reports
        .try_into()
        .map_err(|_| BoundarySurfaceError::Verification)
}

fn generated_trace(
    surface: &NurbsSurface,
    side: usize,
    count: usize,
) -> Result<SurfaceBoundaryTrace, BoundarySurfaceError> {
    let mut samples = Vec::with_capacity(count);
    for index in 0..count {
        let parameter = index as f32 / (count - 1) as f32;
        let uv = match side {
            0 => [parameter, 0.0],
            1 => [1.0, parameter],
            2 => [parameter, 1.0],
            _ => [0.0, parameter],
        };
        let jet = evaluate_nurbs_surface_jet(surface, uv[0], uv[1])
            .map_err(|_| BoundarySurfaceError::Verification)?;
        let (tangent, second) = if side == 0 || side == 2 {
            (jet.derivative_u, jet.derivative_vv)
        } else {
            (jet.derivative_v, jet.derivative_uu)
        };
        let tangent_length_squared = tangent.dot(tangent);
        if !tangent_length_squared.is_finite() || tangent_length_squared <= f32::EPSILON {
            return Err(BoundarySurfaceError::Verification);
        }
        let tangent = unit(tangent)?;
        samples.push(SurfaceBoundaryDifferential {
            point: jet.point,
            boundary_tangent: tangent,
            normal: jet.normal,
            cross_boundary_curvature: jet.normal
                * (second.dot(jet.normal) / tangent_length_squared),
        });
    }
    Ok(SurfaceBoundaryTrace {
        samples,
        closed: false,
    })
}

fn comparison_traces(
    source: &[SurfaceBoundaryDifferential],
    generated: &[SurfaceBoundaryDifferential],
    level: SurfaceContinuityLevel,
) -> (SurfaceBoundaryTrace, SurfaceBoundaryTrace) {
    let range = if level >= SurfaceContinuityLevel::G1 && source.len() > 4 {
        1..source.len() - 1
    } else {
        0..source.len()
    };
    (
        SurfaceBoundaryTrace {
            samples: source[range.clone()].to_vec(),
            closed: false,
        },
        SurfaceBoundaryTrace {
            samples: generated[range].to_vec(),
            closed: false,
        },
    )
}

fn unit(value: XYZ<f32>) -> Result<XYZ<f32>, BoundarySurfaceError> {
    let length = value.length();
    if length.is_finite() && length > f32::EPSILON {
        Ok(value / length)
    } else {
        Err(BoundarySurfaceError::Verification)
    }
}
