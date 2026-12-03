//! 球面角补片的周期安全 PCurve 构造。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_surface::SphericalSurface;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeOrientation, FaceId, LoopId, ParametricCurve2D,
};

use crate::ExactFeatureError;

use super::super::{kernel, kernel_display};

const MAX_DEPTH: u8 = 18;

struct ParameterPolyline {
    parameters: Vec<f32>,
    points: Vec<[f32; 2]>,
    max_deviation: f32,
}

/// 在一个共享周期窗口中构造球面补片的全部参数边。
pub(super) fn populate_sphere_patch_pcurves(
    topology: &mut BRepTopology,
    face_id: FaceId,
    loop_id: LoopId,
    sphere: SphericalSurface<f32>,
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    let occurrences = topology
        .loops
        .get(loop_id.0)
        .ok_or(ExactFeatureError::InvalidInput)?
        .edges
        .clone();
    topology.pcurves.retain(|pcurve| pcurve.face_id != face_id);
    let parameter_tolerance = (tolerance / sphere.radius.abs()).max(1.0e-6);
    let mut first_loop_point: Option<[f32; 2]> = None;
    let mut previous_loop_point: Option<[f32; 2]> = None;
    for (edge_index, occurrence) in occurrences.into_iter().enumerate() {
        let edge = topology
            .edges
            .get(occurrence.edge_id.0)
            .ok_or(ExactFeatureError::InvalidInput)?;
        let mut polyline = parameter_polyline(
            &edge.curve,
            edge.parameter_range,
            sphere,
            parameter_tolerance,
            tolerance,
        )?;
        let oriented_start_index = match occurrence.orientation {
            EdgeOrientation::Forward => 0,
            EdgeOrientation::Reversed => polyline.points.len() - 1,
        };
        if let Some(previous) = previous_loop_point {
            let shift = period_shift(polyline.points[oriented_start_index][0], previous[0]);
            for point in &mut polyline.points {
                point[0] += shift;
            }
        }
        let oriented_end_index = match occurrence.orientation {
            EdgeOrientation::Forward => polyline.points.len() - 1,
            EdgeOrientation::Reversed => 0,
        };
        let oriented_start = polyline.points[oriented_start_index];
        first_loop_point.get_or_insert(oriented_start);
        previous_loop_point = Some(polyline.points[oriented_end_index]);
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index,
            edge_id: occurrence.edge_id,
            curve: ParametricCurve2D::AdaptivePolyline {
                parameters: polyline.parameters,
                points: polyline.points,
                max_deviation: polyline.max_deviation,
            },
            parameter_range: edge.parameter_range,
        });
    }
    let (Some(first), Some(last)) = (first_loop_point, previous_loop_point) else {
        return Err(kernel("FILLET_CORNER_SPHERE_PCURVE", "球面补片参数环为空"));
    };
    let closed_last = [last[0] + period_shift(last[0], first[0]), last[1]];
    if distance2(first, closed_last) > parameter_tolerance * 16.0 {
        return Err(kernel(
            "FILLET_CORNER_SPHERE_PCURVE",
            "球面补片参数曲线未在同一周期窗口闭合",
        ));
    }
    Ok(())
}

fn parameter_polyline(
    curve: &CurveGeometry,
    range: (f32, f32),
    sphere: SphericalSurface<f32>,
    parameter_tolerance: f32,
    surface_tolerance: f32,
) -> Result<ParameterPolyline, ExactFeatureError> {
    certify_spherical_curve(curve, range, sphere, surface_tolerance)?;
    let first_point = evaluate_arc(curve, range.0)?;
    let last_point = evaluate_arc(curve, range.1)?;
    let first_uv = project_checked(sphere, first_point, surface_tolerance)?;
    let mut last_uv = project_checked(sphere, last_point, surface_tolerance)?;
    last_uv[0] += period_shift(last_uv[0], first_uv[0]);
    let mut polyline = ParameterPolyline {
        parameters: vec![range.0],
        points: vec![first_uv],
        max_deviation: 0.0,
    };
    subdivide_segment(
        Subdivision {
            curve,
            sphere,
            parameter_tolerance,
            surface_tolerance,
        },
        range.0,
        first_uv,
        range.1,
        last_uv,
        0,
        &mut polyline,
    )?;
    Ok(polyline)
}

