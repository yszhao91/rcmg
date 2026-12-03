//! 平面与无限双圆锥面的解析二次曲线求交。

use core::fmt;
use rcmg_core::XYZ;
use rcmg_surface::ConicalSurface;

use crate::ExactPlane;

/// 平面二次曲线的几何类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactConicKind {
    /// 圆。
    Circle,
    /// 椭圆。
    Ellipse,
    /// 抛物线。
    Parabola,
    /// 双曲线。
    Hyperbola,
    /// 平面只经过圆锥顶点。
    ApexPoint,
    /// 平面与圆锥沿一条母线相切。
    TangentLine,
    /// 平面经过顶点并截出两条母线。
    PairOfLines,
}

/// 位于一个三维平面内的完整隐式二次曲线。
///
/// 局部点为 `origin + axis_u*x + axis_v*y`，系数依次表示
/// `A*x² + B*x*y + C*y² + D*x + E*y + F = 0`。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactPlaneConic {
    /// 平面局部坐标原点。
    pub origin: XYZ<f32>,
    /// 第一单位坐标轴。
    pub axis_u: XYZ<f32>,
    /// 第二单位坐标轴。
    pub axis_v: XYZ<f32>,
    /// 隐式二次曲线系数 `[A, B, C, D, E, F]`。
    pub coefficients: [f32; 6],
    /// 曲线类型。
    pub kind: ExactConicKind,
}

/// 平面圆锥求交错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactConicIntersectionError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 圆锥轴方向退化。
    DegenerateAxis,
    /// 圆锥半角不位于 `(0, π/2)`。
    InvalidHalfAngle,
    /// 输入包含非有限值。
    NonFiniteGeometry,
}

impl fmt::Display for ExactConicIntersectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTolerance => "圆锥求交容差必须是有限正数",
            Self::DegenerateAxis => "圆锥轴方向退化",
            Self::InvalidHalfAngle => "圆锥半角必须位于 0 到 π/2 之间",
            Self::NonFiniteGeometry => "圆锥求交输入包含非有限值",
        };
        formatter.write_str(message)
    }
}

/// 计算无限平面和无限双圆锥面的解析交线。
pub fn intersect_plane_cone(
    plane: ExactPlane,
    cone: ConicalSurface<f32>,
    tolerance: f32,
) -> Result<ExactPlaneConic, ExactConicIntersectionError> {
    validate(plane, cone, tolerance)?;
    let axis = normalized(cone.axis);
    let reference = if plane.normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let axis_u = normalized(cross(reference, plane.normal));
    let axis_v = cross(plane.normal, axis_u);
    let offset = plane.origin - cone.apex;
    let cosine_squared = cone.half_angle.cos().powi(2);
    let project_origin = dot(offset, axis);
    let project_u = dot(axis_u, axis);
    let project_v = dot(axis_v, axis);
    let a = project_u * project_u - cosine_squared;
    let b = 2.0 * (project_u * project_v - cosine_squared * dot(axis_u, axis_v));
    let c = project_v * project_v - cosine_squared;
    let d = 2.0 * (project_origin * project_u - cosine_squared * dot(offset, axis_u));
    let e = 2.0 * (project_origin * project_v - cosine_squared * dot(offset, axis_v));
    let f = project_origin * project_origin - cosine_squared * dot(offset, offset);
    let axis_alignment = dot(plane.normal, axis).abs();
    let tangent_alignment = cone.half_angle.sin();
    let through_apex = plane.signed_distance(cone.apex).abs() <= tolerance;
    let kind = if through_apex {
        if axis_alignment > tangent_alignment + tolerance {
            ExactConicKind::ApexPoint
        } else if (axis_alignment - tangent_alignment).abs() <= tolerance {
            ExactConicKind::TangentLine
        } else {
            ExactConicKind::PairOfLines
        }
    } else if axis_alignment > tangent_alignment + tolerance {
        if (a - c).abs() <= tolerance && b.abs() <= tolerance {
            ExactConicKind::Circle
        } else {
            ExactConicKind::Ellipse
        }
    } else if (axis_alignment - tangent_alignment).abs() <= tolerance {
        ExactConicKind::Parabola
    } else {
        ExactConicKind::Hyperbola
    };
    Ok(ExactPlaneConic {
        origin: plane.origin,
        axis_u,
        axis_v,
        coefficients: [a, b, c, d, e, f],
        kind,
    })
}

fn validate(
    plane: ExactPlane,
    cone: ConicalSurface<f32>,
    tolerance: f32,
) -> Result<(), ExactConicIntersectionError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactConicIntersectionError::InvalidTolerance);
    }
    if !finite(plane.origin)
        || !finite(plane.normal)
        || !finite(cone.apex)
        || !finite(cone.axis)
        || !cone.half_angle.is_finite()
    {
        return Err(ExactConicIntersectionError::NonFiniteGeometry);
    }
    if magnitude(cone.axis) <= tolerance {
        return Err(ExactConicIntersectionError::DegenerateAxis);
    }
    if cone.half_angle <= 0.0 || cone.half_angle >= core::f32::consts::FRAC_PI_2 {
        return Err(ExactConicIntersectionError::InvalidHalfAngle);
    }
    Ok(())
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
