//! 解析三维交线在两个曲面参数面域中的同步裁剪。

mod face_parameterization;
mod measurement;
use measurement::native_uv;

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{ParameterFaceLocation, TessellatedParameterFace};

use crate::{
    ExactAnalyticSurface, ExactCircle3, ExactEllipse3, ExactIntersectionSpline3, ExactLine,
    ExactSurfaceParameterError,
    exact_parameter_geometry::{periodic_uv_error, point_segment_distance3},
};
pub(crate) use face_parameterization::FaceParameterization;

/// 可直接按原生参数求值的解析三维交线。
#[derive(Debug, Clone, PartialEq)]
pub enum ExactIntersectionCurve3 {
    /// 无限直线。
    Line(ExactLine),
    /// 完整空间圆。
    Circle(ExactCircle3),
    /// 完整空间椭圆。
    Ellipse(ExactEllipse3),
    /// 带调用方声明偏差的一般曲面分段三次交线；连续误差认证另列。
    Spline(ExactIntersectionSpline3),
}

impl ExactIntersectionCurve3 {
    /// 在原生参数处求值。
    pub fn evaluate(&self, parameter: f32) -> XYZ<f32> {
        match self {
            Self::Spline(spline) => spline.evaluate(parameter),
            _ => measurement::evaluate_analytic(self, parameter),
        }
    }

    /// 判断原生参数区间是否完整覆盖一个或多个闭合周期。
    ///
    /// 该语义用于区分合法闭环与端点落入同一节点簇的退化开放边。
    pub fn closes_parameter_range(&self, range: (f32, f32)) -> bool {
        let period = match self {
            Self::Circle(_) | Self::Ellipse(_) => core::f32::consts::TAU,
            Self::Line(_) | Self::Spline(_) => return false,
        };
        let span = (range.1 - range.0).abs();
        let turns = (span / period).round();
        turns >= 1.0 && (span - turns * period).abs() <= period * f32::EPSILON * 64.0
    }
}

/// 一段同时位于两个修剪面域中的交线原生参数区间。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactIntersectionInterval {
    /// 起始参数。
    pub start: f32,
    /// 结束参数。
    pub end: f32,
}

/// 双面交线裁剪误差选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactIntersectionTrimOptions {
    /// 三维空间中的最大弦偏差。
    pub geometric_tolerance: f32,
    /// 两个曲面参数域中的最大弦偏差。
    pub parameter_tolerance: f32,
    /// 曲面投影奇点与轴退化判定容差。
    pub surface_tolerance: f32,
    /// 单段最大递归深度。
    pub max_depth: u8,
}

impl Default for ExactIntersectionTrimOptions {
    fn default() -> Self {
        Self {
            geometric_tolerance: 1.0e-6,
            parameter_tolerance: 1.0e-6,
            surface_tolerance: 1.0e-7,
            max_depth: 20,
        }
    }
}

/// 双面交线裁剪错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactIntersectionTrimError {
    /// 原生参数范围非法或退化。
    InvalidParameterRange,
    /// 裁剪选项非法。
    InvalidOptions,
    /// 三维点无法投影到解析曲面参数域。
    Projection(ExactSurfaceParameterError),
    /// 达到递归深度后仍不满足误差预算。
    SubdivisionLimit,
}

impl fmt::Display for ExactIntersectionTrimError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidParameterRange => formatter.write_str("交线裁剪原生参数范围非法"),
            Self::InvalidOptions => formatter.write_str("交线裁剪误差选项非法"),
            Self::Projection(error) => write!(formatter, "交线曲面投影失败: {error}"),
            Self::SubdivisionLimit => formatter.write_str("交线达到细分深度后仍超过误差预算"),
        }
    }
}

mod boundary_on;
pub(crate) use boundary_on::trim_intersection_curve_on_native_faces;

mod projection_diagnostic;
mod single_face;

pub(crate) use single_face::trim_intersection_curve_on_face_geometry;

/// 把一条解析三维交线同时裁剪到两个解析曲面的修剪面域中。
pub fn trim_intersection_curve(
    curve: &ExactIntersectionCurve3,
    parameter_range: (f32, f32),
    first_surface: ExactAnalyticSurface,
    first_domain: &TessellatedParameterFace,
    second_surface: ExactAnalyticSurface,
    second_domain: &TessellatedParameterFace,
    options: ExactIntersectionTrimOptions,
) -> Result<Vec<ExactIntersectionInterval>, ExactIntersectionTrimError> {
    trim_intersection_curve_parameterized(
        curve,
        parameter_range,
        FaceParameterization::analytic(first_surface),
        first_domain,
        FaceParameterization::analytic(second_surface),
        second_domain,
        options,
    )
}