#[derive(Clone, Copy)]
struct Subdivision<'a> {
    curve: &'a CurveGeometry,
    sphere: SphericalSurface<f32>,
    parameter_tolerance: f32,
    surface_tolerance: f32,
}

fn subdivide_segment(
    context: Subdivision<'_>,
    first_parameter: f32,
    first_uv: [f32; 2],
    last_parameter: f32,
    last_uv: [f32; 2],
    depth: u8,
    output: &mut ParameterPolyline,
) -> Result<(), ExactFeatureError> {
    let middle_parameter = (first_parameter + last_parameter) * 0.5;
    let chord_middle = [
        (first_uv[0] + last_uv[0]) * 0.5,
        (first_uv[1] + last_uv[1]) * 0.5,
    ];
    let middle_uv = subdivision_sample(context, middle_parameter, chord_middle)?;
    let quarter_parameter = first_parameter + (last_parameter - first_parameter) * 0.25;
    let quarter_chord = lerp2(first_uv, last_uv, 0.25);
    let quarter_uv = subdivision_sample(context, quarter_parameter, quarter_chord)?;
    let three_quarter_parameter = first_parameter + (last_parameter - first_parameter) * 0.75;
    let three_quarter_chord = lerp2(first_uv, last_uv, 0.75);
    let three_quarter_uv =
        subdivision_sample(context, three_quarter_parameter, three_quarter_chord)?;
    let deviation = distance2(middle_uv, chord_middle)
        .max(distance2(quarter_uv, quarter_chord))
        .max(distance2(three_quarter_uv, three_quarter_chord));
    if deviation > context.parameter_tolerance && depth < MAX_DEPTH {
        subdivide_segment(
            Subdivision { ..context },
            first_parameter,
            first_uv,
            middle_parameter,
            middle_uv,
            depth + 1,
            output,
        )?;
        subdivide_segment(
            context,
            middle_parameter,
            middle_uv,
            last_parameter,
            last_uv,
            depth + 1,
            output,
        )?;
    } else {
        if deviation > context.parameter_tolerance {
            return Err(kernel(
                "FILLET_CORNER_SPHERE_PCURVE_DEPTH",
                "球面补片参数曲线在深度预算内未达到弦偏差要求",
            ));
        }
        output.max_deviation = output.max_deviation.max(deviation);
        output.parameters.push(last_parameter);
        output.points.push(last_uv);
    }
    Ok(())
}

fn subdivision_sample(
    context: Subdivision<'_>,
    parameter: f32,
    chord_point: [f32; 2],
) -> Result<[f32; 2], ExactFeatureError> {
    let point = evaluate_arc(context.curve, parameter)?;
    let mut uv = project_checked(context.sphere, point, context.surface_tolerance)?;
    uv[0] += period_shift(uv[0], chord_point[0]);
    Ok(uv)
}

fn lerp2(first: [f32; 2], second: [f32; 2], factor: f32) -> [f32; 2] {
    [
        first[0] + (second[0] - first[0]) * factor,
        first[1] + (second[1] - first[1]) * factor,
    ]
}

fn evaluate_arc(curve: &CurveGeometry, parameter: f32) -> Result<XYZ<f32>, ExactFeatureError> {
    match curve {
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            ..
        } => {
            let second = normal.cross(*reference_direction).normalize();
            Ok(*center
                + *reference_direction * (parameter.cos() * *radius)
                + second * (parameter.sin() * *radius))
        }
        CurveGeometry::Nurbs(value) => Ok(value.evaluate(parameter)),
        _ => Err(kernel(
            "FILLET_CORNER_SPHERE_EDGE",
            "球面角补片边界必须是解析圆弧或经证明的有理 Bezier 球面弧",
        )),
    }
}

