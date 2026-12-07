//! 曲线偏移模块
//!
//! 历史曲线采样偏移（不是净材料域偏移）：
//! - 2D 平面曲线偏移
//! - 3D 空间曲线偏移
//! - 变距偏移
//! - 历史自交启发式；净轮廓请使用Topo材料域运算
//! - `stroke`提供有预算/取消的f64直边笔划片，Topo负责最终并集与闭合材料偏移

use crate::operations::Curve;
use rcmg_core::{FloatScalar, XYZ};

use alloc::vec::Vec;

/// 偏移曲线结果
#[derive(Debug, Clone)]
pub struct OffsetCurve<T: FloatScalar> {
    /// 偏移后的点集
    pub points: Vec<XYZ<T>>,
    /// 对应的参数值
    pub parameters: Vec<T>,
    /// 是否存在自相交
    pub has_self_intersection: bool,
}

/// 历史2D采样偏移；不构造连接/端帽，不消解材料自交。
///
/// 使用自适应采样 + 自相交检测
///
/// # 参数
/// - `curve`: 原始曲线
/// - `distance`: 沿`plane_normal × tangent`的有向距离（m），不表示统一向外
/// - `plane_normal`: 平面法向量（用于确定偏移方向）
/// - `tolerance`: 容差
///
/// # 返回
/// 偏移曲线
pub fn offset_curve_2d<T: FloatScalar>(
    curve: &dyn Curve<T>,
    distance: T,
    plane_normal: XYZ<T>,
    tolerance: T,
) -> OffsetCurve<T> {
    let (_t_min, _t_max) = curve.parameter_range();

    // 自适应采样
    let samples = adaptive_sample_for_offset(curve, distance, tolerance);

    let mut points = Vec::with_capacity(samples.len());
    let mut parameters = Vec::with_capacity(samples.len());

    for &t in &samples {
        let point = curve.evaluate(t);
        let tangent = curve.tangent(t);

        // 计算偏移方向（法向量）
        let offset_dir = plane_normal.cross(tangent).normalize();

        // 偏移点
        let offset_point = point + offset_dir * distance;
        points.push(offset_point);
        parameters.push(t);
    }

    // 检测自相交
    let has_self_intersection = detect_self_intersection(&points, tolerance);

    OffsetCurve {
        points,
        parameters,
        has_self_intersection,
    }
}

/// 3D 空间曲线偏移
///
/// 使用固定参考向量投影到切线正交平面；不是Frenet标架，也不做曲面相交裁剪。
///
/// # 参数
/// - `curve`: 原始曲线
/// - `distance`: 偏移距离
/// - `reference_vector`: 参考向量（用于确定偏移方向）
/// - `tolerance`: 容差
///
/// # 返回
/// 偏移曲线
pub fn offset_curve_3d<T: FloatScalar>(
    curve: &dyn Curve<T>,
    distance: T,
    reference_vector: XYZ<T>,
    tolerance: T,
) -> OffsetCurve<T> {
    let samples = adaptive_sample_for_offset(curve, distance, tolerance);

    let mut points = Vec::with_capacity(samples.len());
    let mut parameters = Vec::with_capacity(samples.len());

    for &t in &samples {
        let point = curve.evaluate(t);
        let tangent = curve.tangent(t);

        // 计算主法向量（使用参考向量）
        let binormal = tangent.cross(reference_vector).normalize();
        let normal = binormal.cross(tangent).normalize();

        // 偏移点
        let offset_point = point + normal * distance;
        points.push(offset_point);
        parameters.push(t);
    }

    let has_self_intersection = detect_self_intersection(&points, tolerance);

    OffsetCurve {
        points,
        parameters,
        has_self_intersection,
    }
}

/// 变距偏移
///
/// 偏移距离随参数变化
///
/// # 参数
/// - `curve`: 原始曲线
/// - `distance_func`: 偏移距离函数 f(t) -> distance
/// - `plane_normal`: 平面法向量
/// - `tolerance`: 容差
///
/// # 返回
/// 偏移曲线
pub fn offset_curve_variable<T: FloatScalar, F>(
    curve: &dyn Curve<T>,
    distance_func: F,
    plane_normal: XYZ<T>,
    tolerance: T,
) -> OffsetCurve<T>
where
    F: Fn(T) -> T,
{
    let samples = adaptive_sample_for_offset(curve, T::from_f32(1.0), tolerance);

    let mut points = Vec::with_capacity(samples.len());
    let mut parameters = Vec::with_capacity(samples.len());

    for &t in &samples {
        let point = curve.evaluate(t);
        let tangent = curve.tangent(t);
        let distance = distance_func(t);

        let offset_dir = plane_normal.cross(tangent).normalize();
        let offset_point = point + offset_dir * distance;

        points.push(offset_point);
        parameters.push(t);
    }

    let has_self_intersection = detect_self_intersection(&points, tolerance);

    OffsetCurve {
        points,
        parameters,
        has_self_intersection,
    }
}

mod fillet;
pub mod stroke;
mod intersection;
mod sampling;
#[cfg(test)]
mod tests;
pub use fillet::{fillet_offset, fillet_offset_checked};
use intersection::detect_self_intersection;
pub use intersection::trim_self_intersections;
use sampling::adaptive_sample_for_offset;
