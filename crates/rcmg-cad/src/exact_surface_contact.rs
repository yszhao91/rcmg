//! 两张解析修剪曲面的切触点搜索、校正和法向验证。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{ParameterFaceLocation, TessellatedParameterFace};

use crate::{ExactAnalyticSurface, ExactSurfaceImplicitError, sample_analytic_surface_implicit};

/// 通用解析曲面切触搜索选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSurfaceContactOptions {
    /// 参数域初始网格分段数。
    pub initial_subdivisions: usize,
    /// 可疑单元最大细分深度。
    pub maximum_depth: u8,
    /// 两曲面接触距离容差。
    pub distance_tolerance: f32,
    /// 单位法向叉积容差。
    pub angular_tolerance: f32,
    /// 接触点空间去重距离。
    pub deduplication_tolerance: f32,
    /// 交替投影迭代上限。
    pub projection_iterations: u8,
    /// 离散接触点数量上限。
    pub maximum_contacts: usize,
}

impl Default for ExactSurfaceContactOptions {
    fn default() -> Self {
        Self {
            initial_subdivisions: 8,
            maximum_depth: 5,
            distance_tolerance: 1.0e-6,
            angular_tolerance: 1.0e-5,
            deduplication_tolerance: 1.0e-4,
            projection_iterations: 32,
            maximum_contacts: 4_096,
        }
    }
}

/// 通用解析曲面接触搜索错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceContactError {
    /// 选项或参数域无效。
    InvalidInput,
    /// 曲面隐式梯度求值失败。
    Implicit(ExactSurfaceImplicitError),
    /// 离散接触点数量超过上限。
    ContactLimit,
}

impl fmt::Display for ExactSurfaceContactError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("解析曲面切触搜索输入无效"),
            Self::Implicit(error) => write!(formatter, "解析曲面切触法向求值失败: {error}"),
            Self::ContactLimit => formatter.write_str("解析曲面离散接触点超过上限"),
        }
    }
}

/// 搜索两张修剪解析面上的切触点或切触曲线采样点。
pub fn find_analytic_face_contacts(
    first: ExactAnalyticSurface,
    first_domain: &TessellatedParameterFace,
    second: ExactAnalyticSurface,
    second_domain: &TessellatedParameterFace,
    options: ExactSurfaceContactOptions,
) -> Result<Vec<XYZ<f32>>, ExactSurfaceContactError> {
    validate(options)?;
    let bounds = parameter_bounds(first_domain).ok_or(ExactSurfaceContactError::InvalidInput)?;
    let step = [
        (bounds.1[0] - bounds.0[0]) / options.initial_subdivisions as f32,
        (bounds.1[1] - bounds.0[1]) / options.initial_subdivisions as f32,
    ];
    let mut contacts = Vec::new();
    let context = SurfaceContactSearchContext {
        first,
        first_domain,
        second,
        second_domain,
        options,
    };
    for u in 0..options.initial_subdivisions {
        for v in 0..options.initial_subdivisions {
            search_cell(
                context,
                ParameterCell {
                    minimum: [
                        bounds.0[0] + step[0] * u as f32,
                        bounds.0[1] + step[1] * v as f32,
                    ],
                    maximum: [
                        bounds.0[0] + step[0] * (u + 1) as f32,
                        bounds.0[1] + step[1] * (v + 1) as f32,
                    ],
                    depth: 0,
                },
                &mut contacts,
            )?;
        }
    }
    Ok(contacts)
}

#[derive(Debug, Clone, Copy)]
struct SurfaceContactSearchContext<'a> {
    first: ExactAnalyticSurface,
    first_domain: &'a TessellatedParameterFace,
    second: ExactAnalyticSurface,
    second_domain: &'a TessellatedParameterFace,
    options: ExactSurfaceContactOptions,
}

#[derive(Debug, Clone, Copy)]
struct ParameterCell {
    minimum: [f32; 2],
    maximum: [f32; 2],
    depth: u8,
}

