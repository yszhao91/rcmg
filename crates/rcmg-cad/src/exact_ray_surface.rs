//! 射线与标准解析支撑面的求交及原生参数恢复。

mod curve_extrusion;

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

use crate::{
    ExactAnalyticSurface, ExactSurfaceParameterError,
    exact_ray_surface_roots::{cone_roots, cylinder_roots, plane_roots, sphere_roots, torus_roots},
};

/// 单位方向的三维射线。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactRay3 {
    /// 射线原点。
    pub origin: XYZ<f32>,
    /// 单位方向。
    pub direction: XYZ<f32>,
}

/// 一次解析支撑面命中。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactRaySurfaceHit {
    /// 射线参数，允许为负数。
    pub parameter: f32,
    /// 三维交点。
    pub point: XYZ<f32>,
    /// 支撑面的原生参数。
    pub uv: [f32; 2],
    /// 支撑面的单位法线。
    pub normal: XYZ<f32>,
}

/// 解析射线求交选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactRaySurfaceOptions {
    /// 几何退化容差。
    pub geometric_tolerance: f32,
    /// 实根参数合并容差。
    pub root_parameter_tolerance: f32,
    /// 多项式残差相对容差。
    pub root_value_tolerance: f32,
    /// 二分求根最大迭代次数。
    pub max_root_iterations: u16,
}

impl Default for ExactRaySurfaceOptions {
    fn default() -> Self {
        Self {
            geometric_tolerance: 1.0e-6,
            root_parameter_tolerance: 1.0e-6,
            root_value_tolerance: 1.0e-6,
            max_root_iterations: 80,
        }
    }
}

/// 解析射线求交错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactRaySurfaceError {
    /// 射线或选项包含非法值。
    InvalidInput,
    /// 射线与支撑面重合，不能产生离散交点。
    CoincidentRay,
    /// 支撑面参数退化。
    DegenerateSurface,
    /// 当前曲面类型尚无解析射线求交。
    UnsupportedSurface,
    /// 解析曲面参数恢复失败。
    Parameterization {
        /// 曲面表示类型。
        surface: rcmg_topo::diagnostics::ExactSurfaceKind,
        /// 程序化曲面的母线类型。
        profile: Option<rcmg_topo::diagnostics::ExactCurveKind>,
        /// 命中点的 IEEE 754 位模式。
        point_bits: [u32; 3],
        /// 参数恢复错误。
        error: ExactSurfaceParameterError,
    },
    /// 多项式实根隔离失败。
    RootIsolation,
}

impl fmt::Display for ExactRaySurfaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("解析射线求交输入非法"),
            Self::CoincidentRay => formatter.write_str("射线与解析支撑面重合"),
            Self::DegenerateSurface => formatter.write_str("解析支撑面参数退化"),
            Self::UnsupportedSurface => formatter.write_str("当前曲面不支持解析射线求交"),
            Self::Parameterization {
                surface,
                profile,
                point_bits,
                error,
            } => write!(
                formatter,
                "解析交点参数恢复失败: surface={surface:?}/{profile:?}, point=[{}, {}, {}], {error}",
                f32::from_bits(point_bits[0]),
                f32::from_bits(point_bits[1]),
                f32::from_bits(point_bits[2]),
            ),
            Self::RootIsolation => formatter.write_str("解析射线多项式实根隔离失败"),
        }
    }
}

impl ExactRay3 {
    /// 构造并归一化射线。
    pub fn new(origin: XYZ<f32>, direction: XYZ<f32>) -> Result<Self, ExactRaySurfaceError> {
        if !finite(origin) || !finite(direction) || direction.length() <= 1.0e-8 {
            return Err(ExactRaySurfaceError::InvalidInput);
        }
        Ok(Self {
            origin,
            direction: direction.normalize(),
        })
    }

    /// 在射线参数处求点。
    pub fn at(self, parameter: f32) -> XYZ<f32> {
        self.origin + self.direction * parameter
    }
}

