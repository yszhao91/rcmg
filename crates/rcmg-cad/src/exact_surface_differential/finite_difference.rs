//! 原中心/单边一阶与二阶差分；正文从公共求值器原样分离。
use super::{ExactSurfaceDifferentialError, evaluate_surface_point};
use rcmg_core::XYZ;
use rcmg_topo::SurfaceGeometry;

pub(super) fn first_derivative(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
    direction: [f32; 2],
    point: XYZ<f32>,
    step: f32,
) -> Result<XYZ<f32>, ExactSurfaceDifferentialError> {
    let minus = evaluate_offset(surface, uv, direction, -step);
    let plus = evaluate_offset(surface, uv, direction, step);
    if let (Ok(before), Ok(after)) = (minus, plus) {
        return Ok((after - before) / (2.0 * step));
    }
    if let (Ok(first), Ok(second)) = (
        evaluate_offset(surface, uv, direction, step),
        evaluate_offset(surface, uv, direction, step * 2.0),
    ) {
        return Ok((point * -3.0 + first * 4.0 - second) / (2.0 * step));
    }
    if let (Ok(first), Ok(second)) = (
        evaluate_offset(surface, uv, direction, -step),
        evaluate_offset(surface, uv, direction, -step * 2.0),
    ) {
        return Ok((point * 3.0 - first * 4.0 + second) / (2.0 * step));
    }
    Err(ExactSurfaceDifferentialError::DerivativeUnavailable)
}

pub(super) fn second_derivative(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
    direction: [f32; 2],
    point: XYZ<f32>,
    step: f32,
) -> Result<XYZ<f32>, ExactSurfaceDifferentialError> {
    if let (Ok(before), Ok(after)) = (
        evaluate_offset(surface, uv, direction, -step),
        evaluate_offset(surface, uv, direction, step),
    ) {
        return Ok((before - point * 2.0 + after) / (step * step));
    }
    let forward =
        [1.0, 2.0, 3.0].map(|factor| evaluate_offset(surface, uv, direction, step * factor));
    if let [Ok(first), Ok(second), Ok(third)] = forward {
        return Ok((point * 2.0 - first * 5.0 + second * 4.0 - third) / (step * step));
    }
    let backward =
        [1.0, 2.0, 3.0].map(|factor| evaluate_offset(surface, uv, direction, -step * factor));
    if let [Ok(first), Ok(second), Ok(third)] = backward {
        return Ok((point * 2.0 - first * 5.0 + second * 4.0 - third) / (step * step));
    }
    Err(ExactSurfaceDifferentialError::DerivativeUnavailable)
}

fn evaluate_offset(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
    direction: [f32; 2],
    distance: f32,
) -> Result<XYZ<f32>, ExactSurfaceDifferentialError> {
    evaluate_surface_point(
        surface,
        [
            uv[0] + direction[0] * distance,
            uv[1] + direction[1] * distance,
        ],
    )
}
