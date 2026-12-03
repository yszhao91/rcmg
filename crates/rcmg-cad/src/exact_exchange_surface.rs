//! 程序化精确曲面到标准解析曲面的协议无关识别。

use rcmg_core::XYZ;
use rcmg_surface::{CylindricalSurface, PlaneSurface};
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

/// 在不改变几何的前提下，把交换格式可表达的程序化曲面识别为解析曲面。
pub(crate) fn canonical_exchange_surface(value: &SurfaceGeometry) -> Option<SurfaceGeometry> {
    let SurfaceGeometry::CurveExtrusion { profile, direction } = value else {
        return None;
    };
    let direction_length = direction.length();
    if !direction_length.is_finite() || direction_length <= 1.0e-8 {
        return None;
    }
    match profile {
        CurveGeometry::Line { start, end } => {
            let tangent = *end - *start;
            if tangent.length() <= 1.0e-8 || tangent.cross(*direction).length() <= 1.0e-8 {
                return None;
            }
            Some(SurfaceGeometry::Plane(PlaneSurface::new(
                *start, tangent, *direction,
            )))
        }
        CurveGeometry::Arc { center, radius, .. } => {
            cylinder(*center, XYZ::new(0.0, 0.0, 1.0), *direction, *radius)
        }
        CurveGeometry::CircularArc {
            center,
            normal,
            radius,
            ..
        } => cylinder(*center, *normal, *direction, *radius),
        _ => None,
    }
}

fn cylinder(
    center: XYZ<f32>,
    normal: XYZ<f32>,
    direction: XYZ<f32>,
    radius: f32,
) -> Option<SurfaceGeometry> {
    if !normal.x.is_finite()
        || !normal.y.is_finite()
        || !normal.z.is_finite()
        || !direction.x.is_finite()
        || !direction.y.is_finite()
        || !direction.z.is_finite()
        || normal.length() <= f32::EPSILON
        || direction.length() <= f32::EPSILON
    {
        return None;
    }
    let normal = normal.normalize();
    let direction = direction.normalize();
    if !radius.is_finite() || radius <= 0.0 || normal.cross(direction).length() > 1.0e-5 {
        return None;
    }
    Some(SurfaceGeometry::Cylinder(CylindricalSurface::new(
        center, direction, radius,
    )))
}
