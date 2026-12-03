//! 交线参数曲线的有界采样、候选检测与三维参数精化。

extern crate alloc;

mod refinement;
mod segment;

use alloc::vec::Vec;

use crate::{
    ExactIntersectionEdge, ExactIntersectionTrimOptions,
    exact_intersection_trim::FaceParameterization,
    exact_parameter_geometry::{point_segment_distance2, unwrap_periodic_near},
};

use refinement::refine_crossing;
use segment::{
    align_periodic, bounds_overlap, segment_crossing, segment_endpoint_contacts,
};

const INITIAL_INTERVALS: usize = 16;
const MAX_SAMPLES_PER_EDGE: usize = 4096;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ArrangementSampleError {
    Projection,
    SubdivisionLimit,
    ComplexityLimit,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct CurveSample {
    parameter: f32,
    uv: [f32; 2],
}

/// 一条交线及其在当前面参数域内的缓存样本。
pub(super) struct SampledEdge<'a> {
    pub(super) edge: &'a ExactIntersectionEdge,
    pub(super) samples: &'a [CurveSample],
}

/// 一条交线在一个来源面上只投影和细分一次。
pub(super) fn sample_face_curve(
    edge: &ExactIntersectionEdge,
    surface: FaceParameterization<'_>,
    options: ExactIntersectionTrimOptions,
) -> Result<Vec<CurveSample>, ArrangementSampleError> {
    sample_curve(edge, surface, options).inspect_err(|error| {
        trace_sampling_failure(edge, *error);
    })
}

/// 使用已缓存的面参数样本检测一对交线，精确精化逻辑保持不变。
pub(super) fn collect_sampled_pair_crossings(
    first: SampledEdge<'_>,
    second: SampledEdge<'_>,
    surface: FaceParameterization<'_>,
    options: ExactIntersectionTrimOptions,
    pair_tests: &mut usize,
    pair_test_limit: usize,
) -> Result<Vec<(f32, f32)>, ArrangementSampleError> {
    let SampledEdge {
        edge: first,
        samples: first_samples,
    } = first;
    let SampledEdge {
        edge: second,
        samples: second_samples,
    } = second;
    // 同一圆支撑上的两条曲线只能重叠或端点相接，不存在横穿。它们的真实
    // 区间端点由全局三维端点阶段统一提升；继续比较离散弦只会制造伪切点。
    if same_circle_support(first, second, options.geometric_tolerance) {
        return Ok(Vec::new());
    }
    let mut result = Vec::new();
    for first_segment in first_samples.windows(2) {
        for second_segment in second_samples.windows(2) {
            *pair_tests += 1;
            if *pair_tests > pair_test_limit {
                return Err(ArrangementSampleError::ComplexityLimit);
            }
            let (second_start, second_end) = align_periodic(
                first_segment[0].uv,
                first_segment[1].uv,
                second_segment[0].uv,
                second_segment[1].uv,
                surface.u_period(),
            );
            if !bounds_overlap(
                first_segment[0].uv,
                first_segment[1].uv,
                second_start,
                second_end,
                options.parameter_tolerance,
            ) {
                continue;
            }
            let crossing = segment_crossing(
                first_segment[0].uv,
                first_segment[1].uv,
                second_start,
                second_end,
            );
            let contacts = segment_endpoint_contacts(
                first_segment[0].uv,
                first_segment[1].uv,
                second_start,
                second_end,
                options.parameter_tolerance,
            );
            for (first_fraction, second_fraction) in
                crossing.into_iter().chain(contacts.into_iter().flatten())
            {
                let first_seed = lerp(
                    first_segment[0].parameter,
                    first_segment[1].parameter,
                    first_fraction,
                );
                let second_seed = lerp(
                    second_segment[0].parameter,
                    second_segment[1].parameter,
                    second_fraction,
                );
                let Some(refined) = refine_crossing(
                    first,
                    first.parameter_range,
                    first_seed,
                    second,
                    second.parameter_range,
                    second_seed,
                    options.geometric_tolerance,
                ) else {
                    continue;
                };
                if result.iter().all(|existing: &(f32, f32)| {
                    (first.curve.evaluate(existing.0) - first.curve.evaluate(refined.0)).length()
                        > options.geometric_tolerance
                }) {
                    result.push(refined);
                }
            }
        }
    }
    result.sort_by(|first_value, second_value| first_value.0.total_cmp(&second_value.0));
    Ok(result)
}

fn same_circle_support(
    first: &ExactIntersectionEdge,
    second: &ExactIntersectionEdge,
    tolerance: f32,
) -> bool {
    let (
        crate::ExactIntersectionCurve3::Circle(first),
        crate::ExactIntersectionCurve3::Circle(second),
    ) = (&first.curve, &second.curve)
    else {
        return false;
    };
    let first_normal_length = first.normal.length();
    let second_normal_length = second.normal.length();
    if first_normal_length <= f32::EPSILON || second_normal_length <= f32::EPSILON {
        return false;
    }
    let first_normal = first.normal / first_normal_length;
    let second_normal = second.normal / second_normal_length;
    let scale = first
        .center
        .x
        .abs()
        .max(first.center.y.abs())
        .max(first.center.z.abs())
        .max(second.center.x.abs())
        .max(second.center.y.abs())
        .max(second.center.z.abs())
        .max(first.radius.abs())
        .max(second.radius.abs())
        .max(1.0);
    let spatial_budget = tolerance + scale * f32::EPSILON * 16.0;
    let angular_budget = (spatial_budget / first.radius.abs().max(1.0))
        .max(f32::EPSILON * 32.0);
    (first.center - second.center).length() <= spatial_budget
        && (first.radius - second.radius).abs() <= spatial_budget
        && first_normal.cross(second_normal).length() <= angular_budget
}

