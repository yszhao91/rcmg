//! 任意空间平面适配原PlaneSurface，不新建同义平面数据或改变原点。
use super::types::*;
use alloc::vec::Vec;
use rcmg_core::{XY, XYZ};
use rcmg_geometry::Polygon2;
use rcmg_surface::PlaneSurface;

/// 将m制共面空间环投影到原正交单位参数框；不自动猜平面、不窄化精度。
/// 单位轴/正交校验用无量纲舍入预算；离面校验使用显式m容差。
pub fn project_polygon_contours(
    plane: &PlaneSurface<f64>,
    contours: &[Vec<XYZ<f64>>],
    tolerance_m: f64,
) -> Result<Vec<Polygon2<f64>>, PolygonError> {
    if !tolerance_m.is_finite() || tolerance_m <= 0. {
        return Err(PolygonError::InvalidInput);
    }
    validate_frame(plane)?;
    let normal = plane.u_axis.cross(plane.v_axis);
    contours
        .iter()
        .map(|ring| {
            ring.iter()
                .map(|&p| {
                    if !finite(p) {
                        return Err(PolygonError::InvalidInput);
                    }
                    let d = p - plane.origin;
                    let u = d.dot(plane.u_axis);
                    let v = d.dot(plane.v_axis);
                    let distance = d.dot(normal);
                    if ![u, v, distance].into_iter().all(f64::is_finite) {
                        return Err(PolygonError::NumericResolution);
                    }
                    if distance.abs() > tolerance_m {
                        return Err(PolygonError::NonPlanar);
                    }
                    Ok(XY::new(u, v))
                })
                .collect::<Result<Vec<_>, _>>()
                .map(Polygon2::new)
        })
        .collect()
}
/// 沿原平面恢复正规结果；只做数据投影，区域/孔关系仍由PolygonSet保持。
pub fn restore_polygon_boundaries(
    plane: &PlaneSurface<f64>,
    set: &PolygonSet,
) -> Result<Vec<Vec<XYZ<f64>>>, PolygonError> {
    validate_frame(plane)?;
    set.boundaries()
        .map(|b| {
            b.polygon
                .vertices
                .iter()
                .map(|p| {
                    let point = plane.evaluate(p.x, p.y);
                    if finite(point) {
                        Ok(point)
                    } else {
                        Err(PolygonError::NumericResolution)
                    }
                })
                .collect()
        })
        .collect()
}
fn finite(p: XYZ<f64>) -> bool {
    [p.x, p.y, p.z].into_iter().all(f64::is_finite)
}
fn validate_frame(plane: &PlaneSurface<f64>) -> Result<(), PolygonError> {
    if !finite(plane.origin)
        || !finite(plane.u_axis)
        || !finite(plane.v_axis)
        || (plane.u_axis.length_squared() - 1.).abs() > 64. * f64::EPSILON
        || (plane.v_axis.length_squared() - 1.).abs() > 64. * f64::EPSILON
        || plane.u_axis.dot(plane.v_axis).abs() > 64. * f64::EPSILON
    {
        return Err(PolygonError::InvalidInput);
    }
    Ok(())
}
