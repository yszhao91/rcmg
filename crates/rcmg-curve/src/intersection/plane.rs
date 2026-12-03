//! 原曲线与平面入口；端点同侧漏根仍属独立开放项。
use super::types::{IntersectionPoint, IntersectionType};
use crate::operations::Curve;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
/// 曲线与平面递归求交的局部状态。
#[derive(Debug, Clone, Copy)]
struct PlaneSearch<T> {
    origin: XYZ<T>,
    normal: XYZ<T>,
    interval: (T, T),
    depth: usize,
    max_depth: usize,
}

/// 去重交点
fn deduplicate_intersections<T: FloatScalar>(
    intersections: &mut Vec<IntersectionPoint<T>>,
    tolerance: T,
) {
    let mut i = 0;
    while i < intersections.len() {
        let mut j = i + 1;
        while j < intersections.len() {
            let dist = (intersections[i].point - intersections[j].point).length();
            if dist < tolerance {
                intersections.remove(j);
            } else {
                j += 1;
            }
        }
        i += 1;
    }
}

/// 曲线与平面求交
///
/// # 参数
/// - `curve`: 曲线
/// - `plane_origin`: 平面上一点
/// - `plane_normal`: 平面法向量（归一化）
/// - `tolerance`: 容差
///
/// # 返回
/// 交点列表
pub fn curve_plane_intersection<T: FloatScalar>(
    curve: &dyn Curve<T>,
    plane_origin: XYZ<T>,
    plane_normal: XYZ<T>,
    tolerance: T,
) -> Vec<IntersectionPoint<T>> {
    let mut intersections = Vec::new();
    let (t_min, t_max) = curve.parameter_range();

    // 使用二分法查找所有交点
    find_plane_intersections_recursive(
        curve,
        PlaneSearch {
            origin: plane_origin,
            normal: plane_normal,
            interval: (t_min, t_max),
            depth: 0,
            max_depth: 20,
        },
        tolerance,
        &mut intersections,
    );

    deduplicate_intersections(&mut intersections, tolerance);
    intersections
}

/// 递归查找曲线与平面的交点
fn find_plane_intersections_recursive<T: FloatScalar>(
    curve: &dyn Curve<T>,
    search: PlaneSearch<T>,
    tolerance: T,
    intersections: &mut Vec<IntersectionPoint<T>>,
) {
    if search.depth > search.max_depth {
        return;
    }

    let (t_min, t_max) = search.interval;

    let p_min = curve.evaluate(t_min);
    let p_max = curve.evaluate(t_max);

    let d_min = (p_min - search.origin).dot(search.normal);
    let d_max = (p_max - search.origin).dot(search.normal);

    // 两端点在平面同侧，无交点
    if d_min * d_max > tolerance * tolerance {
        return;
    }

    // 参数范围足够小，使用线性插值
    if (t_max - t_min) < tolerance * T::from_f32(10.0) {
        if d_min.abs() < tolerance {
            intersections.push(IntersectionPoint {
                point: p_min,
                t1: t_min,
                t2: None,
                intersection_type: IntersectionType::Transversal,
            });
        } else if d_max.abs() < tolerance {
            intersections.push(IntersectionPoint {
                point: p_max,
                t1: t_max,
                t2: None,
                intersection_type: IntersectionType::Transversal,
            });
        } else if d_min * d_max < T::zero() {
            // 线性插值估计交点
            let t = t_min + (t_max - t_min) * d_min.abs() / (d_min.abs() + d_max.abs());
            let point = curve.evaluate(t);

            intersections.push(IntersectionPoint {
                point,
                t1: t,
                t2: None,
                intersection_type: IntersectionType::Transversal,
            });
        }
        return;
    }

    // 继续细分
    let t_mid = (t_min + t_max) / T::from_f32(2.0);
    find_plane_intersections_recursive(
        curve,
        PlaneSearch {
            interval: (t_min, t_mid),
            depth: search.depth + 1,
            ..search
        },
        tolerance,
        intersections,
    );
    find_plane_intersections_recursive(
        curve,
        PlaneSearch {
            interval: (t_mid, t_max),
            depth: search.depth + 1,
            ..search
        },
        tolerance,
        intersections,
    );
}
