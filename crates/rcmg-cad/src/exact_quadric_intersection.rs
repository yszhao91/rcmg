//! 常用解析二次曲面的闭式求交。

use core::fmt;
use rcmg_core::XYZ;
use rcmg_surface::{CylindricalSurface, SphericalSurface};

use crate::{ExactLine, ExactPlane};

/// 三维空间圆。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactCircle3 {
    /// 圆心。
    pub center: XYZ<f32>,
    /// 单位法向。
    pub normal: XYZ<f32>,
    /// 半径。
    pub radius: f32,
}

/// 三维空间椭圆，以两个正交半轴向量表达。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactEllipse3 {
    /// 椭圆中心。
    pub center: XYZ<f32>,
    /// 第一半轴向量。
    pub axis_u: XYZ<f32>,
    /// 第二半轴向量。
    pub axis_v: XYZ<f32>,
}

/// 平面与球面的交集。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlaneSphereIntersection {
    /// 没有交集。
    Empty,
    /// 相切于唯一点。
    Tangent(XYZ<f32>),
    /// 相交为圆。
    Circle(ExactCircle3),
}

/// 两个球面的交集。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SphereSphereIntersection {
    /// 两球面重合。
    Coincident,
    /// 没有交集。
    Empty,
    /// 内切或外切于唯一点。
    Tangent(XYZ<f32>),
    /// 相交为圆。
    Circle(ExactCircle3),
}

/// 平面与无限圆柱面的交集。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlaneCylinderIntersection {
    /// 没有交集。
    Empty,
    /// 平面平行于轴并与圆柱相切。
    TangentLine(ExactLine),
    /// 平面平行于轴并截出两条母线。
    ParallelLines([ExactLine; 2]),
    /// 平面垂直于圆柱轴，截出圆。
    Circle(ExactCircle3),
    /// 斜截圆柱得到椭圆。
    Ellipse(ExactEllipse3),
}

/// 解析二次曲面求交错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactQuadricIntersectionError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 半径不是有限正数。
    InvalidRadius,
    /// 圆柱轴方向退化。
    DegenerateAxis,
    /// 输入包含非有限坐标。
    NonFiniteGeometry,
}

impl fmt::Display for ExactQuadricIntersectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidTolerance => "二次曲面求交容差必须是有限正数",
            Self::InvalidRadius => "二次曲面半径必须是有限正数",
            Self::DegenerateAxis => "圆柱轴方向退化",
            Self::NonFiniteGeometry => "二次曲面包含非有限坐标",
        };
        formatter.write_str(message)
    }
}

/// 计算无限平面和球面的闭式交集。
pub fn intersect_plane_sphere(
    plane: ExactPlane,
    sphere: SphericalSurface<f32>,
    tolerance: f32,
) -> Result<PlaneSphereIntersection, ExactQuadricIntersectionError> {
    validate(tolerance, &[sphere.radius], &[sphere.center])?;
    let distance = plane.signed_distance(sphere.center);
    let absolute = distance.abs();
    if absolute > sphere.radius + tolerance {
        return Ok(PlaneSphereIntersection::Empty);
    }
    let center = sphere.center - plane.normal * distance;
    let radius_squared = (sphere.radius * sphere.radius - distance * distance).max(0.0);
    if radius_squared <= tolerance * tolerance {
        Ok(PlaneSphereIntersection::Tangent(center))
    } else {
        Ok(PlaneSphereIntersection::Circle(ExactCircle3 {
            center,
            normal: plane.normal,
            radius: radius_squared.sqrt(),
        }))
    }
}

