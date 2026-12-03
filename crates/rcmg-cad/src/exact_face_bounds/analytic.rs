//! 已验证Line/Arc修剪边界的Plane/圆弧直纹面包围，复用唯一Topo曲线包络与Scalar向外算术。
use rcmg_geometry::{AABB, Box3, Point3};
use rcmg_scalar::Interval64;
use rcmg_topo::{BRepTopology, CurveGeometry, FaceId, SurfaceGeometry, analytic_curve_bounds};

/// 调用方须已认证完整trim闭合及其与Surface的整曲线残差不超过tolerance。
/// Plane坐标为仿射，内部坐标极值不超过边界；ArcExtrusion的v方向为仿射，
/// native边界是常u母线/常v圆弧，v极值在边界；全圆包络覆盖任意u。
/// 原boundary carrier和真实Surface边界可有已认证残差，故只扩大包围而不移动几何。
/// 其它Surface或无法取得原保守包络返回None，不能当作空集/不相交。
pub(crate) fn bounded_line_arc_face_bounds(
    t: &BRepTopology,
    id: FaceId,
    tolerance: f32,
) -> Option<Box3<f64>> {
    if !tolerance.is_finite() || tolerance < 0. {
        return None;
    }
    let face = t.faces.get(id.0)?;
    match &face.surface {
        SurfaceGeometry::Plane(_) => {}
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::CircularArc { .. },
            ..
        } => {}
        _ => return None,
    }
    let mut bounds = AABB::EMPTY;
    for loop_id in core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
        for use_ in &t.loops.get(loop_id.0)?.edges {
            let edge = t.edges.get(use_.edge_id.0)?;
            let (min, max) = analytic_curve_bounds(&edge.curve, edge.parameter_range)?;
            bounds.expand_to_include_aabb(&AABB::from_min_max(min, max));
        }
    }
    let min = [bounds.min.x, bounds.min.y, bounds.min.z];
    let max = [bounds.max.x, bounds.max.y, bounds.max.z];
    let padding = Interval64::new(-f64::from(tolerance), f64::from(tolerance)).ok()?;
    let component = |i: usize| {
        Interval64::new(f64::from(min[i]), f64::from(max[i]))
            .ok()
            .map(|v| v + padding)
    };
    let [x, y, z] = [component(0)?, component(1)?, component(2)?];
    if [x, y, z]
        .iter()
        .any(|v| !v.lower().is_finite() || !v.upper().is_finite())
    {
        return None;
    }
    Some(Box3::new(
        Point3::new(x.lower(), y.lower(), z.lower()),
        Point3::new(x.upper(), y.upper(), z.upper()),
    ))
}