/// 按原始 B-Rep 曲面参数语义裁剪交线，避免 extrusion 归一化参数被标准支撑面覆盖。
pub(crate) fn trim_intersection_curve_on_face_geometries(
    curve: &ExactIntersectionCurve3,
    parameter_range: (f32, f32),
    first_geometry: &rcmg_topo::SurfaceGeometry,
    first_domain: &TessellatedParameterFace,
    second_geometry: &rcmg_topo::SurfaceGeometry,
    second_domain: &TessellatedParameterFace,
    options: ExactIntersectionTrimOptions,
) -> Result<Vec<ExactIntersectionInterval>, ExactIntersectionTrimError> {
    let first_surface = FaceParameterization::from_geometry(first_geometry).ok_or(
        ExactIntersectionTrimError::Projection(ExactSurfaceParameterError::UnsupportedSurface),
    )?;
    let second_surface = FaceParameterization::from_geometry(second_geometry).ok_or(
        ExactIntersectionTrimError::Projection(ExactSurfaceParameterError::UnsupportedSurface),
    )?;
    trim_intersection_curve_parameterized(
        curve,
        parameter_range,
        first_surface,
        first_domain,
        second_surface,
        second_domain,
        options,
    )
}

fn trim_intersection_curve_parameterized(
    curve: &ExactIntersectionCurve3,
    parameter_range: (f32, f32),
    first_surface: FaceParameterization<'_>,
    first_domain: &TessellatedParameterFace,
    second_surface: FaceParameterization<'_>,
    second_domain: &TessellatedParameterFace,
    options: ExactIntersectionTrimOptions,
) -> Result<Vec<ExactIntersectionInterval>, ExactIntersectionTrimError> {
    validate(parameter_range, options)?;
    let start = sample(
        curve,
        parameter_range.0,
        first_surface,
        second_surface,
        options.surface_tolerance,
    )?;
    let end = sample(
        curve,
        parameter_range.1,
        first_surface,
        second_surface,
        options.surface_tolerance,
    )?;
    let mut samples = alloc::vec![start];
    let context = IntersectionSubdivisionContext {
        curve,
        first_surface,
        second_surface,
        options,
    };
    subdivide(&context, start, end, 0, &mut samples)?;
    let mut intervals = Vec::new();
    for pair in samples.windows(2) {
        let mut events = alloc::vec![0.0, 1.0];
        events.extend(first_domain.segment_crossings(
            native_uv(pair[0].first_uv),
            native_uv(pair[1].first_uv),
            first_surface.u_period(),
        ));
        events.extend(second_domain.segment_crossings(
            native_uv(pair[0].second_uv),
            native_uv(pair[1].second_uv),
            second_surface.u_period(),
        ));
        events.sort_by(f32::total_cmp);
        events.dedup_by(|a, b| (*a - *b).abs() <= options.parameter_tolerance);
        for event_pair in events.windows(2) {
            let start_parameter = lerp(pair[0].parameter, pair[1].parameter, event_pair[0]);
            let end_parameter = lerp(pair[0].parameter, pair[1].parameter, event_pair[1]);
            if (end_parameter - start_parameter).abs() <= options.parameter_tolerance {
                continue;
            }
            let middle = (start_parameter + end_parameter) * 0.5;
            let point = curve.evaluate_for_measurement(middle);
            let first_uv = first_surface
                .project_for_measurement(point, options.surface_tolerance)
                .map_err(|error| {
                    projection_diagnostic::trace_failure(
                        "interval-classification",
                        "first",
                        middle,
                        point,
                        options.surface_tolerance,
                        &error,
                    );
                    ExactIntersectionTrimError::Projection(error)
                })?;
            let second_uv = second_surface
                .project_for_measurement(point, options.surface_tolerance)
                .map_err(|error| {
                    projection_diagnostic::trace_failure(
                        "interval-classification",
                        "second",
                        middle,
                        point,
                        options.surface_tolerance,
                        &error,
                    );
                    ExactIntersectionTrimError::Projection(error)
                })?;
            if accepted(
                first_domain.classify_periodic(native_uv(first_uv), first_surface.u_period()),
            ) && accepted(
                second_domain.classify_periodic(native_uv(second_uv), second_surface.u_period()),
            ) {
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

#[derive(Debug, Clone, Copy)]
struct Sample {
    parameter: f32,
    point: XYZ<f64>,
    first_uv: [f64; 2],
    second_uv: [f64; 2],
}

struct IntersectionSubdivisionContext<'a> {
    curve: &'a ExactIntersectionCurve3,
    first_surface: FaceParameterization<'a>,
    second_surface: FaceParameterization<'a>,
    options: ExactIntersectionTrimOptions,
}

fn sample(
    curve: &ExactIntersectionCurve3,
    parameter: f32,
    first: FaceParameterization<'_>,
    second: FaceParameterization<'_>,
    tolerance: f32,
) -> Result<Sample, ExactIntersectionTrimError> {
    let point = curve.evaluate_for_measurement(parameter);
    Ok(Sample {
        parameter,
        point,
        first_uv: first
            .project_for_measurement(point, tolerance)
            .map_err(|error| {
                projection_diagnostic::trace_failure(
                    "adaptive-sample",
                    "first",
                    parameter,
                    point,
                    tolerance,
                    &error,
                );
                ExactIntersectionTrimError::Projection(error)
            })?,
        second_uv: second
            .project_for_measurement(point, tolerance)
            .map_err(|error| {
                projection_diagnostic::trace_failure(
                    "adaptive-sample",
                    "second",
                    parameter,
                    point,
                    tolerance,
                    &error,
                );
                ExactIntersectionTrimError::Projection(error)
            })?,
    })
}

fn subdivide(
    context: &IntersectionSubdivisionContext<'_>,
    start: Sample,
    end: Sample,
    depth: u8,
    samples: &mut Vec<Sample>,
) -> Result<(), ExactIntersectionTrimError> {
    let options = context.options;
    let middle = sample(
        context.curve,
        (start.parameter + end.parameter) * 0.5,
        context.first_surface,
        context.second_surface,
        options.surface_tolerance,
    )?;
    let geometric_error = point_segment_distance3(middle.point, start.point, end.point);
    let first_error = periodic_uv_error(
        middle.first_uv,
        start.first_uv,
        end.first_uv,
        f64::from(context.first_surface.u_period()),
    );
    let second_error = periodic_uv_error(
        middle.second_uv,
        start.second_uv,
        end.second_uv,
        f64::from(context.second_surface.u_period()),
    );
    if geometric_error <= f64::from(options.geometric_tolerance)
        && first_error <= f64::from(options.parameter_tolerance)
        && second_error <= f64::from(options.parameter_tolerance)
    {
        samples.push(end);
        return Ok(());
    }
    if depth >= options.max_depth {
        projection_diagnostic::trace_subdivision(
            context.curve,
            [
                context.first_surface.diagnostic_kind(),
                context.second_surface.diagnostic_kind(),
            ],
            (start.parameter, end.parameter),
            [geometric_error, first_error, second_error],
            options,
        );
        return Err(ExactIntersectionTrimError::SubdivisionLimit);
    }
    subdivide(context, start, middle, depth + 1, samples)?;
    subdivide(context, middle, end, depth + 1, samples)
}

fn accepted(location: ParameterFaceLocation) -> bool {
    location != ParameterFaceLocation::Outside
}

fn append_interval(
    intervals: &mut Vec<ExactIntersectionInterval>,
    value: ExactIntersectionInterval,
    tolerance: f32,
) {
    if let Some(last) = intervals.last_mut()
        && (last.end - value.start).abs() <= tolerance
    {
        last.end = value.end;
    } else {
        intervals.push(value);
    }
}

fn circle_frame(circle: ExactCircle3) -> (XYZ<f32>, XYZ<f32>) {
    let reference = if circle.normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let u = (reference - circle.normal * reference.dot(circle.normal)).normalize();
    (u, circle.normal.cross(u))
}

fn validate(
    range: (f32, f32),
    options: ExactIntersectionTrimOptions,
) -> Result<(), ExactIntersectionTrimError> {
    if !range.0.is_finite() || !range.1.is_finite() || range.0 == range.1 {
        return Err(ExactIntersectionTrimError::InvalidParameterRange);
    }
    if !options.geometric_tolerance.is_finite()
        || options.geometric_tolerance <= 0.0
        || !options.parameter_tolerance.is_finite()
        || options.parameter_tolerance <= 0.0
        || !options.surface_tolerance.is_finite()
        || options.surface_tolerance <= 0.0
        || options.max_depth == 0
    {
        return Err(ExactIntersectionTrimError::InvalidOptions);
    }
    Ok(())
}

fn lerp(start: f32, end: f32, parameter: f32) -> f32 {
    start + (end - start) * parameter
}