fn certify_spherical_curve(
    curve: &CurveGeometry,
    range: (f32, f32),
    sphere: SphericalSurface<f32>,
    tolerance: f32,
) -> Result<(), ExactFeatureError> {
    let CurveGeometry::Nurbs(curve) = curve else {
        return Ok(());
    };
    let degree = curve.degree();
    if degree == 0
        || curve.control_points().len() != degree + 1
        || curve.knots().len() != 2 * (degree + 1)
        || curve.knots()[..=degree]
            .iter()
            .any(|value| (*value - range.0).abs() > f32::EPSILON)
        || curve.knots()[degree + 1..]
            .iter()
            .any(|value| (*value - range.1).abs() > f32::EPSILON)
        || curve.weights().iter().any(|weight| *weight <= 0.0)
    {
        return Err(kernel(
            "FILLET_CORNER_SPHERE_BEZIER",
            "球面 NURBS 边必须是正权重单段 clamped Bezier",
        ));
    }
    let doubled_degree = degree * 2;
    let maximum_weight = curve.weights().iter().copied().fold(0.0_f32, f32::max);
    let scale = sphere.radius * sphere.radius * maximum_weight * maximum_weight;
    let mut maximum_residual = 0.0_f32;
    for coefficient_index in 0..=doubled_degree {
        let mut coefficient = 0.0;
        for first_index in 0..=degree {
            let Some(second_index) = coefficient_index.checked_sub(first_index) else {
                continue;
            };
            if second_index > degree {
                continue;
            }
            let factor = binomial(degree, first_index) * binomial(degree, second_index)
                / binomial(doubled_degree, coefficient_index);
            coefficient += factor
                * sphere_polar(
                    sphere,
                    curve.control_points()[first_index],
                    curve.weights()[first_index],
                    curve.control_points()[second_index],
                    curve.weights()[second_index],
                );
        }
        maximum_residual = maximum_residual.max(coefficient.abs() / scale);
    }
    if !maximum_residual.is_finite() || maximum_residual > tolerance * 16.0 {
        return Err(kernel_display(
            "FILLET_CORNER_SPHERE_BEZIER",
            format_args!("有理 Bezier 边未通过全区间球面二次型认证：residual={maximum_residual:e}"),
        ));
    }
    Ok(())
}

fn sphere_polar(
    sphere: SphericalSurface<f32>,
    first: XYZ<f32>,
    first_weight: f32,
    second: XYZ<f32>,
    second_weight: f32,
) -> f32 {
    let first_numerator = (first - sphere.center) * first_weight;
    let second_numerator = (second - sphere.center) * second_weight;
    first_numerator.dot(second_numerator)
        - sphere.radius * sphere.radius * first_weight * second_weight
}

fn binomial(degree: usize, index: usize) -> f32 {
    if index > degree {
        return 0.0;
    }
    let reduced = index.min(degree - index);
    (1..=reduced).fold(1.0, |value, step| {
        value * (degree + 1 - step) as f32 / step as f32
    })
}

fn project_checked(
    sphere: SphericalSurface<f32>,
    point: XYZ<f32>,
    tolerance: f32,
) -> Result<[f32; 2], ExactFeatureError> {
    let (u, v) = sphere.project_point_uv_refined(point);
    let uv = [u, v];
    let residual = (sphere.evaluate(u, v) - point).length();
    let radial_residual = sphere.distance_to_surface(point);
    let longitude_scale = sphere.derivative_u(u, v).length();
    let coordinate_scale = point
        .x
        .abs()
        .max(point.y.abs())
        .max(point.z.abs())
        .max(sphere.center.x.abs())
        .max(sphere.center.y.abs())
        .max(sphere.center.z.abs())
        .max(sphere.radius.abs())
        .max(1.0);
    let roundoff_bound = f32::EPSILON * coordinate_scale * 8.0;
    if !u.is_finite() || !v.is_finite() || residual > tolerance + roundoff_bound {
        return Err(kernel_display(
            "FILLET_CORNER_SPHERE_PCURVE_RESIDUAL",
            format_args!(
                "球面参数曲线反求没有通过三维残差验证：residual={residual:e}, radial_residual={radial_residual:e}, tolerance={tolerance:e}, uv=({u:e}, {v:e}), point=({:e}, {:e}, {:e})",
                point.x, point.y, point.z
            ),
        ));
    }
    if longitude_scale <= tolerance.max(sphere.radius.abs() * 1.0e-6) {
        return Err(kernel_display(
            "FILLET_CORNER_SPHERE_PCURVE_POLE",
            format_args!(
                "球面参数曲线经过经度奇点：longitude_scale={longitude_scale:e}, tolerance={tolerance:e}, uv=({u:e}, {v:e})"
            ),
        ));
    }
    Ok(uv)
}

fn period_shift(value: f32, reference: f32) -> f32 {
    ((reference - value) / core::f32::consts::TAU).round() * core::f32::consts::TAU
}

fn distance2(first: [f32; 2], second: [f32; 2]) -> f32 {
    let u = first[0] - second[0];
    let v = first[1] - second[1];
    (u * u + v * v).sqrt()
}
