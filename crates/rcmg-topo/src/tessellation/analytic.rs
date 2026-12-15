//! 解析参数曲面的修剪域自适应网格化。

extern crate alloc;

mod arc_strip;
mod extrusion;
mod segmented_rectangle;

use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::{TessellationError, TessellationOptions, offset, polygon};
use crate::{BRepTopology, ExactParameterFaceDomain, FaceId, PCurveDomainOptions, SurfaceGeometry};

pub(super) fn tessellate(
    topology: &BRepTopology,
    face_id: FaceId,
    surface: &SurfaceGeometry,
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    let domain = ExactParameterFaceDomain::from_topology(topology, face_id)
        .map_err(|_| TessellationError::InvalidTrim("解析曲面 p-curve 域无效"))?
        .tessellate_periodic(
            PCurveDomainOptions {
                tolerance: options.chord_tolerance.max(1.0e-6),
                max_depth: options.max_curve_depth.min(u8::MAX as usize) as u8,
            },
            crate::surface_u_period(surface),
        )
        .map_err(|_| TessellationError::InvalidTrim("解析曲面 p-curve 离散失败"))?;
    // 有限弧侧壁的两个裁剪区间可能略有错位。先保留各自的端点，不能作 UV 共线清理。
    if domain.hole_points().next().is_none()
        && let Some(strip) = arc_strip::tessellate(surface, domain.outer_points(), options)?
    {
        return Ok(strip);
    }
    if domain.hole_points().next().is_none()
        && let Some((u_range, v_range)) = rectangular_ranges(domain.outer_points())
    {
        return rectangular_grid(surface, u_range, v_range, options);
    }
    // 分段母线的UV共线点仍承载曲面曲率；不能先由平面环清理删成整圈的重合缝角。
    if domain.hole_points().next().is_none()
        && let SurfaceGeometry::CurveExtrusion { profile, direction } = surface
        && let Some(ranges) = segmented_rectangle::ranges(domain.outer_points())
    {
        return extrusion::segmented_strip(
            profile,
            *direction,
            domain.outer_points(),
            ranges,
            options,
        );
    }
    let outer = mapped_ring(domain.outer_points(), surface, options)?;
    let holes = domain
        .hole_points()
        .map(|ring| mapped_ring(ring, surface, options))
        .collect::<Result<Vec<_>, _>>()?;
    polygon::triangulate(outer, holes)
}

fn rectangular_ranges(points: &[[f32; 2]]) -> Option<((f32, f32), (f32, f32))> {
    if points.len() != 4 {
        return None;
    }
    let u_min = points
        .iter()
        .map(|point| point[0])
        .fold(f32::INFINITY, f32::min);
    let u_max = points
        .iter()
        .map(|point| point[0])
        .fold(f32::NEG_INFINITY, f32::max);
    let v_min = points
        .iter()
        .map(|point| point[1])
        .fold(f32::INFINITY, f32::min);
    let v_max = points
        .iter()
        .map(|point| point[1])
        .fold(f32::NEG_INFINITY, f32::max);
    if ![u_min, u_max, v_min, v_max].into_iter().all(f32::is_finite)
        || u_max - u_min <= 1.0e-7
        || v_max - v_min <= 1.0e-7
    {
        return None;
    }
    let tolerance = 1.0e-6 * (u_max - u_min).abs().max((v_max - v_min).abs()).max(1.0);
    let corners = points
        .iter()
        .filter(|point| {
            ((point[0] - u_min).abs() <= tolerance || (point[0] - u_max).abs() <= tolerance)
                && ((point[1] - v_min).abs() <= tolerance || (point[1] - v_max).abs() <= tolerance)
        })
        .count();
    (corners == 4).then_some(((u_min, u_max), (v_min, v_max)))
}

fn rectangular_grid(
    surface: &SurfaceGeometry,
    u_range: (f32, f32),
    v_range: (f32, f32),
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    if let SurfaceGeometry::CurveExtrusion { profile, direction } = surface
        && !matches!(profile, crate::CurveGeometry::Line { .. })
    {
        return extrusion::rectangular_strip(profile, *direction, u_range, v_range, options);
    }
    let [u_steps, v_steps] = grid_steps(surface, u_range, v_range, options)?;
    let mut output = Vec::with_capacity(u_steps * v_steps * 2);
    for u_index in 0..u_steps {
        let u0 = interpolate(u_range, u_index, u_steps);
        let u1 = interpolate(u_range, u_index + 1, u_steps);
        for v_index in 0..v_steps {
            let v0 = interpolate(v_range, v_index, v_steps);
            let v1 = interpolate(v_range, v_index + 1, v_steps);
            let corners = [
                offset::surface_point(surface, [u0, v0])?,
                offset::surface_point(surface, [u1, v0])?,
                offset::surface_point(surface, [u1, v1])?,
                offset::surface_point(surface, [u0, v1])?,
            ];
            push_triangle(&mut output, [corners[0], corners[1], corners[2]]);
            push_triangle(&mut output, [corners[0], corners[2], corners[3]]);
        }
    }
    Ok(output)
}

/// 从原曲面表示证明整片参数映射仿射；不以采样共线替代类型证明。
fn is_affine_patch(surface: &SurfaceGeometry) -> bool {
    matches!(
        surface,
        SurfaceGeometry::Plane(_)
            | SurfaceGeometry::CurveExtrusion {
                profile: crate::CurveGeometry::Line { .. },
                ..
            }
    )
}

