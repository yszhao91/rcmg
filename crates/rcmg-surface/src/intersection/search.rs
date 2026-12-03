//! 保留旧便捷入口。有限种子搜索只能返回已确认的交点，不能认证全局无交/交点全集。
use super::{
    CurveSurfaceIntersection, Surface, numeric as n, refine_curve_surface_intersection,
    refine_ray_surface_intersection,
};
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_curve::Curve;

pub(super) fn sample<T: FloatScalar>((a, b): (T, T), i: usize, count: usize) -> T {
    a + (b - a) * T::from_f32(i as f32) / T::from_f32((count - 1) as f32)
}

/// 在声明参数域内做有限种子搜索，返回去重后的已确认交点。
/// 空结果只表示未发现交点；需区分局部失败时使用 `refine_curve_surface_intersection`。
/// 相切、多分支、共面区间与全集完整性不属于此便捷入口的保证。
pub fn curve_surface_intersection<T: FloatScalar>(
    curve: &dyn Curve<T>,
    surface: &dyn Surface<T>,
    tolerance: T,
) -> Vec<CurveSurfaceIntersection<T>> {
    let mut hits: Vec<CurveSurfaceIntersection<T>> = Vec::new();
    let (ur, vr) = surface.parameter_range();
    let tr = curve.parameter_range();
    if n::tolerance(tolerance, 1).is_err() || ![ur, vr, tr].into_iter().all(n::valid_range) {
        return hits;
    }
    // 曲面种子点只求值一次；旧实现对每个曲线样本重复计算同一100点网格。
    let samples: Vec<_> = (0..9)
        .flat_map(|i| (0..9).map(move |j| (sample(ur, i, 9), sample(vr, j, 9))))
        .map(|uv| (uv, surface.evaluate(uv.0, uv.1)))
        .collect();
    for k in 0..17 {
        let t = sample(tr, k, 17);
        let p = curve.evaluate(t);
        let best = samples
            .iter()
            .filter_map(|(uv, q)| n::norm(p - *q).ok().map(|d| (*uv, d)))
            .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(core::cmp::Ordering::Equal));
        let Some(((u, v), _)) = best else {
            continue;
        };
        let Ok(hit) = refine_curve_surface_intersection(curve, surface, (u, v, t), tolerance, 32)
        else {
            continue;
        };
        // 只合并同一曲线参数附近的解，不能按XYZ丢失自交曲线的另一条参数分支。
        let speed = n::norm(curve.derivative(hit.curve_param)).unwrap_or(T::zero());
        let parameter_tolerance = if speed > T::zero() {
            tolerance / speed
        } else {
            T::zero()
        };
        if !hits.iter().any(|old| {
            (old.curve_param - hit.curve_param).abs() <= parameter_tolerance
                && n::norm(old.point - hit.point).is_ok_and(|d| d <= tolerance)
        }) {
            hits.push(hit);
        }
    }
    hits.sort_by(|a, b| {
        a.curve_param
            .partial_cmp(&b.curve_param)
            .unwrap_or(core::cmp::Ordering::Equal)
    });
    hits
}

/// 返回有限种子搜索发现的最近前向命中，参数适用于非单位方向。
/// `None` 不证明全局无交；确定失败原因使用 `refine_ray_surface_intersection`。
pub fn ray_surface_intersection<T: FloatScalar>(
    origin: XYZ<T>,
    direction: XYZ<T>,
    surface: &dyn Surface<T>,
    tolerance: T,
) -> Option<(XYZ<T>, T, (T, T))> {
    let (ur, vr) = surface.parameter_range();
    if !n::valid_range(ur) || !n::valid_range(vr) || n::tolerance(tolerance, 1).is_err() {
        return None;
    }
    let mut best: Option<CurveSurfaceIntersection<T>> = None;
    for i in 0..9 {
        for j in 0..9 {
            match refine_ray_surface_intersection(
                origin,
                direction,
                surface,
                (sample(ur, i, 9), sample(vr, j, 9)),
                tolerance,
                32,
            ) {
                Ok(hit)
                    if best
                        .as_ref()
                        .is_none_or(|old| hit.curve_param < old.curve_param) =>
                {
                    best = Some(hit);
                }
                _ => {}
            }
        }
    }
    best.map(|hit| (hit.point, hit.curve_param, hit.surface_param))
}