fn sample_curve(
    edge: &ExactIntersectionEdge,
    surface: FaceParameterization<'_>,
    options: ExactIntersectionTrimOptions,
) -> Result<Vec<CurveSample>, ArrangementSampleError> {
    let range = edge.parameter_range;
    let first = project_sample(&edge.curve, range.0, surface, options.surface_tolerance, None)?;
    let mut result = alloc::vec![first];
    let mut previous = first;
    for index in 1..=INITIAL_INTERVALS {
        let parameter = lerp(range.0, range.1, index as f32 / INITIAL_INTERVALS as f32);
        let current = project_sample(
            &edge.curve,
            parameter,
            surface,
            options.surface_tolerance,
            Some(previous.uv[0]),
        )?;
        subdivide(
            &edge.curve,
            surface,
            previous,
            current,
            0,
            options,
            &mut result,
        )?;
        previous = current;
    }
    Ok(result)
}

#[allow(clippy::too_many_arguments)]
fn subdivide(
    curve: &crate::ExactIntersectionCurve3,
    surface: FaceParameterization<'_>,
    start: CurveSample,
    end: CurveSample,
    depth: u8,
    options: ExactIntersectionTrimOptions,
    result: &mut Vec<CurveSample>,
) -> Result<(), ArrangementSampleError> {
    let quarter = projected_between(curve, surface, start, end, 0.25, options)?;
    let middle = projected_between(curve, surface, start, end, 0.5, options)?;
    let third = projected_between(curve, surface, start, end, 0.75, options)?;
    let deviation = [quarter, middle, third]
        .into_iter()
        .map(|sample| point_segment_distance2(sample.uv, start.uv, end.uv))
        .fold(0.0_f32, f32::max);
    let excess = uv_distance(start.uv, quarter.uv)
        + uv_distance(quarter.uv, middle.uv)
        + uv_distance(middle.uv, third.uv)
        + uv_distance(third.uv, end.uv)
        - uv_distance(start.uv, end.uv);
    let roundoff = uv_roundoff_budget([start.uv, quarter.uv, middle.uv, third.uv, end.uv]);
    let admissible = options.parameter_tolerance + roundoff;
    if deviation <= admissible && excess <= admissible {
        if result.len() >= MAX_SAMPLES_PER_EDGE {
            return Err(ArrangementSampleError::ComplexityLimit);
        }
        result.push(end);
        return Ok(());
    }
    if depth >= options.max_depth {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!(
                "RCMG arrangement subdivision limit: parameters=({:?}, {:?}), uv=({:?}, {:?}), deviation={deviation:?}, excess={excess:?}, tolerance={:?}",
                start.parameter,
                end.parameter,
                start.uv,
                end.uv,
                options.parameter_tolerance,
            );
        }
        return Err(ArrangementSampleError::SubdivisionLimit);
    }
    subdivide(curve, surface, start, middle, depth + 1, options, result)?;
    subdivide(curve, surface, middle, end, depth + 1, options, result)
}

fn projected_between(
    curve: &crate::ExactIntersectionCurve3,
    surface: FaceParameterization<'_>,
    start: CurveSample,
    end: CurveSample,
    fraction: f32,
    options: ExactIntersectionTrimOptions,
) -> Result<CurveSample, ArrangementSampleError> {
    project_sample(
        curve,
        lerp(start.parameter, end.parameter, fraction),
        surface,
        options.surface_tolerance,
        Some(lerp(start.uv[0], end.uv[0], fraction)),
    )
}

fn project_sample(
    curve: &crate::ExactIntersectionCurve3,
    parameter: f32,
    surface: FaceParameterization<'_>,
    tolerance: f32,
    reference_u: Option<f32>,
) -> Result<CurveSample, ArrangementSampleError> {
    let mut uv = surface
        .project(curve.evaluate(parameter), tolerance)
        .map_err(|_| ArrangementSampleError::Projection)?;
    if let Some(reference) = reference_u {
        uv[0] = unwrap_periodic_near(uv[0], reference, surface.u_period());
    }
    Ok(CurveSample { parameter, uv })
}

fn lerp(start: f32, end: f32, fraction: f32) -> f32 {
    start + (end - start) * fraction
}

fn uv_distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    ((first[0] - second[0]).powi(2) + (first[1] - second[1]).powi(2)).sqrt()
}

/// 参数投影和四段弧长求和的累计舍入预算；它只覆盖当前坐标尺度的 ULP，
/// 不替代调用方给出的几何或参数近似容差。
fn uv_roundoff_budget(points: [[f32; 2]; 5]) -> f32 {
    let scale = points
        .into_iter()
        .flatten()
        .map(f32::abs)
        .fold(1.0_f32, f32::max);
    f32::EPSILON * scale * 8.0
}

fn trace_sampling_failure(edge: &ExactIntersectionEdge, error: ArrangementSampleError) {
    #[cfg(feature = "std")]
    if crate::exact_boolean_trace::enabled() {
        let kind = match edge.curve {
            crate::ExactIntersectionCurve3::Line(_) => "line",
            crate::ExactIntersectionCurve3::Circle(_) => "circle",
            crate::ExactIntersectionCurve3::Ellipse(_) => "ellipse",
            crate::ExactIntersectionCurve3::Spline(_) => "spline",
        };
        eprintln!(
            "RCMG arrangement sampling failed: edge={:?}, parent={:?}, strand={:?}, kind={kind}, range={:?}, error={error:?}",
            edge.id,
            edge.parent_edge,
            edge.strand_id,
            edge.parameter_range,
        );
    }
    #[cfg(not(feature = "std"))]
    let _ = (edge, error);
}