/// 求射线与受支持解析支撑面的全部实交点。
///
/// 标准二次曲面使用闭式方程；不能规范化为标准曲面的 `CurveExtrusion`
/// 在母线有限原生参数域内执行有界一维求根。
pub fn intersect_ray_analytic_surface(
    ray: ExactRay3,
    surface: &SurfaceGeometry,
    options: ExactRaySurfaceOptions,
) -> Result<Vec<ExactRaySurfaceHit>, ExactRaySurfaceError> {
    validate_options(options)?;
    // 线母线拉伸虽然可识别为平面，但其 p-curve 使用有限母线参数和归一化拉伸
    // 参数。直接在原生表示中求交可避免“平面命中 -> 原曲面反投影”的二次误差。
    if let SurfaceGeometry::CurveExtrusion {
        profile: profile @ CurveGeometry::Line { .. },
        direction,
    } = surface
    {
        return curve_extrusion::intersect(ray, profile, *direction, options);
    }
    if let Some(revolved) = RevolvedPlane::from_surface(surface, options.geometric_tolerance) {
        let parameters = plane_roots(ray, revolved.plane, options.geometric_tolerance)?;
        let mut hits = parameters
            .into_iter()
            .map(|parameter| {
                let point = ray.at(parameter);
                ExactRaySurfaceHit {
                    parameter,
                    point,
                    uv: revolved.parameters(point),
                    normal: revolved.plane.normal(0.0, 0.0),
                }
            })
            .collect::<Vec<_>>();
        sort_and_deduplicate(&mut hits, options.root_parameter_tolerance);
        return Ok(hits);
    }
    let Some(analytic) = ExactAnalyticSurface::from_geometry(surface) else {
        if let SurfaceGeometry::CurveExtrusion { profile, direction } = surface {
            return curve_extrusion::intersect(ray, profile, *direction, options);
        }
        return Err(ExactRaySurfaceError::UnsupportedSurface);
    };
    let parameters = match analytic {
        ExactAnalyticSurface::Plane(value) => plane_roots(ray, value, options.geometric_tolerance)?,
        ExactAnalyticSurface::Cylinder(value) => {
            cylinder_roots(ray, value, options.geometric_tolerance)?
        }
        ExactAnalyticSurface::Cone(value) => cone_roots(ray, value, options.geometric_tolerance)?,
        ExactAnalyticSurface::Sphere(value) => {
            sphere_roots(ray, value, options.geometric_tolerance)?
        }
        ExactAnalyticSurface::Torus(value) => torus_roots(ray, value, options)?,
    };
    let mut hits = Vec::with_capacity(parameters.len());
    for parameter in parameters {
        let point = ray.at(parameter);
        let (uv, normal) =
            ExactAnalyticSurface::project_geometry(surface, point, options.geometric_tolerance)
                .map_err(|error| ExactRaySurfaceError::Parameterization {
                    surface: rcmg_topo::diagnostics::surface_kind(surface),
                    profile: match surface {
                        SurfaceGeometry::CurveExtrusion { profile, .. }
                        | SurfaceGeometry::CurveRevolution { profile, .. }
                        | SurfaceGeometry::CurveSweep { profile, .. } => {
                            Some(rcmg_topo::diagnostics::curve_kind(profile))
                        }
                        _ => None,
                    },
                    point_bits: [point.x.to_bits(), point.y.to_bits(), point.z.to_bits()],
                    error,
                })?;
        hits.push(ExactRaySurfaceHit {
            parameter,
            point,
            uv,
            normal,
        });
    }
    sort_and_deduplicate(&mut hits, options.root_parameter_tolerance);
    Ok(hits)
}

