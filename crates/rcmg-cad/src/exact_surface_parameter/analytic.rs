//! 同一解析曲面数据合同的原生f32/f64求值与投影；B-Rep适配留在父模块。
use super::*;

impl<T: FloatScalar> ExactAnalyticSurface<T> {
    /// 在原生参数坐标处求值。
    pub fn evaluate(&self, uv: [T; 2]) -> XYZ<T> {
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
        point: XYZ<T>,
        tolerance: T,
    ) -> Result<[T; 2], ExactSurfaceParameterError> {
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
                let (u_axis, v_axis) = frame(axis, surface.axis.x.abs() > T::from_f32(0.9));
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
                let (u_axis, v_axis) = frame(axis, surface.axis.x.abs() > T::from_f32(0.9));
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
                let (u, v) = surface.project_point_uv(point);
                Ok([u, v])
            }
            Self::Torus(surface) => {
                validate_radius(surface.major_radius)?;
                validate_radius(surface.minor_radius)?;
                let axis = valid_axis(surface.axis, tolerance)?;
                let (u_axis, v_axis) = frame(axis, surface.axis.x.abs() > T::from_f32(0.9));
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
}

/// 判断 B-Rep 曲面是否由统一反参数化入口支持。
pub(super) fn validate_tolerance<T: FloatScalar>(
    tolerance: T,
) -> Result<(), ExactSurfaceParameterError> {
    if scalar_finite(tolerance) && tolerance > T::ZERO {
        Ok(())
    } else {
        Err(ExactSurfaceParameterError::InvalidTolerance)
    }
}

fn validate_radius<T: FloatScalar>(radius: T) -> Result<(), ExactSurfaceParameterError> {
    if scalar_finite(radius) && radius > T::ZERO {
        Ok(())
    } else {
        Err(ExactSurfaceParameterError::InvalidRadius)
    }
}

pub(super) fn valid_axis<T: FloatScalar>(
    axis: XYZ<T>,
    tolerance: T,
) -> Result<XYZ<T>, ExactSurfaceParameterError> {
    if !finite(axis) {
        return Err(ExactSurfaceParameterError::NonFiniteGeometry);
    }
    if magnitude(axis) <= tolerance {
        return Err(ExactSurfaceParameterError::DegenerateAxis);
    }
    Ok(normalized(axis))
}

fn frame<T: FloatScalar>(axis: XYZ<T>, use_y_reference: bool) -> (XYZ<T>, XYZ<T>) {
    // 参考轴按源曲面保存的轴选择，与Surface求值保持同一参数分支。
    // 不能在f64重新单位化后跨过0.9阈值，导致native U突然换相位。
    let reference = if use_y_reference {
        XYZ::new(T::ZERO, T::ONE, T::ZERO)
    } else {
        XYZ::new(T::ONE, T::ZERO, T::ZERO)
    };
    let u = normalized(reference - axis * dot(reference, axis));
    (u, cross(axis, u))
}

pub(super) fn finite<T: FloatScalar>(value: XYZ<T>) -> bool {
    scalar_finite(value.x) && scalar_finite(value.y) && scalar_finite(value.z)
}

pub(super) fn normalized<T: FloatScalar>(value: XYZ<T>) -> XYZ<T> {
    value / magnitude(value)
}

pub(super) fn magnitude<T: FloatScalar>(value: XYZ<T>) -> T {
    dot(value, value).sqrt()
}

pub(super) fn dot<T: FloatScalar>(a: XYZ<T>, b: XYZ<T>) -> T {
    a.x * b.x + a.y * b.y + a.z * b.z
}

pub(super) fn cross<T: FloatScalar>(a: XYZ<T>, b: XYZ<T>) -> XYZ<T> {
    XYZ::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn scalar_finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::ONE / T::ZERO
}

impl ExactAnalyticSurface {
    /// 逐分量精确提升已有f32系数，不单位化轴、不改变参数含义。
    pub fn to_f64(self) -> ExactAnalyticSurface<f64> {
        match self {
            Self::Plane(s) => ExactAnalyticSurface::Plane(PlaneSurface {
                origin: widen(s.origin),
                u_axis: widen(s.u_axis),
                v_axis: widen(s.v_axis),
            }),
            Self::Cylinder(s) => ExactAnalyticSurface::Cylinder(CylindricalSurface {
                origin: widen(s.origin),
                axis: widen(s.axis),
                radius: f64::from(s.radius),
            }),
            Self::Cone(s) => ExactAnalyticSurface::Cone(ConicalSurface {
                apex: widen(s.apex),
                axis: widen(s.axis),
                half_angle: f64::from(s.half_angle),
            }),
            Self::Sphere(s) => ExactAnalyticSurface::Sphere(SphericalSurface {
                center: widen(s.center),
                radius: f64::from(s.radius),
                u_axis: widen(s.u_axis),
                v_axis: widen(s.v_axis),
                pole_axis: widen(s.pole_axis),
            }),
            Self::Torus(s) => ExactAnalyticSurface::Torus(ToroidalSurface {
                center: widen(s.center),
                axis: widen(s.axis),
                major_radius: f64::from(s.major_radius),
                minor_radius: f64::from(s.minor_radius),
            }),
        }
    }
}

pub(crate) fn widen(value: XYZ<f32>) -> XYZ<f64> {
    XYZ::new(f64::from(value.x), f64::from(value.y), f64::from(value.z))
}