/// 计算两个球面的闭式交集。
pub fn intersect_spheres(
    first: SphericalSurface<f32>,
    second: SphericalSurface<f32>,
    tolerance: f32,
) -> Result<SphereSphereIntersection, ExactQuadricIntersectionError> {
    validate(
        tolerance,
        &[first.radius, second.radius],
        &[first.center, second.center],
    )?;
    let delta = second.center - first.center;
    let distance = magnitude(delta);
    if distance <= tolerance {
        return Ok(if (first.radius - second.radius).abs() <= tolerance {
            SphereSphereIntersection::Coincident
        } else {
            SphereSphereIntersection::Empty
        });
    }
    if distance > first.radius + second.radius + tolerance
        || distance < (first.radius - second.radius).abs() - tolerance
    {
        return Ok(SphereSphereIntersection::Empty);
    }
    let normal = delta / distance;
    let offset = (first.radius * first.radius - second.radius * second.radius
        + distance * distance)
        / (2.0 * distance);
    let center = first.center + normal * offset;
    let radius_squared = (first.radius * first.radius - offset * offset).max(0.0);
    if radius_squared <= tolerance * tolerance {
        Ok(SphereSphereIntersection::Tangent(center))
    } else {
        Ok(SphereSphereIntersection::Circle(ExactCircle3 {
            center,
            normal,
            radius: radius_squared.sqrt(),
        }))
    }
}

/// 计算无限平面和无限圆柱面的闭式交集。
pub fn intersect_plane_cylinder(
    plane: ExactPlane,
    cylinder: CylindricalSurface<f32>,
    tolerance: f32,
) -> Result<PlaneCylinderIntersection, ExactQuadricIntersectionError> {
    validate(
        tolerance,
        &[cylinder.radius],
        &[cylinder.origin, cylinder.axis],
    )?;
    let axis_length = magnitude(cylinder.axis);
    if axis_length <= tolerance {
        return Err(ExactQuadricIntersectionError::DegenerateAxis);
    }
    let axis = cylinder.axis / axis_length;
    let axial_dot = dot(plane.normal, axis);
    let signed_offset = plane.offset - dot(plane.normal, cylinder.origin);
    if axial_dot.abs() <= tolerance {
        let distance = signed_offset.abs();
        if distance > cylinder.radius + tolerance {
            return Ok(PlaneCylinderIntersection::Empty);
        }
        let side = normalized(cross(axis, plane.normal));
        let base = cylinder.origin + plane.normal * signed_offset;
        let half_gap = (cylinder.radius * cylinder.radius - distance * distance)
            .max(0.0)
            .sqrt();
        if half_gap <= tolerance {
            return Ok(PlaneCylinderIntersection::TangentLine(ExactLine {
                origin: base,
                direction: axis,
            }));
        }
        return Ok(PlaneCylinderIntersection::ParallelLines([
            ExactLine {
                origin: base + side * half_gap,
                direction: axis,
            },
            ExactLine {
                origin: base - side * half_gap,
                direction: axis,
            },
        ]));
    }
    let center = cylinder.origin + axis * (signed_offset / axial_dot);
    if (axial_dot.abs() - 1.0).abs() <= tolerance {
        return Ok(PlaneCylinderIntersection::Circle(ExactCircle3 {
            center,
            normal: plane.normal,
            radius: cylinder.radius,
        }));
    }
    let axis_u = normalized(cross(axis, plane.normal)) * cylinder.radius;
    let radial_v = cross(axis, normalized(cross(axis, plane.normal)));
    let axis_v = (radial_v - axis * (dot(plane.normal, radial_v) / axial_dot)) * cylinder.radius;
    Ok(PlaneCylinderIntersection::Ellipse(ExactEllipse3 {
        center,
        axis_u,
        axis_v,
    }))
}

fn validate(
    tolerance: f32,
    radii: &[f32],
    points: &[XYZ<f32>],
) -> Result<(), ExactQuadricIntersectionError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactQuadricIntersectionError::InvalidTolerance);
    }
    if radii
        .iter()
        .any(|radius| !radius.is_finite() || *radius <= 0.0)
    {
        return Err(ExactQuadricIntersectionError::InvalidRadius);
    }
    if points.iter().any(|point| !finite(*point)) {
        return Err(ExactQuadricIntersectionError::NonFiniteGeometry);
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
