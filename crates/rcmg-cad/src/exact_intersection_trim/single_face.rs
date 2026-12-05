//! 已由所属面认证的边界曲线在另一张修剪面上的单域裁剪。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::{ParameterFaceLocation, TessellatedParameterFace};

use crate::{
    ExactIntersectionCurve3, ExactIntersectionInterval, ExactIntersectionTrimError,
    ExactIntersectionTrimOptions, ExactSurfaceParameterError,
};

use super::{
    FaceParameterization, append_interval, lerp, measurement::native_uv, periodic_uv_error,
    point_segment_distance3, projection_diagnostic, validate,
};

/// 将已被所属面裁剪的权威曲线仅裁剪到另一张 B-Rep 面域。
pub(crate) fn trim_intersection_curve_on_face_geometry(
    curve: &ExactIntersectionCurve3,
    parameter_range: (f32, f32),
    geometry: &rcmg_topo::SurfaceGeometry,
    domain: &TessellatedParameterFace,
    options: ExactIntersectionTrimOptions,
    physical_tolerance: f32,
) -> Result<Vec<ExactIntersectionInterval>, ExactIntersectionTrimError> {
    validate(parameter_range, options)?;
    let surface = FaceParameterization::from_geometry(geometry).ok_or(
        ExactIntersectionTrimError::Projection(ExactSurfaceParameterError::UnsupportedSurface),
    )?;
    let context = SingleFaceSubdivisionContext {
        curve,
        surface,
        options,
        // 原请求预算不随FacePair的坐标floor放大；未知家族仍逐点走原投影。
        exact_parameter_curve: exact_projection(
            curve,
            parameter_range,
            surface,
            physical_tolerance.min(options.surface_tolerance),
        ),
    };
    let start = sample(&context, parameter_range.0)?;
    let end = sample(&context, parameter_range.1)?;
    let mut samples = alloc::vec![start];
    subdivide(&context, start, end, 0, &mut samples)?;

    let mut intervals = Vec::new();
    for pair in samples.windows(2) {
        let mut events = alloc::vec![0.0, 1.0];
        events.extend(domain.segment_crossings(
            native_uv(pair[0].uv),
            native_uv(pair[1].uv),
            surface.u_period(),
        ));
        events.sort_by(f32::total_cmp);
        events.dedup_by(|left, right| (*left - *right).abs() <= options.parameter_tolerance);
        for event_pair in events.windows(2) {
            let start_parameter = lerp(pair[0].parameter, pair[1].parameter, event_pair[0]);
            let end_parameter = lerp(pair[0].parameter, pair[1].parameter, event_pair[1]);
            if (end_parameter - start_parameter).abs() <= options.parameter_tolerance {
                continue;
            }
            let middle = (start_parameter + end_parameter) * 0.5;
            let point = curve.evaluate_for_measurement(middle);
            let uv = project(&context, middle, point)?;
            if domain.classify_periodic(native_uv(uv), surface.u_period())
                != ParameterFaceLocation::Outside
            {
                append_interval(
                    &mut intervals,
                    ExactIntersectionInterval {
                        start: start_parameter,
                        end: end_parameter,
                    },
                    options.parameter_tolerance,
                );
            }
        }
    }
    Ok(intervals)
}

#[derive(Clone, Copy)]
struct Sample {
    parameter: f32,
    point: XYZ<f64>,
    uv: [f64; 2],
}

struct SingleFaceSubdivisionContext<'a> {
    curve: &'a ExactIntersectionCurve3,
    surface: FaceParameterization<'a>,
    options: ExactIntersectionTrimOptions,
    exact_parameter_curve: Option<rcmg_topo::ParametricCurve2D>,
}

/// 只消费原投影Owner的整段系数证明；不接通用九样本pcurve入口。
fn exact_projection(
    curve: &ExactIntersectionCurve3,
    range: (f32, f32),
    surface: FaceParameterization<'_>,
    tolerance: f32,
) -> Option<rcmg_topo::ParametricCurve2D> {
    if !matches!(curve, ExactIntersectionCurve3::Circle(_)) {
        return None;
    }
    let (native, native_range) =
        crate::exact_intersection_curve_brep::brep_curve(curve, range).ok()?;
    if native_range != range {
        return None;
    }
    crate::exact_intersection_pcurve::exact_extrusion_circle(&native, range, surface, tolerance)
}

fn sample(
    context: &SingleFaceSubdivisionContext<'_>,
    parameter: f32,
) -> Result<Sample, ExactIntersectionTrimError> {
    let point = context.curve.evaluate_for_measurement(parameter);
    Ok(Sample {
        parameter,
        point,
        uv: project(context, parameter, point)?,
    })
}

fn project(
    context: &SingleFaceSubdivisionContext<'_>,
    parameter: f32,
    point: XYZ<f64>,
) -> Result<[f64; 2], ExactIntersectionTrimError> {
    if let Some(curve) = &context.exact_parameter_curve {
        return match curve {
            rcmg_topo::ParametricCurve2D::Line { origin, direction } => Ok([0, 1]
                .map(|i| f64::from(origin[i]) + f64::from(direction[i]) * f64::from(parameter))),
            _ => curve.evaluate(parameter).map(|uv| uv.map(f64::from)),
        }
        .map_err(|_| {
            ExactIntersectionTrimError::Projection(ExactSurfaceParameterError::SurfaceEvaluation)
        });
    }
    let tolerance = context.options.surface_tolerance;
    context
        .surface
        .project_for_measurement(point, tolerance)
        .map_err(|error| {
            projection_diagnostic::trace_failure(
                "single-face-trim",
                "other",
                parameter,
                point,
                tolerance,
                &error,
            );
            ExactIntersectionTrimError::Projection(error)
        })
}

fn subdivide(
    context: &SingleFaceSubdivisionContext<'_>,
    start: Sample,
    end: Sample,
    depth: u8,
    samples: &mut Vec<Sample>,
) -> Result<(), ExactIntersectionTrimError> {
    let middle = sample(context, (start.parameter + end.parameter) * 0.5)?;
    let geometric_error = point_segment_distance3(middle.point, start.point, end.point);
    let parameter_error = periodic_uv_error(
        middle.uv,
        start.uv,
        end.uv,
        f64::from(context.surface.u_period()),
    );
    if geometric_error <= f64::from(context.options.geometric_tolerance)
        && parameter_error <= f64::from(context.options.parameter_tolerance)
    {
        samples.push(end);
        return Ok(());
    }
    if depth >= context.options.max_depth {
        projection_diagnostic::trace_subdivision(
            context.curve,
            ["certified-boundary", context.surface.diagnostic_kind()],
            (start.parameter, end.parameter),
            [geometric_error, parameter_error, 0.0],
            context.options,
        );
        return Err(ExactIntersectionTrimError::SubdivisionLimit);
    }
    subdivide(context, start, middle, depth + 1, samples)?;
    subdivide(context, middle, end, depth + 1, samples)
}
