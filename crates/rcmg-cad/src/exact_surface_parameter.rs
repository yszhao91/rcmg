//! 圆柱、圆锥、球面和环面的统一参数域投影与周期面域判断。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::{FloatScalar, XYZ};

mod analytic;
mod circular_extrusion;
pub(crate) use analytic::widen;
use analytic::{cross, dot, finite, magnitude, normalized, valid_axis, validate_tolerance};
pub(crate) use circular_extrusion::project_circular_extrusion;
use rcmg_surface::{
    ConicalSurface, CylindricalSurface, PlaneSurface, SphericalSurface, ToroidalSurface,
    project_point_to_surface,
};
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

use crate::exact_surface_differential::{
    ExactSurfaceDifferentialOptions, evaluate_surface_differential,
};

mod face_domain;
mod surface_geometry;

#[cfg(test)]
mod tests;

pub use face_domain::ExactSurfaceParameterFace;
pub use surface_geometry::{
    supports_surface_parameterization, surface_parameter_periods, unwrap_surface_parameters,
};

use surface_geometry::{certify_projection, project_offset_geometry};

/// 支持闭式投影的解析曲面。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExactAnalyticSurface<T: FloatScalar = f32> {
    /// 平面，参数为自身 U、V 基坐标。
    Plane(PlaneSurface<T>),
    /// 圆柱面，参数为环向角和轴向距离。
    Cylinder(CylindricalSurface<T>),
    /// 双圆锥面，参数为环向角和轴向距离。
    Cone(ConicalSurface<T>),
    /// 球面，参数为经度和纬度。
    Sphere(SphericalSurface<T>),
    /// 环面，参数为主角和管道角。
    Torus(ToroidalSurface<T>),
}

impl ExactAnalyticSurface {
    /// 从 B-Rep 曲面几何中提取受支持的标准解析曲面。
    pub fn from_geometry(surface: &SurfaceGeometry) -> Option<Self> {
        match surface {
            SurfaceGeometry::Plane(value) => Some(Self::Plane(*value)),
            SurfaceGeometry::Offset { base, distance } => {
                let SurfaceGeometry::Plane(plane) = base.as_ref() else {
                    return None;
                };
                let normal = cross(plane.u_axis, plane.v_axis);
                let length = magnitude(normal);
                (length.is_finite() && length > f32::EPSILON && distance.is_finite()).then_some(
                    Self::Plane(PlaneSurface {
                        origin: plane.origin + normal / length * *distance,
                        u_axis: plane.u_axis,
                        v_axis: plane.v_axis,
                    }),
                )
            }
            SurfaceGeometry::Cylinder(value) => Some(Self::Cylinder(*value)),
            SurfaceGeometry::Cone(value) => Some(Self::Cone(*value)),
            SurfaceGeometry::Sphere(value) => Some(Self::Sphere(*value)),
            SurfaceGeometry::Torus(value) => Some(Self::Torus(*value)),
            SurfaceGeometry::CurveExtrusion {
                profile: CurveGeometry::Line { start, end },
                direction,
            } => {
                let line = *end - *start;
                let normal = cross(line, *direction);
                (magnitude(line) > f32::EPSILON && magnitude(normal) > f32::EPSILON).then_some({
                    // `CurveExtrusion` 的 p-curve 使用母线参数和 0..1 拉伸参数，
                    // 因此这里保留完整基向量，不能调用会单位化轴的构造器。
                    Self::Plane(PlaneSurface {
                        origin: *start,
                        u_axis: line,
                        v_axis: *direction,
                    })
                })
            }
            SurfaceGeometry::CurveExtrusion { profile, direction } => {
                let (center, normal, reference, radius, start_angle, end_angle) =
                    circular_extrusion_profile(profile)?;
                recognize_circular_arc_extrusion(
                    center,
                    normal,
                    reference,
                    radius,
                    start_angle,
                    end_angle,
                    *direction,
                )
                .map(Self::Cylinder)
            }
            _ => None,
        }
    }

    /// 返回 U 参数周期。
    pub const fn u_period(&self) -> f32 {
        match self {
            Self::Plane(_) => 0.0,
            _ => core::f32::consts::TAU,
        }
    }

