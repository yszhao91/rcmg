//! 两张解析修剪面的确定性种子发现、多分支追踪与去重。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{ParameterFaceLocation, TessellatedParameterFace};

use crate::{
    ExactAnalyticSurface, ExactIntersectionSpline3, ExactSurfaceImplicitError,
    ExactSurfaceIntersectionTraceError, ExactSurfaceIntersectionTraceOptions,
    refine_analytic_surface_intersection_seed, sample_analytic_surface_implicit,
    trace_analytic_face_intersection,
};

/// 双面域交线种子搜索选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSurfaceIntersectionSeedOptions {
    /// U、V 方向初始网格分段数。
    pub initial_subdivisions: usize,
    /// 可疑单元最大四叉细分深度。
    pub maximum_depth: u8,
    /// 隐式归一化残差阈值。
    pub residual_tolerance: f32,
    /// 校正后种子的空间去重距离。
    pub deduplication_tolerance: f32,
    /// 防止退化输入产生无限候选的种子上限。
    pub maximum_seeds: usize,
    /// 单条交线的预测-校正追踪选项。
    pub trace: ExactSurfaceIntersectionTraceOptions,
}

impl Default for ExactSurfaceIntersectionSeedOptions {
    fn default() -> Self {
        Self {
            initial_subdivisions: 8,
            maximum_depth: 5,
            residual_tolerance: 1.0e-5,
            deduplication_tolerance: 1.0e-4,
            maximum_seeds: 4_096,
            trace: ExactSurfaceIntersectionTraceOptions::default(),
        }
    }
}

/// 双面域种子发现与多分支追踪错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceIntersectionSeedError {
    /// 选项或参数域无效。
    InvalidInput,
    /// 曲面隐式求值失败。
    Implicit(ExactSurfaceImplicitError),
    /// 候选种子校正或交线追踪失败。
    Trace(ExactSurfaceIntersectionTraceError),
    /// 候选种子数量超过安全上限。
    SeedLimit,
}

impl fmt::Display for ExactSurfaceIntersectionSeedError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("曲面交线种子搜索输入无效"),
            Self::Implicit(error) => write!(formatter, "曲面交线种子隐式求值失败: {error}"),
            Self::Trace(error) => write!(formatter, "曲面交线种子校正或追踪失败: {error}"),
            Self::SeedLimit => formatter.write_str("曲面交线候选种子超过上限"),
        }
    }
}

/// 在双面修剪域内发现全部可分离横截交线种子。
pub fn find_analytic_face_intersection_seeds(
    first: ExactAnalyticSurface,
    first_domain: &TessellatedParameterFace,
    second: ExactAnalyticSurface,
    second_domain: &TessellatedParameterFace,
    options: ExactSurfaceIntersectionSeedOptions,
) -> Result<Vec<XYZ<f32>>, ExactSurfaceIntersectionSeedError> {
    validate(options)?;
    let bounds =
        parameter_bounds(first_domain).ok_or(ExactSurfaceIntersectionSeedError::InvalidInput)?;
    let mut clusters = Vec::new();
    let context = SurfaceIntersectionSeedContext {
        first,
        first_domain,
        second,
        second_domain,
        options,
    };
    let u_step = (bounds.1[0] - bounds.0[0]) / options.initial_subdivisions as f32;
    let v_step = (bounds.1[1] - bounds.0[1]) / options.initial_subdivisions as f32;
    for u in 0..options.initial_subdivisions {
        for v in 0..options.initial_subdivisions {
            search_cell(
                context,
                ParameterCell {
                    minimum: [
                        bounds.0[0] + u_step * u as f32,
                        bounds.0[1] + v_step * v as f32,
                    ],
                    maximum: [
                        bounds.0[0] + u_step * (u + 1) as f32,
                        bounds.0[1] + v_step * (v + 1) as f32,
                    ],
                    depth: 0,
                },
                &mut clusters,
            )?;
        }
    }
    Ok(clusters.into_iter().map(|cluster| cluster.point).collect())
}

/// 发现种子并追踪双面域内全部不连通横截交线。
pub fn trace_all_analytic_face_intersections(
    first: ExactAnalyticSurface,
    first_domain: &TessellatedParameterFace,
    second: ExactAnalyticSurface,
    second_domain: &TessellatedParameterFace,
    options: ExactSurfaceIntersectionSeedOptions,
) -> Result<Vec<ExactIntersectionSpline3>, ExactSurfaceIntersectionSeedError> {
    let seeds =
        find_analytic_face_intersection_seeds(first, first_domain, second, second_domain, options)?;
    let mut curves = Vec::new();
    for seed in seeds {
        if curves
            .iter()
            .any(|curve| point_near_curve(seed, curve, options.deduplication_tolerance))
        {
            continue;
        }
        curves.push(
            trace_analytic_face_intersection(
                first,
                first_domain,
                second,
                second_domain,
                seed,
                options.trace,
            )
            .map_err(ExactSurfaceIntersectionSeedError::Trace)?,
        );
    }
    Ok(curves)
}