fn search_cell(
    context: SurfaceContactSearchContext<'_>,
    cell: ParameterCell,
    contacts: &mut Vec<XYZ<f32>>,
) -> Result<(), ExactSurfaceContactError> {
    let SurfaceContactSearchContext {
        first,
        first_domain,
        second,
        second_domain,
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
    let samples = parameters
        .into_iter()
        .filter(|uv| {
            first_domain.classify_periodic(*uv, first.u_period()) != ParameterFaceLocation::Outside
        })
        .map(|uv| first.evaluate(uv))
        .filter_map(|point| surface_distance(second, point).map(|distance| (point, distance)))
        .collect::<Vec<_>>();
    let Some(nearest) = samples.iter().min_by(|a, b| a.1.total_cmp(&b.1)).copied() else {
        return Ok(());
    };
    let extent = samples.iter().map(|sample| sample.0).fold(
        (samples[0].0, samples[0].0),
        |bounds, point| {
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
        },
    );
    if depth < options.maximum_depth
        && nearest.1 <= (extent.1 - extent.0).length() + options.distance_tolerance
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
                contacts,
            )?;
        }
    } else if nearest.1 <= options.distance_tolerance * 8.0
        && let Some(point) = refine_contact(
            first,
            first_domain,
            second,
            second_domain,
            nearest.0,
            options,
        )?
        && contacts
            .iter()
            .all(|value| (*value - point).length() > options.deduplication_tolerance)
    {
        if contacts.len() >= options.maximum_contacts {
            return Err(ExactSurfaceContactError::ContactLimit);
        }
        contacts.push(point);
    }
    Ok(())
}

fn refine_contact(
    first: ExactAnalyticSurface,
    first_domain: &TessellatedParameterFace,
    second: ExactAnalyticSurface,
    second_domain: &TessellatedParameterFace,
    seed: XYZ<f32>,
    options: ExactSurfaceContactOptions,
) -> Result<Option<XYZ<f32>>, ExactSurfaceContactError> {
    let mut point = seed;
    for _ in 0..options.projection_iterations {
        let Some(second_uv) = second.project(point, options.distance_tolerance).ok() else {
            return Ok(None);
        };
        let on_second = second.evaluate(second_uv);
        let Some(first_uv) = first.project(on_second, options.distance_tolerance).ok() else {
            return Ok(None);
        };
        let on_first = first.evaluate(first_uv);
        point = (on_first + on_second) * 0.5;
        if (on_first - on_second).length() <= options.distance_tolerance {
            let first_normal =
                sample_analytic_surface_implicit(first, point, options.distance_tolerance)
                    .map_err(ExactSurfaceContactError::Implicit)?
                    .gradient
                    .normalize();
            let second_normal =
                sample_analytic_surface_implicit(second, point, options.distance_tolerance)
                    .map_err(ExactSurfaceContactError::Implicit)?
                    .gradient
                    .normalize();
            if first_normal.cross(second_normal).length() <= options.angular_tolerance
                && inside(first, first_domain, point, options)
                && inside(second, second_domain, point, options)
            {
                return Ok(Some(point));
            }
            return Ok(None);
        }
    }
    Ok(None)
}

fn surface_distance(surface: ExactAnalyticSurface, point: XYZ<f32>) -> Option<f32> {
    let uv = surface.project(point, f32::EPSILON.sqrt()).ok()?;
    Some((surface.evaluate(uv) - point).length())
}

fn inside(
    surface: ExactAnalyticSurface,
    domain: &TessellatedParameterFace,
    point: XYZ<f32>,
    options: ExactSurfaceContactOptions,
) -> bool {
    surface
        .project(point, options.distance_tolerance)
        .is_ok_and(|uv| {
            domain.classify_periodic(uv, surface.u_period()) != ParameterFaceLocation::Outside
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

fn validate(options: ExactSurfaceContactOptions) -> Result<(), ExactSurfaceContactError> {
    if options.initial_subdivisions < 2
        || options.maximum_depth == 0
        || !options.distance_tolerance.is_finite()
        || options.distance_tolerance <= 0.0
        || !options.angular_tolerance.is_finite()
        || options.angular_tolerance <= 0.0
        || !options.deduplication_tolerance.is_finite()
        || options.deduplication_tolerance <= 0.0
        || options.projection_iterations == 0
        || options.maximum_contacts == 0
    {
        Err(ExactSurfaceContactError::InvalidInput)
    } else {
        Ok(())
    }
}
