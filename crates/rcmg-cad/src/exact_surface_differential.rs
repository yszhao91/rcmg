//! B-Rep 各类参数曲面的统一位置、切标架与法曲率求值。

use core::fmt;

use rcmg_core::XYZ;
use rcmg_surface::{NurbsSurfaceDifferentialError, evaluate_nurbs_surface_jet};
use rcmg_topo::SurfaceGeometry;

mod extrusion;
mod finite_difference;
pub(crate) use extrusion::area_scale;
use finite_difference::{first_derivative, second_derivative};
use rcmg_topo::tessellation::{evaluate_curve, evaluate_loft_surface, evaluate_sweep_frame};

/// 数值微分步长和退化阈值。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSurfaceDifferentialOptions {
    /// 参数空间基础差分步长。
    pub parameter_step: f32,
    /// 切向量和度量行列式的退化阈值。
    pub singular_tolerance: f32,
}

impl Default for ExactSurfaceDifferentialOptions {
    fn default() -> Self {
        Self {
            parameter_step: 1.0e-4,
            singular_tolerance: 1.0e-8,
        }
    }
}

/// 参数点处的一阶曲面微分标架。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSurfaceDifferentialFrame {
    /// 曲面位置。
    pub point: XYZ<f32>,
    /// U 参数偏导。
    pub derivative_u: XYZ<f32>,
    /// V 参数偏导。
    pub derivative_v: XYZ<f32>,
    /// 由 U×V 确定的单位法向。
    pub normal: XYZ<f32>,
}

impl ExactSurfaceDifferentialFrame {
    /// 把曲面切平面内的三维单位方向转换为 UV 参数方向。
    pub fn parameter_direction(
        self,
        tangent: XYZ<f32>,
        singular_tolerance: f32,
    ) -> Result<[f32; 2], ExactSurfaceDifferentialError> {
        let tangent = normalized_tangent(self.normal, tangent, singular_tolerance)?;
        let e = self.derivative_u.dot(self.derivative_u);
        let f = self.derivative_u.dot(self.derivative_v);
        let g = self.derivative_v.dot(self.derivative_v);
        let determinant = e * g - f * f;
        if !determinant.is_finite() || determinant.abs() <= singular_tolerance {
            return Err(ExactSurfaceDifferentialError::SingularFrame);
        }
        let right_u = self.derivative_u.dot(tangent);
        let right_v = self.derivative_v.dot(tangent);
        Ok([
            (right_u * g - right_v * f) / determinant,
            (right_v * e - right_u * f) / determinant,
        ])
    }
}

/// 曲面微分求值错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceDifferentialError {
    /// 选项或参数包含非有限值。
    InvalidInput,
    /// 当前曲面 Provider 无法在指定参数处求值。
    Evaluation,
    /// U、V 偏导不能形成有效切平面。
    SingularFrame,
    /// 指定三维方向不位于有效切平面内。
    DegenerateDirection,
    /// 中心和单边差分均越出有效参数域。
    DerivativeUnavailable,
    /// NURBS 解析射流求值失败。
    Nurbs(NurbsSurfaceDifferentialError),
}

impl fmt::Display for ExactSurfaceDifferentialError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "曲面微分输入无效",
            Self::Evaluation => "曲面参数点求值失败",
            Self::SingularFrame => "曲面参数点切标架奇异",
            Self::DegenerateDirection => "曲面切向方向退化",
            Self::DerivativeUnavailable => "曲面边界无法建立稳定数值导数",
            Self::Nurbs(error) => return write!(formatter, "NURBS 曲面解析微分失败: {error}"),
        })
    }
}

impl std::error::Error for ExactSurfaceDifferentialError {}

