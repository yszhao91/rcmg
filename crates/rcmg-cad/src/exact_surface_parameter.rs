//! 圆柱、圆锥、球面和环面的统一参数域投影与周期面域判断。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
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
pub enum ExactAnalyticSurface {
    /// 平面，参数为自身 U、V 基坐标。
    Plane(PlaneSurface<f32>),
    /// 圆柱面，参数为环向角和轴向距离。
    Cylinder(CylindricalSurface<f32>),
    /// 双圆锥面，参数为环向角和轴向距离。
    Cone(ConicalSurface<f32>),
    /// 球面，参数为经度和纬度。
    Sphere(SphericalSurface<f32>),
    /// 环面，参数为主角和管道角。
    Torus(ToroidalSurface<f32>),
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

    /// 在原生参数坐标处求值。
    pub fn evaluate(&self, uv: [f32; 2]) -> XYZ<f32> {
        match self {
            Self::Plane(surface) => surface.evaluate(uv[0], uv[1]),
            Self::Cylinder(surface) => surface.evaluate(uv[0], uv[1]),
            Self::Cone(surface) => surface.evaluate(uv[0], uv[1]),
            Self::Sphere(surface) => surface.evaluate(uv[0], uv[1]),
            Self::Torus(surface) => surface.evaluate(uv[0], uv[1]),
        }
    }

    /// 把三维曲面点投影为原生参数坐标。
    pub fn project(
        &self,
        point: XYZ<f32>,
        tolerance: f32,
    ) -> Result<[f32; 2], ExactSurfaceParameterError> {
        validate_tolerance(tolerance)?;
        if !finite(point) {
            return Err(ExactSurfaceParameterError::NonFiniteGeometry);
        }
        match self {
            Self::Plane(surface) => {
                let delta = point - surface.origin;
                let uu = dot(surface.u_axis, surface.u_axis);
                let uv = dot(surface.u_axis, surface.v_axis);
                let vv = dot(surface.v_axis, surface.v_axis);
                let determinant = uu * vv - uv * uv;
                if determinant.abs() <= tolerance {
                    return Err(ExactSurfaceParameterError::DegenerateAxis);
                }
                let du = dot(delta, surface.u_axis);
                let dv = dot(delta, surface.v_axis);
                Ok([
                    (du * vv - dv * uv) / determinant,
                    (dv * uu - du * uv) / determinant,
                ])
            }
            Self::Cylinder(surface) => {
                let axis = valid_axis(surface.axis, tolerance)?;
                let (u_axis, v_axis) = frame(axis);
                let delta = point - surface.origin;
                let axial = dot(delta, axis);
                let radial = delta - axis * axial;
                if magnitude(radial) <= tolerance {
                    return Err(ExactSurfaceParameterError::ParameterSingularity);
                }
                Ok([dot(radial, v_axis).atan2(dot(radial, u_axis)), axial])
            }
            Self::Cone(surface) => {
                let axis = valid_axis(surface.axis, tolerance)?;
                let (u_axis, v_axis) = frame(axis);
                let delta = point - surface.apex;
                let axial = dot(delta, axis);
                let radial = delta - axis * axial;
                if magnitude(radial) <= tolerance {
                    return Err(ExactSurfaceParameterError::ParameterSingularity);
                }
                Ok([dot(radial, v_axis).atan2(dot(radial, u_axis)), axial])
            }
            Self::Sphere(surface) => {
                validate_radius(surface.radius)?;
                let direction = point - surface.center;
                let length = magnitude(direction);
                if length <= tolerance {
                    return Err(ExactSurfaceParameterError::ParameterSingularity);
                }
                let unit = direction / length;
                Ok([unit.y.atan2(unit.x), unit.z.clamp(-1.0, 1.0).asin()])
            }
            Self::Torus(surface) => {
                validate_radius(surface.major_radius)?;
                validate_radius(surface.minor_radius)?;
                let axis = valid_axis(surface.axis, tolerance)?;
                let (u_axis, v_axis) = frame(axis);
                let delta = point - surface.center;
                let height = dot(delta, axis);
                let radial = delta - axis * height;
                let radial_length = magnitude(radial);
                if radial_length <= tolerance {
                    return Err(ExactSurfaceParameterError::ParameterSingularity);
                }
                let u = dot(radial, v_axis).atan2(dot(radial, u_axis));
                let v = height.atan2(radial_length - surface.major_radius);
                Ok([u, v])
            }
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
            let axis = valid_axis(normal, tolerance)?;
            let reference = reference_direction - axis * dot(reference_direction, axis);
            if magnitude(reference) <= tolerance {
                return Err(ExactSurfaceParameterError::DegenerateAxis);
            }
            let reference = normalized(reference);
            let tangent = cross(axis, reference);
            let delta = point - center;
            let denominator = dot(*direction, *direction);
            if denominator <= tolerance * tolerance {
                return Err(ExactSurfaceParameterError::DegenerateAxis);
            }
            let v = dot(delta, *direction) / denominator;
            let radial = delta - *direction * v;
            if magnitude(radial) <= tolerance {
                return Err(ExactSurfaceParameterError::ParameterSingularity);
            }
            let u = dot(radial, tangent).atan2(dot(radial, reference));
            let normal = normalized(radial) * dot(axis, *direction).signum();
            return Ok(([u, v], normal));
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

/// 判断 B-Rep 曲面是否由统一反参数化入口支持。
fn validate_tolerance(tolerance: f32) -> Result<(), ExactSurfaceParameterError> {
    if tolerance.is_finite() && tolerance > 0.0 {
        Ok(())
    } else {
        Err(ExactSurfaceParameterError::InvalidTolerance)
    }
}

fn validate_radius(radius: f32) -> Result<(), ExactSurfaceParameterError> {
    if radius.is_finite() && radius > 0.0 {
        Ok(())
    } else {
        Err(ExactSurfaceParameterError::InvalidRadius)
    }
}

fn valid_axis(axis: XYZ<f32>, tolerance: f32) -> Result<XYZ<f32>, ExactSurfaceParameterError> {
    if !finite(axis) {
        return Err(ExactSurfaceParameterError::NonFiniteGeometry);
    }
    if magnitude(axis) <= tolerance {
        return Err(ExactSurfaceParameterError::DegenerateAxis);
    }
    Ok(normalized(axis))
}

fn frame(axis: XYZ<f32>) -> (XYZ<f32>, XYZ<f32>) {
    let reference = if axis.x.abs() > 0.9 {
        XYZ::new(0.0, 1.0, 0.0)
    } else {
        XYZ::new(1.0, 0.0, 0.0)
    };
    let u = normalized(reference - axis * dot(reference, axis));
    (u, cross(axis, u))
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn normalized(value: XYZ<f32>) -> XYZ<f32> {
    value / magnitude(value)
}

fn magnitude(value: XYZ<f32>) -> f32 {
    dot(value, value).sqrt()
}

fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross(a: XYZ<f32>, b: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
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

fn circular_extrusion_profile(profile: &CurveGeometry) -> Option<CircularExtrusionProfile> {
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