fn grid_steps(
    surface: &SurfaceGeometry,
    u_range: (f32, f32),
    v_range: (f32, f32),
    options: TessellationOptions,
) -> Result<[usize; 2], TessellationError> {
    // 整片仿射几何没有弦高曲率；world f32 求值/平均的舍入不能作为几何曲率。
    // 顶点仍走原求值和质量检查；此证明不认证其坐标表示/运算的绝对精度。
    // 一般直纹面可含 uv 混合项，不能因单轴仿射而进入此分支。
    if is_affine_patch(surface) {
        return Ok([1, 1]);
    }
    Ok([
        required_steps(surface, u_range, v_range, true, options)?,
        required_steps(surface, v_range, u_range, false, options)?,
    ])
}

fn required_steps(
    surface: &SurfaceGeometry,
    range: (f32, f32),
    transverse: (f32, f32),
    along_u: bool,
    options: TessellationOptions,
) -> Result<usize, TessellationError> {
    let maximum = 1_usize << options.max_curve_depth.min(12);
    let samples = [
        transverse.0,
        (transverse.0 + transverse.1) * 0.5,
        transverse.1,
    ];
    let mut steps = 1;
    loop {
        let mut acceptable = true;
        for index in 0..steps {
            let start = interpolate(range, index, steps);
            let end = interpolate(range, index + 1, steps);
            let middle = (start + end) * 0.5;
            for other in samples {
                let uv = |value| {
                    if along_u {
                        [value, other]
                    } else {
                        [other, value]
                    }
                };
                let first = offset::surface_point(surface, uv(start))?;
                let last = offset::surface_point(surface, uv(end))?;
                let actual = offset::surface_point(surface, uv(middle))?;
                if (actual - (first + last) * 0.5).length() > options.chord_tolerance {
                    acceptable = false;
                    break;
                }
            }
            if !acceptable {
                break;
            }
        }
        if acceptable {
            return Ok(steps);
        }
        if steps >= maximum {
            return Err(TessellationError::PrecisionLimit);
        }
        steps *= 2;
    }
}

fn interpolate(range: (f32, f32), index: usize, steps: usize) -> f32 {
    range.0 + (range.1 - range.0) * index as f32 / steps as f32
}

fn push_triangle(output: &mut Vec<[XYZ<f32>; 3]>, triangle: [XYZ<f32>; 3]) {
    if (triangle[1] - triangle[0])
        .cross(triangle[2] - triangle[0])
        .length()
        > 1.0e-10
    {
        output.push(triangle);
    }
}

fn mapped_ring(
    points: &[[f32; 2]],
    surface: &SurfaceGeometry,
    options: TessellationOptions,
) -> Result<Vec<polygon::Vertex>, TessellationError> {
    if points.len() < 3 {
        return Err(TessellationError::InvalidTrim("解析曲面修剪环顶点不足"));
    }
    let mut result = Vec::new();
    for index in 0..points.len() {
        let start = points[index];
        let end = points[(index + 1) % points.len()];
        if result.is_empty() {
            result.push(vertex(surface, start)?);
        }
        subdivide(
            surface,
            start,
            end,
            options.chord_tolerance,
            options.max_curve_depth,
            &mut result,
        )?;
    }
    if result.len() > 2 && close(result[0].uv, result[result.len() - 1].uv) {
        result.pop();
    }
    if result.len() < 3 {
        return Err(TessellationError::InvalidTrim("解析曲面修剪环映射退化"));
    }
    Ok(result)
}

fn subdivide(
    surface: &SurfaceGeometry,
    start: [f32; 2],
    end: [f32; 2],
    tolerance: f32,
    depth: usize,
    output: &mut Vec<polygon::Vertex>,
) -> Result<(), TessellationError> {
    let start_world = offset::surface_point(surface, start)?;
    let end_world = offset::surface_point(surface, end)?;
    let middle = [(start[0] + end[0]) * 0.5, (start[1] + end[1]) * 0.5];
    let middle_world = offset::surface_point(surface, middle)?;
    let deviation = (middle_world - (start_world + end_world) * 0.5).length();
    if depth == 0 || deviation <= tolerance {
        output.push(polygon::Vertex {
            uv: end,
            world: end_world,
            boundary_edge: None,
        });
        return Ok(());
    }
    subdivide(surface, start, middle, tolerance, depth - 1, output)?;
    subdivide(surface, middle, end, tolerance, depth - 1, output)
}

fn vertex(surface: &SurfaceGeometry, uv: [f32; 2]) -> Result<polygon::Vertex, TessellationError> {
    Ok(polygon::Vertex {
        uv,
        world: offset::surface_point(surface, uv)?,
        boundary_edge: None,
    })
}

fn close(first: [f32; 2], second: [f32; 2]) -> bool {
    (first[0] - second[0])
        .abs()
        .max((first[1] - second[1]).abs())
        <= 1.0e-7
}

#[cfg(test)]
mod affine_tests;

#[cfg(test)]
mod precision_contract_tests;

#[cfg(test)]
mod extrusion_tests;

#[cfg(test)]
mod segmented_rectangle_tests;