/// 在任意受支持 B-Rep 曲面参数点处求值位置。
pub fn evaluate_surface_point(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
) -> Result<XYZ<f32>, ExactSurfaceDifferentialError> {
    if !uv[0].is_finite() || !uv[1].is_finite() {
        return Err(ExactSurfaceDifferentialError::InvalidInput);
    }
    let point = match surface {
        SurfaceGeometry::Offset { base, distance } => {
            let frame = evaluate_surface_differential(
                base,
                uv,
                ExactSurfaceDifferentialOptions::default(),
            )?;
            frame.point + frame.normal * *distance
        }
        SurfaceGeometry::Nurbs(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::RationalTriangularBezier(value) => value
            .evaluate(uv[0], uv[1])
            .map_err(|_| ExactSurfaceDifferentialError::Evaluation)?,
        SurfaceGeometry::Plane(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Cylinder(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Sphere(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Cone(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Torus(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Revolution(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Loft(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Extrusion(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::Ruled(value) => value.evaluate(uv[0], uv[1]),
        SurfaceGeometry::CurveExtrusion { profile, direction } => {
            evaluate_curve(profile, uv[0]) + *direction * uv[1]
        }
        SurfaceGeometry::CurveRevolution {
            profile,
            axis_origin,
            axis_direction,
            ..
        } => rotate_about_axis(
            evaluate_curve(profile, uv[0]),
            *axis_origin,
            *axis_direction,
            uv[1],
        ),
        SurfaceGeometry::CurveSweep { profile, law, .. } => {
            let local = evaluate_curve(profile, uv[0]);
            let frame = evaluate_sweep_frame(law, uv[1]);
            frame.origin
                + frame.x_axis * (local.x * frame.scale)
                + frame.y_axis * (local.y * frame.scale)
                + frame.tangent * local.z
        }
        SurfaceGeometry::CurveLoft { .. } => {
            evaluate_loft_surface(surface, uv)
                .map_err(|_| ExactSurfaceDifferentialError::Evaluation)?
                .0
        }
    };
    finite(point)
        .then_some(point)
        .ok_or(ExactSurfaceDifferentialError::Evaluation)
}

/// 求值曲面位置、U/V 偏导和单位法向；平面使用解析常量偏导，解析母线拉伸复用一阶导数，其余数值边界用单边模板。
pub fn evaluate_surface_differential(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
    options: ExactSurfaceDifferentialOptions,
) -> Result<ExactSurfaceDifferentialFrame, ExactSurfaceDifferentialError> {
    validate(options)?;
    if let SurfaceGeometry::Nurbs(surface) = surface {
        let jet = evaluate_nurbs_surface_jet(surface, uv[0], uv[1])
            .map_err(ExactSurfaceDifferentialError::Nurbs)?;
        return Ok(ExactSurfaceDifferentialFrame {
            point: jet.point,
            derivative_u: jet.derivative_u,
            derivative_v: jet.derivative_v,
            normal: jet.normal,
        });
    }
    if let SurfaceGeometry::RationalTriangularBezier(surface) = surface {
        let jet = surface
            .evaluate_jet(uv[0], uv[1])
            .map_err(|_| ExactSurfaceDifferentialError::Evaluation)?;
        return Ok(ExactSurfaceDifferentialFrame {
            point: jet.point,
            derivative_u: jet.derivative_u,
            derivative_v: jet.derivative_v,
            normal: jet.normal,
        });
    }
    let point = evaluate_surface_point(surface, uv)?;
    let (derivative_u, derivative_v) = if let SurfaceGeometry::Plane(plane) = surface {
        // S(u,v)=O+uU+vV；不得从大坐标f32位置相减制造平面不存在的导数噪声。
        (plane.u_axis, plane.v_axis)
    } else if let Some((du, dv)) = extrusion::derivatives(surface, uv.map(f64::from))? {
        let narrow = |v: XYZ<f64>| XYZ::new(v.x as f32, v.y as f32, v.z as f32);
        (narrow(du), narrow(dv))
    } else {
        (
            first_derivative(surface, uv, [1.0, 0.0], point, options.parameter_step)?,
            first_derivative(surface, uv, [0.0, 1.0], point, options.parameter_step)?,
        )
    };
    let cross = derivative_u.cross(derivative_v);
    let length = cross.length();
    // Plane参数轴允许任意尺度，Jacobian有面积量纲，不能拿方向的长度阈值拒绝它。
    let minimum = if matches!(surface, SurfaceGeometry::Plane(_)) {
        0.0
    } else {
        options.singular_tolerance
    };
    if !length.is_finite() || length <= minimum {
        return Err(ExactSurfaceDifferentialError::SingularFrame);
    }
    Ok(ExactSurfaceDifferentialFrame {
        point,
        derivative_u,
        derivative_v,
        normal: cross / length,
    })
}

/// 求值指定三维切向对应的法曲率向量。
pub fn evaluate_surface_normal_curvature(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
    tangent: XYZ<f32>,
    options: ExactSurfaceDifferentialOptions,
) -> Result<XYZ<f32>, ExactSurfaceDifferentialError> {
    validate(options)?;
    let frame = evaluate_surface_differential(surface, uv, options)?;
    if matches!(surface, SurfaceGeometry::Plane(_)) {
        // 已沿原合同验证参数、切平面和方向；Plane的三个二阶偏导均严格为零。
        normalized_tangent(frame.normal, tangent, options.singular_tolerance)?;
        return Ok(XYZ::new(0.0, 0.0, 0.0));
    }
    let direction = frame.parameter_direction(tangent, options.singular_tolerance)?;
    if let SurfaceGeometry::Nurbs(surface) = surface {
        let jet = evaluate_nurbs_surface_jet(surface, uv[0], uv[1])
            .map_err(ExactSurfaceDifferentialError::Nurbs)?;
        let second = jet.derivative_uu * (direction[0] * direction[0])
            + jet.derivative_uv * (2.0 * direction[0] * direction[1])
            + jet.derivative_vv * (direction[1] * direction[1]);
        return Ok(frame.normal * second.dot(frame.normal));
    }
    let second = second_derivative(surface, uv, direction, frame.point, options.parameter_step)?;
    Ok(frame.normal * second.dot(frame.normal))
}

fn rotate_about_axis(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let axis = axis / axis.length();
    let value = point - origin;
    let cosine = angle.cos();
    let sine = angle.sin();
    origin + value * cosine + axis.cross(value) * sine + axis * axis.dot(value) * (1.0 - cosine)
}

fn validate(options: ExactSurfaceDifferentialOptions) -> Result<(), ExactSurfaceDifferentialError> {
    if !options.parameter_step.is_finite()
        || options.parameter_step <= 0.0
        || !options.singular_tolerance.is_finite()
        || options.singular_tolerance <= 0.0
    {
        Err(ExactSurfaceDifferentialError::InvalidInput)
    } else {
        Ok(())
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn normalized_tangent(
    normal: XYZ<f32>,
    tangent: XYZ<f32>,
    singular_tolerance: f32,
) -> Result<XYZ<f32>, ExactSurfaceDifferentialError> {
    let tangent = tangent - normal * tangent.dot(normal);
    let tangent_length = tangent.length();
    if !tangent_length.is_finite() || tangent_length <= singular_tolerance {
        return Err(ExactSurfaceDifferentialError::DegenerateDirection);
    }
    Ok(tangent / tangent_length)
}

#[cfg(test)]
mod tests;