#[derive(Debug, Clone, Copy)]
struct SurfaceIntersectionSeedContext<'a> {
    first: ExactAnalyticSurface,
    first_domain: &'a TessellatedParameterFace,
    second: ExactAnalyticSurface,
    second_domain: &'a TessellatedParameterFace,
    options: ExactSurfaceIntersectionSeedOptions,
}

#[derive(Debug, Clone, Copy)]
struct ParameterCell {
    minimum: [f32; 2],
    maximum: [f32; 2],
    depth: u8,
}

#[derive(Debug, Clone, Copy)]
struct SeedCluster {
    point: XYZ<f32>,
    tangent: XYZ<f32>,
    coverage_radius: f32,
}

fn search_cell(
    context: SurfaceIntersectionSeedContext<'_>,
    cell: ParameterCell,
    clusters: &mut Vec<SeedCluster>,
) -> Result<(), ExactSurfaceIntersectionSeedError> {
    let SurfaceIntersectionSeedContext {
        first,
        first_domain,
        second,
        second_domain: _,
        options,
    } = context;
    let ParameterCell {
        minimum,
        maximum,
        depth,
    } = cell;
    let center = [
        (minimum[0] + maximum[0]) * 0.5,
        (minimum[1] + maximum[1]) * 0.5,
    ];
    let parameters = [
        minimum,
        [maximum[0], minimum[1]],
        maximum,
        [minimum[0], maximum[1]],
        center,
    ];
    let mut samples = Vec::new();
    for uv in parameters {
        if first_domain.classify_periodic(uv, first.u_period()) == ParameterFaceLocation::Outside {
            samples.push(None);
            continue;
        }
        let point = first.evaluate(uv);
        match sample_analytic_surface_implicit(second, point, options.trace.singular_tolerance) {
            Ok(implicit) => samples.push(Some((
                uv,
                point,
                implicit.value / implicit.gradient.length(),
            ))),
            Err(ExactSurfaceImplicitError::SingularGradient) => samples.push(None),
            Err(error) => return Err(ExactSurfaceIntersectionSeedError::Implicit(error)),
        }
    }
    let mut candidates = Vec::new();
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
        if let (Some(first_sample), Some(second_sample)) = (samples[a], samples[b])
            && (first_sample.2 == 0.0
                || second_sample.2 == 0.0
                || first_sample.2.signum() != second_sample.2.signum())
        {
            let denominator = first_sample.2.abs() + second_sample.2.abs();
            let weight = if denominator <= f32::EPSILON {
                0.5
            } else {
                first_sample.2.abs() / denominator
            };
            let uv = [
                first_sample.0[0] + (second_sample.0[0] - first_sample.0[0]) * weight,
                first_sample.0[1] + (second_sample.0[1] - first_sample.0[1]) * weight,
            ];
            candidates.push(first.evaluate(uv));
        }
    }
    if let Some(center_sample) = samples[4]
        && center_sample.2.abs() <= options.residual_tolerance
    {
        candidates.push(center_sample.1);
    }
    let valid = samples.iter().flatten().collect::<Vec<_>>();
    let mut coverage_radius = options.deduplication_tolerance;
    if !valid.is_empty() {
        let minimum_residual = valid
            .iter()
            .map(|sample| sample.2.abs())
            .fold(f32::INFINITY, f32::min);
        let world_extent =
            valid
                .iter()
                .map(|sample| sample.1)
                .fold((valid[0].1, valid[0].1), |bounds, point| {
                    (
                        XYZ::new(
                            bounds.0.x.min(point.x),
                            bounds.0.y.min(point.y),
                            bounds.0.z.min(point.z),
                        ),
                        XYZ::new(
                            bounds.1.x.max(point.x),
                            bounds.1.y.max(point.y),
                            bounds.1.z.max(point.z),
                        ),
                    )
                });
        coverage_radius = coverage_radius.max((world_extent.1 - world_extent.0).length());
        if depth < options.maximum_depth
            && minimum_residual
            <= (world_extent.1 - world_extent.0).length() + options.residual_tolerance
        {
            for (cell_minimum, cell_maximum) in [
                (minimum, center),
                ([center[0], minimum[1]], [maximum[0], center[1]]),
                (center, maximum),
                ([minimum[0], center[1]], [center[0], maximum[1]]),
            ] {
                search_cell(
                    context,
                    ParameterCell {
                        minimum: cell_minimum,
                        maximum: cell_maximum,
                        depth: depth + 1,
                    },
                    clusters,
                )?;
            }
            // 内部单元只负责细分。若同时提交本层和子层候选，同一条连续交线会
            // 随四叉树深度指数式重复计入种子预算。
            return Ok(());
        }
    }
    for candidate in candidates {
        add_seed(
            context,
            candidate,
            coverage_radius,
            clusters,
        )?;
    }
    Ok(())
}

