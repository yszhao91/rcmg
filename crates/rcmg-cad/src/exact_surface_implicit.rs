//! 标准解析曲面的统一隐式值与梯度。

use core::fmt;
use rcmg_core::XYZ;

use crate::ExactAnalyticSurface;

/// 曲面隐式函数在一个空间点处的值与梯度。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSurfaceImplicitSample {
    /// 隐式函数值；零集合对应曲面。
    pub value: f32,
    /// 隐式函数空间梯度。
    pub gradient: XYZ<f32>,
}

/// 解析曲面隐式求值错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceImplicitError {
    /// 输入包含非有限数或曲面参数退化。
    InvalidGeometry,
    /// 点位于隐式梯度奇点。
    SingularGradient,
}

impl fmt::Display for ExactSurfaceImplicitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidGeometry => "解析曲面隐式求值输入无效",
            Self::SingularGradient => "解析曲面隐式梯度位于奇点",
        })
    }
}

/// 计算标准解析曲面的隐式值和梯度。
pub fn sample_analytic_surface_implicit(
    surface: ExactAnalyticSurface,
    point: XYZ<f32>,
    singular_tolerance: f32,
) -> Result<ExactSurfaceImplicitSample, ExactSurfaceImplicitError> {
    if !finite(point) || !singular_tolerance.is_finite() || singular_tolerance <= 0.0 {
        return Err(ExactSurfaceImplicitError::InvalidGeometry);
    }
    let sample = match surface {
        ExactAnalyticSurface::Plane(value) => {
            let normal = value.u_axis.cross(value.v_axis);
            let normal = unit(normal, singular_tolerance)?;
            ExactSurfaceImplicitSample {
                value: (point - value.origin).dot(normal),
                gradient: normal,
            }
        }
        ExactAnalyticSurface::Cylinder(value) => {
            let axis = unit(value.axis, singular_tolerance)?;
            if !value.radius.is_finite() || value.radius <= 0.0 {
                return Err(ExactSurfaceImplicitError::InvalidGeometry);
            }
            let delta = point - value.origin;
            let radial = delta - axis * delta.dot(axis);
            let length = radial.length();
            ExactSurfaceImplicitSample {
                value: length - value.radius,
                gradient: unit(radial, singular_tolerance)?,
            }
        }
        ExactAnalyticSurface::Sphere(value) => {
            if !value.radius.is_finite() || value.radius <= 0.0 {
                return Err(ExactSurfaceImplicitError::InvalidGeometry);
            }
            let radial = point - value.center;
            ExactSurfaceImplicitSample {
                value: radial.length() - value.radius,
                gradient: unit(radial, singular_tolerance)?,
            }
        }
        ExactAnalyticSurface::Cone(value) => {
            let axis = unit(value.axis, singular_tolerance)?;
            let tangent = value.half_angle.tan();
            if !tangent.is_finite() || tangent <= 0.0 {
                return Err(ExactSurfaceImplicitError::InvalidGeometry);
            }
            let delta = point - value.apex;
            let height = delta.dot(axis);
            let radial = delta - axis * height;
            let gradient = radial * 2.0 - axis * (2.0 * height * tangent * tangent);
            ExactSurfaceImplicitSample {
                value: radial.dot(radial) - height * height * tangent * tangent,
                gradient: unit(gradient, singular_tolerance)?,
            }
        }
        ExactAnalyticSurface::Torus(value) => {
            let axis = unit(value.axis, singular_tolerance)?;
            if !value.major_radius.is_finite()
                || value.major_radius <= 0.0
                || !value.minor_radius.is_finite()
                || value.minor_radius <= 0.0
            {
                return Err(ExactSurfaceImplicitError::InvalidGeometry);
            }
            let delta = point - value.center;
            let height = delta.dot(axis);
            let radial = delta - axis * height;
            let radial_length = radial.length();
            let radial_unit = unit(radial, singular_tolerance)?;
            let tube_radial = radial_length - value.major_radius;
            let tube_length = (tube_radial * tube_radial + height * height).sqrt();
            if tube_length <= singular_tolerance {
                return Err(ExactSurfaceImplicitError::SingularGradient);
            }
            ExactSurfaceImplicitSample {
                value: tube_length - value.minor_radius,
                gradient: radial_unit * (tube_radial / tube_length) + axis * (height / tube_length),
            }
        }
    };
    Ok(sample)
}

fn unit(value: XYZ<f32>, tolerance: f32) -> Result<XYZ<f32>, ExactSurfaceImplicitError> {
    let length = value.length();
    if !finite(value) || length <= tolerance {
        Err(ExactSurfaceImplicitError::SingularGradient)
    } else {
        Ok(value / length)
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
