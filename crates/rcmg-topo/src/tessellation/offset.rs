//! 任意裁剪偏移曲面的参数域网格化。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;

use crate::{BRepTopology, ExactParameterFaceDomain, FaceId, PCurveDomainOptions, SurfaceGeometry};

use super::{TessellationError, TessellationOptions, curve, loft, polygon, sweep};

pub(super) fn tessellate(
    topology: &BRepTopology,
    face_id: FaceId,
    base: &SurfaceGeometry,
    distance: f32,
    options: TessellationOptions,
) -> Result<Vec<[XYZ<f32>; 3]>, TessellationError> {
    let exact = ExactParameterFaceDomain::from_topology(topology, face_id)
        .map_err(|_| TessellationError::InvalidTrim("偏移面 p-curve 域无效"))?;
    let domain = exact
        .tessellate(PCurveDomainOptions {
            tolerance: options.chord_tolerance,
            max_depth: options.max_curve_depth.min(u8::MAX as usize) as u8,
        })
        .map_err(|_| TessellationError::InvalidTrim("偏移面 p-curve 离散失败"))?;
    let ring = |points: &[[f32; 2]]| {
        points
            .iter()
            .map(|uv| polygon::Vertex {
                uv: *uv,
                world: XYZ::new(uv[0], uv[1], 0.0),
                boundary_edge: None,
            })
            .collect::<Vec<_>>()
    };
    let uv_triangles = polygon::triangulate(
        ring(domain.outer_points()),
        domain.hole_points().map(ring).collect(),
    )?;
    let mut triangles = uv_triangles
        .into_iter()
        .map(|item| {
            [
                [item[0].x, item[0].y],
                [item[1].x, item[1].y],
                [item[2].x, item[2].y],
            ]
        })
        .collect::<Vec<_>>();
    for _ in 0..options.max_curve_depth.min(8) {
        if triangles
            .iter()
            .all(|triangle| within_tolerance(base, distance, *triangle, options.chord_tolerance))
        {
            break;
        }
        triangles = triangles.into_iter().flat_map(subdivide).collect();
    }
    triangles
        .into_iter()
        .map(|triangle| {
            Ok([
                offset_point(base, triangle[0], distance)?,
                offset_point(base, triangle[1], distance)?,
                offset_point(base, triangle[2], distance)?,
            ])
        })
        .collect()
}

fn within_tolerance(
    base: &SurfaceGeometry,
    distance: f32,
    triangle: [[f32; 2]; 3],
    tolerance: f32,
) -> bool {
    let vertices = triangle.map(|uv| offset_point(base, uv, distance));
    let [Ok(a), Ok(b), Ok(c)] = vertices else {
        return false;
    };
    let Ok(actual) = offset_point(base, centroid(triangle), distance) else {
        return false;
    };
    let linear = XYZ::new(
        (a.x + b.x + c.x) / 3.0,
        (a.y + b.y + c.y) / 3.0,
        (a.z + b.z + c.z) / 3.0,
    );
    (actual - linear).length() <= tolerance
}

fn offset_point(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
    distance: f32,
) -> Result<XYZ<f32>, TessellationError> {
    let point = surface_point(surface, uv)?;
    Ok(point + surface_normal(surface, uv)? * distance)
}

fn surface_normal(surface: &SurfaceGeometry, uv: [f32; 2]) -> Result<XYZ<f32>, TessellationError> {
    if let SurfaceGeometry::RationalTriangularBezier(surface) = surface {
        return surface
            .normal(uv[0], uv[1])
            .map_err(|_| TessellationError::InvalidTopology("三角基面法向退化"));
    }
    let step = 1.0e-4;
    let du = surface_point(surface, [uv[0] + step, uv[1]])?
        - surface_point(surface, [uv[0] - step, uv[1]])?;
    let dv = surface_point(surface, [uv[0], uv[1] + step])?
        - surface_point(surface, [uv[0], uv[1] - step])?;
    unit(du.cross(dv)).ok_or(TessellationError::InvalidTopology("偏移面法向退化"))
}

pub(super) fn surface_point(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
) -> Result<XYZ<f32>, TessellationError> {
    Ok(match surface {
        SurfaceGeometry::Offset { base, distance } => offset_point(base, uv, *distance)?,
        SurfaceGeometry::Nurbs(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::RationalTriangularBezier(value) => value
            .evaluate(uv[0], uv[1])
            .map_err(|_| TessellationError::InvalidTrim("三角曲面参数超出定义域"))?,
        SurfaceGeometry::Plane(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Cylinder(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Sphere(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Cone(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Torus(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Revolution(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Loft(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Extrusion(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Ruled(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::CurveExtrusion { profile, direction } => {
            extrusion_point(curve::evaluate(profile, uv[0]), *direction, uv[1])
        }
        SurfaceGeometry::CurveRevolution {
            profile,
            axis_origin,
            axis_direction,
            ..
        } => rotate_about_axis(
            curve::evaluate(profile, uv[0]),
            *axis_origin,
            *axis_direction,
            uv[1],
        ),
        SurfaceGeometry::CurveSweep { profile, law, .. } => {
            let local = curve::evaluate(profile, uv[0]);
            let frame = sweep::frame_at(law, uv[1]);
            frame.origin
                + frame.x_axis * (local.x * frame.scale)
                + frame.y_axis * (local.y * frame.scale)
                + frame.tangent * local.z
        }
        SurfaceGeometry::CurveLoft {
            sections,
            section_parameter_ranges,
            section_parameters,
            closed,
            ruled,
            start_condition,
            end_condition,
        } => {
            let context = loft::LoftEvaluationContext::new(
                sections,
                section_parameter_ranges,
                section_parameters,
                *closed,
                *ruled,
                *start_condition,
                *end_condition,
            );
            loft::evaluate_surface_geometry(&context, uv)?.0
        }
    })
}

/// 固定向量拉伸的唯一提升表达式；保留原f32乘后加次序。
pub(super) fn extrusion_point(point: XYZ<f32>, direction: XYZ<f32>, parameter: f32) -> XYZ<f32> {
    point + direction * parameter
}

fn rotate_about_axis(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let axis = unit(axis).unwrap_or(XYZ::new(0.0, 0.0, 1.0));
    let vector = point - origin;
    origin
        + vector * angle.cos()
        + axis.cross(vector) * angle.sin()
        + axis * axis.dot(vector) * (1.0 - angle.cos())
}

fn subdivide(triangle: [[f32; 2]; 3]) -> [[[f32; 2]; 3]; 4] {
    let ab = midpoint(triangle[0], triangle[1]);
    let bc = midpoint(triangle[1], triangle[2]);
    let ca = midpoint(triangle[2], triangle[0]);
    [
        [triangle[0], ab, ca],
        [ab, triangle[1], bc],
        [ca, bc, triangle[2]],
        [ab, bc, ca],
    ]
}

fn midpoint(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

fn centroid(triangle: [[f32; 2]; 3]) -> [f32; 2] {
    [
        (triangle[0][0] + triangle[1][0] + triangle[2][0]) / 3.0,
        (triangle[0][1] + triangle[1][1] + triangle[2][1]) / 3.0,
    ]
}

fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length > 1.0e-12 && length.is_finite()).then(|| value / length)
}