fn add_seed(
    context: SurfaceIntersectionSeedContext<'_>,
    candidate: XYZ<f32>,
    coverage_radius: f32,
    clusters: &mut Vec<SeedCluster>,
) -> Result<(), ExactSurfaceIntersectionSeedError> {
    let SurfaceIntersectionSeedContext {
        first,
        first_domain,
        second,
        second_domain,
        options,
    } = context;
    let point =
        match refine_analytic_surface_intersection_seed(first, second, candidate, options.trace) {
            Ok(point) => point,
            Err(
                ExactSurfaceIntersectionTraceError::Singular(_)
                | ExactSurfaceIntersectionTraceError::CorrectionNotConverged,
            ) => return Ok(()),
            Err(error) => return Err(ExactSurfaceIntersectionSeedError::Trace(error)),
        };
    if !inside(first, first_domain, point, options)
        || !inside(second, second_domain, point, options)
    {
        return Ok(());
    }
    let first_sample = sample_analytic_surface_implicit(first, point, options.trace.singular_tolerance)
        .map_err(ExactSurfaceIntersectionSeedError::Implicit)?;
    let second_sample =
        sample_analytic_surface_implicit(second, point, options.trace.singular_tolerance)
            .map_err(ExactSurfaceIntersectionSeedError::Implicit)?;
    let tangent = first_sample.gradient.cross(second_sample.gradient);
    let gradient_scale = first_sample.gradient.length() * second_sample.gradient.length();
    if tangent.length() <= options.trace.singular_tolerance * gradient_scale {
        // 相切或重合曲面不形成可由预测-校正器追踪的横截交线，不能让二维接触域
        // 沿搜索网格占满一维交线种子预算。
        return Ok(());
    }
    let tangent = tangent.normalize();
    let coverage_radius = coverage_radius.max(options.deduplication_tolerance);
    if let Some(cluster) = clusters.iter_mut().find(|cluster| {
        (cluster.point - point).length()
            <= cluster.coverage_radius.max(coverage_radius)
            && cluster.tangent.dot(tangent).abs() >= 0.5
    }) {
        cluster.coverage_radius = cluster.coverage_radius.max(coverage_radius);
        return Ok(());
    }
    if clusters.len() >= options.maximum_seeds {
        return Err(ExactSurfaceIntersectionSeedError::SeedLimit);
    }
    clusters.push(SeedCluster {
        point,
        tangent,
        coverage_radius,
    });
    Ok(())
}

fn inside(
    surface: ExactAnalyticSurface,
    domain: &TessellatedParameterFace,
    point: XYZ<f32>,
    options: ExactSurfaceIntersectionSeedOptions,
) -> bool {
    surface
        .project(point, options.trace.singular_tolerance)
        .is_ok_and(|uv| {
            domain.classify_periodic(uv, surface.u_period()) != ParameterFaceLocation::Outside
        })
}

fn point_near_curve(point: XYZ<f32>, curve: &ExactIntersectionSpline3, tolerance: f32) -> bool {
    let range = curve.parameter_range();
    let sample_count = curve.segments().len() * 4;
    (0..=sample_count).any(|index| {
        let parameter = range.0 + (range.1 - range.0) * index as f32 / sample_count as f32;
        (curve.evaluate(parameter) - point).length() <= tolerance
    })
}

fn parameter_bounds(domain: &TessellatedParameterFace) -> Option<([f32; 2], [f32; 2])> {
    let mut values = domain.boundary_samples();
    let first = values.next()?;
    Some(values.fold((first, first), |bounds, point| {
        (
            [bounds.0[0].min(point[0]), bounds.0[1].min(point[1])],
            [bounds.1[0].max(point[0]), bounds.1[1].max(point[1])],
        )
    }))
}

fn validate(
    options: ExactSurfaceIntersectionSeedOptions,
) -> Result<(), ExactSurfaceIntersectionSeedError> {
    if options.initial_subdivisions < 2
        || options.maximum_depth == 0
        || !options.residual_tolerance.is_finite()
        || options.residual_tolerance <= 0.0
        || !options.deduplication_tolerance.is_finite()
        || options.deduplication_tolerance <= 0.0
        || options.maximum_seeds == 0
    {
        Err(ExactSurfaceIntersectionSeedError::InvalidInput)
    } else {
        Ok(())
    }
}
