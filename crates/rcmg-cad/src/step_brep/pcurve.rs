//! STEP 解析曲面边界的自适应参数曲线构建。

use alloc::format;
use alloc::vec::Vec;

use rcmg_core::{RcmgError, Result};
use rcmg_topo::{
    BRepPCurve, BRepTopology, FaceId, ParametricCurve2D, SurfaceGeometry, evaluate_curve,
};

use crate::{
    ExactAnalyticSurface, populate_planar_face_pcurves, supports_surface_parameterization,
    unwrap_surface_parameters,
};

const MAX_DEPTH: u8 = 18;

pub(crate) fn populate_imported_face_pcurves(
    topology: &mut BRepTopology,
    face_id: FaceId,
    tolerance: f32,
) -> Result<()> {
    let face = topology
        .faces
        .get(face_id.0)
        .cloned()
        .ok_or(RcmgError::InvalidReference)?;
    if let SurfaceGeometry::Plane(surface) = &face.surface {
        return populate_planar_face_pcurves(
            topology,
            face_id,
            surface.origin,
            surface.u_axis,
            surface.v_axis,
            tolerance,
        )
        .map_err(|error| parse_error(format!("平面 pcurve 失败: {error}")));
    }
    if !supports_surface_parameterization(&face.surface) {
        return Err(parse_error("STEP 曲面类型尚无反参数化实现"));
    }
    let loops = core::iter::once(face.outer_loop)
        .chain(face.inner_loops.iter().copied())
        .collect::<Vec<_>>();
    for loop_id in loops {
        let occurrences = topology
            .loops
            .get(loop_id.0)
            .ok_or(RcmgError::InvalidReference)?
            .edges
            .clone();
        for (edge_index, occurrence) in occurrences.into_iter().enumerate() {
            let edge = topology
                .edges
                .get(occurrence.edge_id.0)
                .cloned()
                .ok_or(RcmgError::InvalidReference)?;
            let curve = adaptive_pcurve(
                &edge.curve,
                edge.parameter_range,
                &face.surface,
                tolerance.max(1.0e-6),
            )?;
            topology.add_pcurve(BRepPCurve {
                face_id,
                loop_id,
                edge_index,
                edge_id: edge.id,
                curve,
                parameter_range: edge.parameter_range,
            });
        }
    }
    Ok(())
}

fn adaptive_pcurve(
    curve: &rcmg_topo::CurveGeometry,
    range: (f32, f32),
    surface: &SurfaceGeometry,
    tolerance: f32,
) -> Result<ParametricCurve2D> {
    let start = inverse(surface, evaluate_curve(curve, range.0), tolerance)?;
    let middle_parameter = (range.0 + range.1) * 0.5;
    let middle = unwrap(
        inverse(surface, evaluate_curve(curve, middle_parameter), tolerance)?,
        start,
        surface,
    );
    let end_target = [middle[0] * 2.0 - start[0], middle[1] * 2.0 - start[1]];
    let end = unwrap(
        inverse(surface, evaluate_curve(curve, range.1), tolerance)?,
        end_target,
        surface,
    );
    let mut parameters = alloc::vec![range.0];
    let mut points = alloc::vec![start];
    let mut maximum_deviation = 0.0_f32;
    subdivide(
        curve,
        surface,
        range.0,
        start,
        range.1,
        end,
        tolerance,
        0,
        &mut parameters,
        &mut points,
        &mut maximum_deviation,
    )?;
    Ok(ParametricCurve2D::AdaptivePolyline {
        parameters,
        points,
        max_deviation: maximum_deviation.max(f32::EPSILON),
    })
}

#[allow(clippy::too_many_arguments)]
fn subdivide(
    curve: &rcmg_topo::CurveGeometry,
    surface: &SurfaceGeometry,
    start_parameter: f32,
    start: [f32; 2],
    end_parameter: f32,
    end: [f32; 2],
    tolerance: f32,
    depth: u8,
    parameters: &mut Vec<f32>,
    points: &mut Vec<[f32; 2]>,
    maximum_deviation: &mut f32,
) -> Result<()> {
    let first_parameter = start_parameter * 0.75 + end_parameter * 0.25;
    let middle_parameter = (start_parameter + end_parameter) * 0.5;
    let third_parameter = start_parameter * 0.25 + end_parameter * 0.75;
    let first = mapped(
        curve,
        surface,
        first_parameter,
        interpolate(start, end, 0.25),
        tolerance,
    )?;
    let middle = mapped(
        curve,
        surface,
        middle_parameter,
        interpolate(start, end, 0.5),
        tolerance,
    )?;
    let third = mapped(
        curve,
        surface,
        third_parameter,
        interpolate(start, end, 0.75),
        tolerance,
    )?;
    let deviation = point_segment_distance(first, start, end)
        .max(point_segment_distance(middle, start, end))
        .max(point_segment_distance(third, start, end));
    *maximum_deviation = maximum_deviation.max(deviation);
    if deviation <= tolerance {
        parameters.push(end_parameter);
        points.push(end);
        return Ok(());
    }
    if depth >= MAX_DEPTH {
        return Err(parse_error(format!(
            "pcurve 自适应细分达到深度上限，偏差 {deviation} > {tolerance}",
        )));
    }
    subdivide(
        curve,
        surface,
        start_parameter,
        start,
        middle_parameter,
        middle,
        tolerance,
        depth + 1,
        parameters,
        points,
        maximum_deviation,
    )?;
    subdivide(
        curve,
        surface,
        middle_parameter,
        middle,
        end_parameter,
        end,
        tolerance,
        depth + 1,
        parameters,
        points,
        maximum_deviation,
    )
}

fn mapped(
    curve: &rcmg_topo::CurveGeometry,
    surface: &SurfaceGeometry,
    parameter: f32,
    target: [f32; 2],
    tolerance: f32,
) -> Result<[f32; 2]> {
    inverse(surface, evaluate_curve(curve, parameter), tolerance)
        .map(|point| unwrap(point, target, surface))
}

fn inverse(
    surface: &SurfaceGeometry,
    point: rcmg_core::XYZ<f32>,
    tolerance: f32,
) -> Result<[f32; 2]> {
    ExactAnalyticSurface::project_geometry(surface, point, tolerance)
        .map(|value| value.0)
        .map_err(|error| parse_error(format!("曲面反参数化失败: {error}")))
}

fn unwrap(point: [f32; 2], target: [f32; 2], surface: &SurfaceGeometry) -> [f32; 2] {
    unwrap_surface_parameters(surface, point, target)
}

fn interpolate(start: [f32; 2], end: [f32; 2], parameter: f32) -> [f32; 2] {
    [
        start[0] + (end[0] - start[0]) * parameter,
        start[1] + (end[1] - start[1]) * parameter,
    ]
}

fn point_segment_distance(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> f32 {
    let direction = [end[0] - start[0], end[1] - start[1]];
    let length_squared = direction[0] * direction[0] + direction[1] * direction[1];
    if length_squared <= 1.0e-20 {
        return ((point[0] - start[0]).powi(2) + (point[1] - start[1]).powi(2)).sqrt();
    }
    let ratio = (((point[0] - start[0]) * direction[0] + (point[1] - start[1]) * direction[1])
        / length_squared)
        .clamp(0.0, 1.0);
    let closest = [
        start[0] + direction[0] * ratio,
        start[1] + direction[1] * ratio,
    ];
    ((point[0] - closest[0]).powi(2) + (point[1] - closest[1]).powi(2)).sqrt()
}

fn parse_error(message: impl Into<alloc::string::String>) -> RcmgError {
    RcmgError::ParseError(message.into())
}
