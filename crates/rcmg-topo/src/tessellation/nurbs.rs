//! 矩形修剪 NURBS 面的无裂缝误差受控网格化。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_surface::{NurbsSurface, evaluate_nurbs_surface_jet};

use crate::{BRepTopology, ExactParameterFaceDomain, FaceId, PCurveDomainOptions};

use super::{
    TessellationError, TessellationOptions,
    work::{self, TessellationWorkError},
};

/// 已验证 NURBS 曲面的两个原生参数域。
struct SurfaceParameterDomain {
    u: (f32, f32),
    v: (f32, f32),
}

pub(super) fn tessellate<E>(
    topology: &BRepTopology,
    face_id: FaceId,
    surface: &NurbsSurface,
    options: TessellationOptions,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationWorkError<E>> {
    let parameter_domain = validate_surface(surface)?;
    let u_range = parameter_domain.u;
    let v_range = parameter_domain.v;
    validate_rectangular_trim(topology, face_id, u_range, v_range, options)?;
    let maximum_depth = options.max_curve_depth.min(10);
    let mut subdivisions = 1_usize;
    for depth in 0..=maximum_depth {
        // 逻辑工作先检查，再进入原网格；停止不因几何结果退款。
        work::charge(work, Some(face_id), 1)?;
        subdivisions = 1_usize << depth;
        if grid_within_tolerance(
            surface,
            u_range,
            v_range,
            subdivisions,
            options.chord_tolerance,
            face_id,
            work,
        )? || depth == maximum_depth
        {
            break;
        }
    }
    work::charge(work, Some(face_id), 1)?;
    let mut points = Vec::with_capacity((subdivisions + 1) * (subdivisions + 1));
    for u_index in 0..=subdivisions {
        let u = interpolate(u_range, u_index as f32 / subdivisions as f32);
        for v_index in 0..=subdivisions {
            let v = interpolate(v_range, v_index as f32 / subdivisions as f32);
            work::charge(work, Some(face_id), 2)?;
            points.push(surface.evaluate(u, v));
        }
    }
    let stride = subdivisions + 1;
    work::charge(work, Some(face_id), 1)?;
    let mut triangles = Vec::with_capacity(subdivisions * subdivisions * 2);
    for u in 0..subdivisions {
        for v in 0..subdivisions {
            let a = points[u * stride + v];
            let b = points[(u + 1) * stride + v];
            let c = points[(u + 1) * stride + v + 1];
            let d = points[u * stride + v + 1];
            work::charge(work, Some(face_id), 2)?;
            triangles.push([a, b, c]);
            triangles.push([a, c, d]);
        }
    }
    Ok(triangles)
}

fn validate_surface(surface: &NurbsSurface) -> Result<SurfaceParameterDomain, TessellationError> {
    let u_count = surface.control_points.len();
    let v_count = surface.control_points.first().map(Vec::len).unwrap_or(0);
    if u_count <= surface.u_degree
        || v_count <= surface.v_degree
        || surface.u_knots.len() != u_count + surface.u_degree + 1
        || surface.v_knots.len() != v_count + surface.v_degree + 1
    {
        return Err(TessellationError::InvalidTopology("NURBS 曲面布局无效"));
    }
    let u_range = (surface.u_knots[surface.u_degree], surface.u_knots[u_count]);
    let v_range = (surface.v_knots[surface.v_degree], surface.v_knots[v_count]);
    if evaluate_nurbs_surface_jet(surface, u_range.0, v_range.0).is_err() {
        return Err(TessellationError::InvalidTopology("NURBS 曲面微分布局无效"));
    }
    Ok(SurfaceParameterDomain {
        u: u_range,
        v: v_range,
    })
}

fn validate_rectangular_trim(
    topology: &BRepTopology,
    face_id: FaceId,
    u_range: (f32, f32),
    v_range: (f32, f32),
    options: TessellationOptions,
) -> Result<(), TessellationError> {
    let exact = ExactParameterFaceDomain::from_topology(topology, face_id)
        .map_err(|_| TessellationError::InvalidTrim("NURBS 面 p-curve 域无效"))?;
    if !exact.holes.is_empty() {
        return Err(TessellationError::UnsupportedSurface(
            "带孔 NURBS 修剪面尚未注册 Provider",
        ));
    }
    let domain = exact
        .tessellate(PCurveDomainOptions {
            tolerance: options.chord_tolerance,
            max_depth: options.max_curve_depth.min(u8::MAX as usize) as u8,
        })
        .map_err(|_| TessellationError::InvalidTrim("NURBS 面 p-curve 离散失败"))?;
    let tolerance = options.chord_tolerance.max(1.0e-6);
    let mut corners = [false; 4];
    for point in domain.boundary_samples() {
        let on_u_min = (point[0] - u_range.0).abs() <= tolerance;
        let on_u_max = (point[0] - u_range.1).abs() <= tolerance;
        let on_v_min = (point[1] - v_range.0).abs() <= tolerance;
        let on_v_max = (point[1] - v_range.1).abs() <= tolerance;
        if !(on_u_min || on_u_max || on_v_min || on_v_max) {
            return Err(TessellationError::UnsupportedSurface(
                "任意修剪 NURBS 面尚未注册 Provider",
            ));
        }
        corners[0] |= on_u_min && on_v_min;
        corners[1] |= on_u_max && on_v_min;
        corners[2] |= on_u_max && on_v_max;
        corners[3] |= on_u_min && on_v_max;
    }
    if corners.iter().any(|found| !found) {
        return Err(TessellationError::InvalidTrim("NURBS 面矩形参数域缺少角点"));
    }
    Ok(())
}

fn grid_within_tolerance<E>(
    surface: &NurbsSurface,
    u_range: (f32, f32),
    v_range: (f32, f32),
    subdivisions: usize,
    tolerance: f32,
    face_id: FaceId,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<bool, TessellationWorkError<E>> {
    for u_index in 0..subdivisions {
        let u0 = interpolate(u_range, u_index as f32 / subdivisions as f32);
        let u1 = interpolate(u_range, (u_index + 1) as f32 / subdivisions as f32);
        for v_index in 0..subdivisions {
            let v0 = interpolate(v_range, v_index as f32 / subdivisions as f32);
            let v1 = interpolate(v_range, (v_index + 1) as f32 / subdivisions as f32);
            work::charge(work, Some(face_id), 4)?;
            let corners = [
                surface.evaluate(u0, v0),
                surface.evaluate(u1, v0),
                surface.evaluate(u1, v1),
                surface.evaluate(u0, v1),
            ];
            for (u_fraction, v_fraction) in
                [(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5), (0.5, 0.5)]
            {
                work::charge(work, Some(face_id), 1)?;
                let actual =
                    surface.evaluate(u0 + (u1 - u0) * u_fraction, v0 + (v1 - v0) * v_fraction);
                let bilinear = corners[0] * ((1.0 - u_fraction) * (1.0 - v_fraction))
                    + corners[1] * (u_fraction * (1.0 - v_fraction))
                    + corners[2] * (u_fraction * v_fraction)
                    + corners[3] * ((1.0 - u_fraction) * v_fraction);
                if (actual - bilinear).length() > tolerance {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}

fn interpolate(range: (f32, f32), parameter: f32) -> f32 {
    range.0 + (range.1 - range.0) * parameter
}
