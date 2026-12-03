//! 曲线操作模块
//!
//! 提供曲线的高级操作：偏移、求交、投影、长度计算等。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

mod adapters;
mod curve;
pub use curve::Curve;
#[cfg(test)]
mod tests;

/// 兼容命名入口；只消费同一个区间求交实现，报告保留未解决区域。
pub fn intersect_curves<T: FloatScalar + Into<f64>>(
    first: &dyn Curve<T>,
    second: &dyn Curve<T>,
    tolerance: T,
    max_iterations: usize,
) -> Result<
    crate::intersection::CurveIntersectionReport<T>,
    crate::intersection::CurveIntersectionError,
> {
    crate::intersection::curve_curve_intersection_with_options(
        first,
        second,
        crate::intersection::CurveIntersectionOptions {
            maximum_iterations: max_iterations,
            ..crate::intersection::CurveIntersectionOptions::new(tolerance)
        },
    )
}

/// 曲线偏移
///
/// 将曲线沿法向量方向偏移指定距离。
///
/// # 参数
///
/// - `curve`: 原始曲线
/// - `distance`: 偏移距离（正值向外，负值向内）
/// - `samples`: 采样点数量
///
/// # 返回
///
/// 偏移后的曲线点集
pub fn offset_curve<T: FloatScalar>(
    curve: &dyn Curve<T>,
    distance: T,
    samples: usize,
) -> Vec<XYZ<T>> {
    let (t_min, t_max) = curve.parameter_range();
    let mut result = Vec::with_capacity(samples);

    for i in 0..samples {
        let t = t_min + (t_max - t_min) * T::from_f32(i as f32) / T::from_f32((samples - 1) as f32);
        let point = curve.evaluate(t);
        let tangent = curve.tangent(t);

        // 计算法向量（假设在 XY 平面）
        let normal = XYZ::new(T::zero() - tangent.y, tangent.x, T::zero()).normalize();

        // 偏移点
        let offset_point = point + normal * distance;
        result.push(offset_point);
    }

    result
}

/// 点到曲线的投影
///
/// 找到曲线上距离给定点最近的点。
///
/// # 参数
///
/// - `point`: 待投影的点
/// - `curve`: 目标曲线
/// - `samples`: 采样点数量
///
/// # 返回
///
/// (参数值, 投影点)
pub fn project_point_to_curve<T: FloatScalar>(
    point: XYZ<T>,
    curve: &dyn Curve<T>,
    samples: usize,
) -> (T, XYZ<T>) {
    let (t_min, t_max) = curve.parameter_range();
    let mut min_dist = T::from_f32(f32::MAX);
    let mut best_t = t_min;
    let mut best_point = curve.evaluate(t_min);

    // 粗略搜索
    for i in 0..samples {
        let t = t_min + (t_max - t_min) * T::from_f32(i as f32) / T::from_f32((samples - 1) as f32);
        let p = curve.evaluate(t);
        let dist = (p - point).length();

        if dist < min_dist {
            min_dist = dist;
            best_t = t;
            best_point = p;
        }
    }

    // 精细搜索（在最近点附近）
    let dt = (t_max - t_min) / T::from_f32(samples as f32);
    let search_range = dt * T::from_f32(2.0);
    let fine_samples = 20;

    for i in 0..fine_samples {
        let t = (best_t - search_range)
            + search_range * T::from_f32(2.0) * T::from_f32(i as f32)
                / T::from_f32((fine_samples - 1) as f32);

        if t >= t_min && t <= t_max {
            let p = curve.evaluate(t);
            let dist = (p - point).length();

            if dist < min_dist {
                min_dist = dist;
                best_t = t;
                best_point = p;
            }
        }
    }

    (best_t, best_point)
}

/// 计算曲线长度
///
/// 使用自适应辛普森积分计算曲线长度。
///
/// # 参数
///
/// - `curve`: 曲线
/// - `t0`: 起始参数
/// - `t1`: 终止参数
/// - `tolerance`: 容差
///
/// # 返回
///
/// 曲线长度
pub fn curve_length<T: FloatScalar>(curve: &dyn Curve<T>, t0: T, t1: T, tolerance: T) -> T {
    adaptive_simpson(curve, t0, t1, tolerance, 10)
}

/// 自适应辛普森积分
fn adaptive_simpson<T: FloatScalar>(
    curve: &dyn Curve<T>,
    a: T,
    b: T,
    tolerance: T,
    max_depth: usize,
) -> T {
    let c = (a + b) / T::from_f32(2.0);
    let h = b - a;

    // 使用导数的长度而不是切向量的长度
    let fa = curve.derivative(a).length();
    let fb = curve.derivative(b).length();
    let fc = curve.derivative(c).length();

    let s = (h / T::from_f32(6.0)) * (fa + T::from_f32(4.0) * fc + fb);

    if max_depth == 0 {
        return s;
    }

    let left = adaptive_simpson(curve, a, c, tolerance / T::from_f32(2.0), max_depth - 1);
    let right = adaptive_simpson(curve, c, b, tolerance / T::from_f32(2.0), max_depth - 1);

    left + right
}

/// 曲线采样
///
/// 按照指定的采样数量对曲线进行均匀采样。
///
/// # 参数
///
/// - `curve`: 曲线
/// - `samples`: 采样点数量
///
/// # 返回
///
/// 采样点列表
pub fn sample_curve<T: FloatScalar>(curve: &dyn Curve<T>, samples: usize) -> Vec<XYZ<T>> {
    let (t_min, t_max) = curve.parameter_range();
    let mut result = Vec::with_capacity(samples);

    for i in 0..samples {
        let t = t_min + (t_max - t_min) * T::from_f32(i as f32) / T::from_f32((samples - 1) as f32);
        result.push(curve.evaluate(t));
    }

    result
}

/// 曲线细分
///
/// 根据曲率自适应细分曲线。
///
/// # 参数
///
/// - `curve`: 曲线
/// - `max_angle`: 最大角度变化（弧度）
/// - `min_samples`: 最小采样数
/// - `max_samples`: 最大采样数
///
/// # 返回
///
/// 细分后的点列表
pub fn adaptive_subdivide<T: FloatScalar>(
    curve: &dyn Curve<T>,
    max_angle: T,
    min_samples: usize,
    max_samples: usize,
) -> Vec<XYZ<T>> {
    let (t_min, t_max) = curve.parameter_range();
    let mut result = Vec::new();
    let mut t = t_min;

    result.push(curve.evaluate(t));

    while t < t_max && result.len() < max_samples {
        let tangent1 = curve.tangent(t);
        let dt = (t_max - t_min) / T::from_f32(min_samples as f32);
        let t_next = (t + dt).min(t_max);
        let tangent2 = curve.tangent(t_next);

        // 计算切向量夹角
        let cos_angle = tangent1.dot(tangent2);
        let angle = cos_angle.acos();

        if angle > max_angle {
            // 需要更密集的采样
            let t_mid = (t + t_next) / T::from_f32(2.0);
            result.push(curve.evaluate(t_mid));
            t = t_mid;
        } else {
            result.push(curve.evaluate(t_next));
            t = t_next;
        }
    }

    result
}
