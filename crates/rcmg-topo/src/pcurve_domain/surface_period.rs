//! 解析拉伸面的参数周期推导。

use crate::{CurveGeometry, SurfaceGeometry};

/// 返回曲面 p-curve 第一参数的拓扑周期。
///
/// 参数域构造、分类、网格化和 CAD 算法必须共享该语义，禁止各自猜测接缝周期。
pub fn surface_u_period(surface: &SurfaceGeometry) -> f32 {
    match surface {
        SurfaceGeometry::Cylinder(_)
        | SurfaceGeometry::Cone(_)
        | SurfaceGeometry::Sphere(_)
        | SurfaceGeometry::Torus(_) => core::f32::consts::TAU,
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Arc { .. } | CurveGeometry::CircularArc { .. },
            ..
        } => core::f32::consts::TAU,
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Nurbs(curve),
            ..
        } => closed_nurbs_period(curve).unwrap_or(0.0),
        _ => 0.0,
    }
}

fn closed_nurbs_period(curve: &rcmg_curve::NurbsCurve<f32>) -> Option<f32> {
    let knots = curve.knots();
    let start = *knots.get(curve.degree())?;
    let end = *knots.get(curve.control_points().len())?;
    let period = end - start;
    if !period.is_finite() || period <= f32::EPSILON {
        return None;
    }
    let first = curve.evaluate(start);
    let last = curve.evaluate(end);
    let scale = first.length().max(last.length()).max(1.0);
    let closure_tolerance = f32::EPSILON * scale * 64.0;
    ((first - last).length() <= closure_tolerance).then_some(period)
}