/// 返回射线模块支持曲面的 U 周期；`None` 表示尚无射线实现。
pub(crate) fn ray_surface_u_period(surface: &SurfaceGeometry, tolerance: f32) -> Option<f32> {
    if RevolvedPlane::from_surface(surface, tolerance).is_some() {
        return Some(0.0);
    }
    if let SurfaceGeometry::CurveExtrusion { profile, .. } = surface {
        return Some(curve_extrusion::profile_period(profile));
    }
    ExactAnalyticSurface::from_geometry(surface).map(|surface| surface.u_period())
}

#[derive(Clone, Copy)]
struct RevolvedPlane {
    plane: PlaneSurface<f32>,
    axis_origin: XYZ<f32>,
    axis: XYZ<f32>,
    reference: XYZ<f32>,
    start_radius: f32,
    radius_slope: f32,
    angle_range: (f32, f32),
}

impl RevolvedPlane {
    fn from_surface(surface: &SurfaceGeometry, tolerance: f32) -> Option<Self> {
        let SurfaceGeometry::CurveRevolution {
            profile: CurveGeometry::Line { start, end },
            axis_origin,
            axis_direction,
            start_angle,
            end_angle,
            ..
        } = surface
        else {
            return None;
        };
        let axis = (*axis_direction).normalize();
        let start_delta = *start - *axis_origin;
        let end_delta = *end - *axis_origin;
        let start_axial = start_delta.dot(axis);
        let end_axial = end_delta.dot(axis);
        let scale = start.length().max(end.length()).max(1.0);
        let recognition = tolerance.max(f32::EPSILON * scale * 32.0);
        if (start_axial - end_axial).abs() > recognition {
            return None;
        }
        let start_radial = start_delta - axis * start_axial;
        let end_radial = end_delta - axis * end_axial;
        let reference = if start_radial.length() > recognition {
            start_radial.normalize()
        } else if end_radial.length() > recognition {
            end_radial.normalize()
        } else {
            return None;
        };
        let start_radius = start_radial.dot(reference);
        let end_radius = end_radial.dot(reference);
        let radius_slope = end_radius - start_radius;
        if radius_slope.abs() <= recognition {
            return None;
        }
        let origin = *axis_origin + axis * ((start_axial + end_axial) * 0.5);
        Some(Self {
            plane: PlaneSurface::new(origin, reference, axis.cross(reference)),
            axis_origin: *axis_origin,
            axis,
            reference,
            start_radius,
            radius_slope,
            angle_range: (*start_angle, *end_angle),
        })
    }

    fn parameters(self, point: XYZ<f32>) -> [f32; 2] {
        let delta = point - self.axis_origin;
        let radial = delta - self.axis * delta.dot(self.axis);
        let radius = radial.length();
        let profile_parameter = (radius - self.start_radius) / self.radius_slope;
        let frame_y = self.axis.cross(self.reference);
        let mut angle = radial.dot(frame_y).atan2(radial.dot(self.reference));
        let middle = (self.angle_range.0 + self.angle_range.1) * 0.5;
        angle += ((middle - angle) / core::f32::consts::TAU).round() * core::f32::consts::TAU;
        [profile_parameter, angle]
    }
}

fn sort_and_deduplicate(hits: &mut Vec<ExactRaySurfaceHit>, tolerance: f32) {
    hits.sort_by(|first, second| first.parameter.total_cmp(&second.parameter));
    hits.dedup_by(|first, second| (first.parameter - second.parameter).abs() <= tolerance);
}

fn validate_options(options: ExactRaySurfaceOptions) -> Result<(), ExactRaySurfaceError> {
    if options.geometric_tolerance.is_finite()
        && options.geometric_tolerance > 0.0
        && options.root_parameter_tolerance.is_finite()
        && options.root_parameter_tolerance > 0.0
        && options.root_value_tolerance.is_finite()
        && options.root_value_tolerance > 0.0
        && options.max_root_iterations > 0
    {
        Ok(())
    } else {
        Err(ExactRaySurfaceError::InvalidInput)
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
