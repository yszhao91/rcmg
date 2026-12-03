//! 偏移与投影旧入口；求交不在这里重复实现。
use super::SurfaceOperations;
use crate::NurbsSurface;
use rcmg_core::XYZ;

/// 控制网沿采样法向的近似偏移；仅平面等特例是精确等距曲面。
/// 参数采样遵循作者原生节点域，零偏移保持作者数据，不要求法向存在。
pub fn offset_surface(surface: &NurbsSurface, distance: f32) -> NurbsSurface {
    if distance == 0.0 {
        return surface.clone();
    }
    let mut new_control_points = surface.control_points.clone();

    // 对每个控制点沿法向量偏移
    let u_count = new_control_points.len();
    let v_count = if u_count > 0 {
        new_control_points[0].len()
    } else {
        0
    };

    for (i, row) in new_control_points.iter_mut().enumerate().take(u_count) {
        for (j, point) in row.iter_mut().enumerate().take(v_count) {
            // 计算对应的参数值
            let u = if u_count > 1 {
                i as f32 / (u_count - 1) as f32
            } else {
                0.5
            };
            let v = if v_count > 1 {
                j as f32 / (v_count - 1) as f32
            } else {
                0.5
            };

            let native = |knots: &[f32], degree: usize, count: usize, t: f32| {
                (f64::from(knots[degree]) * (1.0 - f64::from(t))
                    + f64::from(knots[count]) * f64::from(t)) as f32
            };
            let u = native(&surface.u_knots, surface.u_degree, u_count, u);
            let v = native(&surface.v_knots, surface.v_degree, v_count, v);
            let normal = surface.normal(u, v);
            *point += normal * distance;
        }
    }

    NurbsSurface::new_with_weights(
        new_control_points,
        surface.weights.clone(),
        surface.u_knots.clone(),
        surface.v_knots.clone(),
        surface.u_degree,
        surface.v_degree,
    )
}

/// 点到曲面的投影
pub fn project_point_to_surface(surface: &NurbsSurface, point: XYZ<f32>) -> (XYZ<f32>, f32, f32) {
    let (u, v) = surface.closest_point(point);
    let projected = surface.evaluate(u, v);
    (projected, u, v)
}
