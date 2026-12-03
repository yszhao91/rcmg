use super::{FaceIntersection, IntersectionCurve};
use crate::boolean::BooleanError;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_geometry::Plane;

/// 计算平面与参数曲面的交线
///
/// 使用网格采样和行进立方体算法追踪交线。
///
/// # 参数
/// - `plane`: 平面
/// - `surface_eval`: 曲面求值函数 (u, v) -> 点
/// - `u_range`: U 参数范围 (min, max)
/// - `v_range`: V 参数范围 (min, max)
/// - `resolution`: 采样分辨率（每个方向的采样点数）
///
/// # 返回
/// 交线的采样点序列
pub fn intersect_plane_surface<T, F>(
    plane: &Plane<T>,
    surface_eval: F,
    u_range: (T, T),
    v_range: (T, T),
    resolution: usize,
) -> Result<FaceIntersection<T>, BooleanError>
where
    T: FloatScalar,
    F: Fn(T, T) -> XYZ<T>,
{
    let epsilon = T::from_f32(1e-6);
    let mut intersection_points = Vec::new();

    // 在参数空间中采样
    let resolution_t = T::from_f32(resolution as f32);
    let u_step = (u_range.1 - u_range.0) / resolution_t;
    let v_step = (v_range.1 - v_range.0) / resolution_t;

    // 使用行进方格算法（Marching Squares）追踪交线
    for i in 0..resolution {
        for j in 0..resolution {
            let i_t = T::from_f32(i as f32);
            let j_t = T::from_f32(j as f32);
            let u0 = u_range.0 + i_t * u_step;
            let u1 = u0 + u_step;
            let v0 = v_range.0 + j_t * v_step;
            let v1 = v0 + v_step;

            // 计算网格四个角点
            let p00 = surface_eval(u0, v0);
            let p10 = surface_eval(u1, v0);
            let p01 = surface_eval(u0, v1);
            let p11 = surface_eval(u1, v1);

            // 计算四个角点到平面的有符号距离
            let d00 = plane.distance_to_point(p00);
            let d10 = plane.distance_to_point(p10);
            let d01 = plane.distance_to_point(p01);
            let d11 = plane.distance_to_point(p11);

            // 检查是否有符号变化（交线穿过此网格）
            let signs = [d00 > epsilon, d10 > epsilon, d01 > epsilon, d11 > epsilon];

            // 如果所有点都在同一侧，跳过
            if signs.iter().all(|&s| s) || signs.iter().all(|&s| !s) {
                continue;
            }

            // 使用线性插值找到交点
            // 检查四条边
            if (d00 > T::zero()) != (d10 > T::zero()) {
                // 底边 (u0,v0) -> (u1,v0)
                let t = d00.abs() / (d00.abs() + d10.abs());
                let u = u0 + (u1 - u0) * t;
                let point = surface_eval(u, v0);
                intersection_points.push(point);
            }

            if (d10 > T::zero()) != (d11 > T::zero()) {
                // 右边 (u1,v0) -> (u1,v1)
                let t = d10.abs() / (d10.abs() + d11.abs());
                let v = v0 + (v1 - v0) * t;
                let point = surface_eval(u1, v);
                intersection_points.push(point);
            }

            if (d00 > T::zero()) != (d01 > T::zero()) {
                // 左边 (u0,v0) -> (u0,v1)
                let t = d00.abs() / (d00.abs() + d01.abs());
                let v = v0 + (v1 - v0) * t;
                let point = surface_eval(u0, v);
                intersection_points.push(point);
            }

            if (d01 > T::zero()) != (d11 > T::zero()) {
                // 顶边 (u0,v1) -> (u1,v1)
                let t = d01.abs() / (d01.abs() + d11.abs());
                let u = u0 + (u1 - u0) * t;
                let point = surface_eval(u, v1);
                intersection_points.push(point);
            }
        }
    }

    // 去重（合并距离很近的点）
    let mut unique_points = Vec::new();
    for point in intersection_points {
        let is_duplicate = unique_points
            .iter()
            .any(|&p: &XYZ<T>| (p - point).length() < epsilon * T::from_f32(10.0));
        if !is_duplicate {
            unique_points.push(point);
        }
    }

    if unique_points.is_empty() {
        return Ok(FaceIntersection::empty());
    }

    // 如果只有少量点，作为孤立点返回
    if unique_points.len() < 3 {
        return Ok(FaceIntersection {
            curves: Vec::new(),
            points: unique_points,
        });
    }

    // 否则作为折线返回
    Ok(FaceIntersection {
        curves: alloc::vec![IntersectionCurve::Polyline(unique_points)],
        points: Vec::new(),
    })
}