    /// 按原始 B-Rep 曲面的 p-curve 契约返回参数和几何法向。
    ///
    /// 标准圆柱使用物理轴向距离，而 `CurveExtrusion` 的第二参数固定为
    /// `0..1`。布尔分类必须使用原始曲面语义与修剪域比较。
    pub fn project_geometry(
        surface: &SurfaceGeometry,
        point: XYZ<f32>,
        tolerance: f32,
    ) -> Result<([f32; 2], XYZ<f32>), ExactSurfaceParameterError> {
        validate_tolerance(tolerance)?;
        if !finite(point) {
            return Err(ExactSurfaceParameterError::NonFiniteGeometry);
        }
        if let SurfaceGeometry::Offset { base, .. } = surface {
            return project_offset_geometry(surface, base, point, tolerance);
        }
        if let SurfaceGeometry::Nurbs(value) = surface {
            let (projected, u, v) = project_point_to_surface(value, point);
            let uv = [u, v];
            if !u.is_finite() || !v.is_finite() || !finite(projected) {
                return Err(ExactSurfaceParameterError::ProjectionDidNotConverge);
            }
            certify_projection(point, projected, tolerance)?;
            let frame = evaluate_surface_differential(
                surface,
                uv,
                ExactSurfaceDifferentialOptions::default(),
            )
            .map_err(|_| ExactSurfaceParameterError::SurfaceEvaluation)?;
            return Ok((uv, frame.normal));
        }
        if let SurfaceGeometry::CurveExtrusion { profile, direction } = surface
            && let Some((center, normal, reference_direction, _, _, _)) =
                circular_extrusion_profile(profile)
        {
            return project_circular_extrusion(
                center,
                normal,
                reference_direction,
                *direction,
                point,
                tolerance,
            );
        }
        if let SurfaceGeometry::CurveExtrusion { profile, direction } = surface {
            return crate::exact_curve_extrusion_parameter::project(
                profile, *direction, point, tolerance,
            );
        }
        let analytic =
            Self::from_geometry(surface).ok_or(ExactSurfaceParameterError::UnsupportedSurface)?;
        let uv = analytic.project(point, tolerance)?;
        let normal = match analytic {
            Self::Plane(value) => value.normal(uv[0], uv[1]),
            Self::Cylinder(value) => value.normal(uv[0], uv[1]),
            Self::Cone(value) => value.normal(uv[0], uv[1]),
            Self::Sphere(value) => value.normal(uv[0], uv[1]),
            Self::Torus(value) => value.normal(uv[0], uv[1]),
        };
        Ok((uv, normal))
    }
}

/// 解析曲面参数化错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceParameterError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 输入包含非有限值。
    NonFiniteGeometry,
    /// 曲面半径不是有限正数。
    InvalidRadius,
    /// 曲面轴方向退化。
    DegenerateAxis,
    /// 点位于参数奇点。
    ParameterSingularity,
    /// 参数边界环不足三个点。
    InvalidLoop,
    /// 曲面不属于当前支持的解析参数化集合。
    UnsupportedSurface,
    /// 曲面求值或微分标架不可用。
    SurfaceEvaluation,
    /// 数值反参数化没有在容差内收敛。
    ProjectionDidNotConverge,
}

impl fmt::Display for ExactSurfaceParameterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTolerance => "曲面参数容差必须是有限正数",
            Self::NonFiniteGeometry => "曲面参数输入包含非有限值",
            Self::InvalidRadius => "解析曲面半径必须是有限正数",
            Self::DegenerateAxis => "解析曲面轴方向退化",
            Self::ParameterSingularity => "三维点位于曲面参数奇点",
            Self::InvalidLoop => "曲面参数边界环不足三个点",
            Self::UnsupportedSurface => "曲面没有受支持的解析参数化",
            Self::SurfaceEvaluation => "曲面参数点无法建立有效微分标架",
            Self::ProjectionDidNotConverge => "曲面反参数化没有在容差内收敛",
        };
        formatter.write_str(message)
    }
}

/// 识别圆弧沿自身法向拉伸形成的解析圆柱支撑面。
///
/// 返回的圆柱使用原生角度/轴向距离参数；原 `CurveExtrusion` 仍保留在拓扑中，
/// 因而不会破坏其母线参数/`0..1` 拉伸参数的 p-curve 契约。
fn recognize_circular_arc_extrusion(
    center: XYZ<f32>,
    normal: XYZ<f32>,
    reference: XYZ<f32>,
    radius: f32,
    start_angle: f32,
    end_angle: f32,
    direction: XYZ<f32>,
) -> Option<CylindricalSurface<f32>> {
    const ANGULAR_TOLERANCE: f32 = 1.0e-5;
    let normal_length = magnitude(normal);
    let reference_length = magnitude(reference);
    let direction_length = magnitude(direction);
    let finite_geometry = finite(center)
        && finite(normal)
        && finite(reference)
        && finite(direction)
        && radius.is_finite()
        && start_angle.is_finite()
        && end_angle.is_finite();
    let valid_scale = normal_length > f32::EPSILON
        && reference_length > f32::EPSILON
        && direction_length > f32::EPSILON
        && radius > f32::EPSILON;
    if !finite_geometry || !valid_scale {
        return None;
    }
    let extrusion_is_axial =
        magnitude(cross(normal, direction)) <= ANGULAR_TOLERANCE * normal_length * direction_length;
    let reference_is_radial =
        dot(normal, reference).abs() <= ANGULAR_TOLERANCE * normal_length * reference_length;
    (extrusion_is_axial && reference_is_radial)
        .then(|| CylindricalSurface::new(center, direction, radius))
}

type CircularExtrusionProfile = (XYZ<f32>, XYZ<f32>, XYZ<f32>, f32, f32, f32);

pub(crate) fn circular_extrusion_profile(
    profile: &CurveGeometry,
) -> Option<CircularExtrusionProfile> {
    match profile {
        CurveGeometry::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => Some((
            *center,
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 0.0),
            *radius,
            *start_angle,
            *end_angle,
        )),
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            start_angle,
            end_angle,
        } => Some((
            *center,
            *normal,
            *reference_direction,
            *radius,
            *start_angle,
            *end_angle,
        )),
        _ => None,
    }
}
