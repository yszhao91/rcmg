//! 倒角和圆角算法
//!
//! 提供边和顶点的倒角、圆角操作：
//! - 边倒角（Chamfer）
//! - 边圆角（Fillet）

#![allow(clippy::assign_op_pattern)]
//! - 顶点倒角
//! - 可变半径圆角

extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 圆角类型
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum FilletType {
    /// 恒定半径圆角
    Constant,
    /// 可变半径圆角
    Variable,
    /// 弦高圆角
    ChordHeight,
}

/// 圆角参数
#[derive(Debug, Clone)]
pub struct FilletParams<T: FloatScalar> {
    /// 圆角半径
    pub radius: T,
    /// 圆角类型
    pub fillet_type: FilletType,
    /// 细分段数
    pub segments: usize,
}

impl<T: FloatScalar> FilletParams<T> {
    /// 创建恒定半径圆角参数
    pub fn constant(radius: T, segments: usize) -> Self {
        Self {
            radius,
            fillet_type: FilletType::Constant,
            segments,
        }
    }

    /// 创建可变半径圆角参数
    pub fn variable(radius: T, segments: usize) -> Self {
        Self {
            radius,
            fillet_type: FilletType::Variable,
            segments,
        }
    }
}

/// 边圆角
///
/// 在两条边的交点处创建圆角过渡。非法输入返回空点集；
/// 需要区分无效半径、超界与采样预算的调用者应使用 rcmg_curve::fillet。
pub fn fillet_edge<T: FloatScalar>(
    p0: XYZ<T>,
    p1: XYZ<T>,
    p2: XYZ<T>,
    params: &FilletParams<T>,
) -> Vec<XYZ<T>> {
    // 历史离散入口保留零半径退化点；需要失败原因使用 curve::fillet 公共核。
    if params.radius == T::zero() {
        return alloc::vec![p1];
    }
    match rcmg_curve::fillet::constant_fillet(p0, p1, p2, params.radius) {
        Ok(Some(fillet)) => fillet.sample(params.segments).unwrap_or_default(),
        Ok(None) => alloc::vec![p1],
        Err(_) => Vec::new(),
    }
}

/// 边倒角
///
/// 在两条边的交点处创建倒角（直线过渡）
pub fn chamfer_edge<T: FloatScalar>(
    p0: XYZ<T>,
    p1: XYZ<T>,
    p2: XYZ<T>,
    distance: T,
) -> Vec<XYZ<T>> {
    let mut result = Vec::new();

    // 计算两条边的方向向量
    let dir1 = (p1 - p0).normalize();
    let dir2 = (p2 - p1).normalize();

    // 倒角的起点和终点
    let start = p1 - dir1 * distance;
    let end = p1 + dir2 * distance;

    result.push(start);
    result.push(end);

    result
}

/// 非对称倒角
///
/// 在两条边的交点处创建非对称倒角
pub fn asymmetric_chamfer<T: FloatScalar>(
    p0: XYZ<T>,
    p1: XYZ<T>,
    p2: XYZ<T>,
    distance1: T,
    distance2: T,
) -> Vec<XYZ<T>> {
    let mut result = Vec::new();

    let dir1 = (p1 - p0).normalize();
    let dir2 = (p2 - p1).normalize();

    let start = p1 - dir1 * distance1;
    let end = p1 + dir2 * distance2;

    result.push(start);
    result.push(end);

    result
}

/// 顶点圆角
///
/// 对多条边汇聚的顶点进行圆角处理
pub fn fillet_vertex<T: FloatScalar>(
    center: XYZ<T>,
    edges: &[XYZ<T>],
    params: &FilletParams<T>,
) -> Vec<Vec<XYZ<T>>> {
    let mut result = Vec::new();

    for i in 0..edges.len() {
        let next_i = (i + 1) % edges.len();

        let p0 = edges[i];
        let p2 = edges[next_i];

        let fillet_points = fillet_edge(p0, center, p2, params);
        result.push(fillet_points);
    }

    result
}

/// 可变半径圆角
///
/// 等半径时返回完整恒半径圆弧。
/// 不等半径仍为历史半径族中点采样，不保证相邻边切向或指定曲率律；
/// 不能把该分支当作生产级变半径实体圆角。
pub fn variable_radius_fillet<T: FloatScalar>(
    p0: XYZ<T>,
    p1: XYZ<T>,
    p2: XYZ<T>,
    start_radius: T,
    end_radius: T,
    segments: usize,
) -> Vec<XYZ<T>> {
    // 零段的历史入口只返回拐角，避免 0/0；不代表完成了一段圆角。
    if segments == 0 {
        return alloc::vec![p1];
    }
    if start_radius == end_radius {
        return fillet_edge(p0, p1, p2, &FilletParams::constant(start_radius, segments));
    }
    let mut result = Vec::new();

    for i in 0..=segments {
        let t = T::from_f32(i as f32) / T::from_f32(segments as f32);

        // 插值半径
        let radius = start_radius * (T::one() - t) + end_radius * t;

        // 创建当前半径的圆角参数
        let params = FilletParams::constant(radius, 4);

        // 计算圆角点（简化：只取中点）
        let fillet_points = fillet_edge(p0, p1, p2, &params);
        if !fillet_points.is_empty() {
            result.push(fillet_points[fillet_points.len() / 2]);
        }
    }

    result
}

/// 圆角混合
///
/// 在多个圆角之间创建平滑过渡
pub fn blend_fillets<T: FloatScalar>(fillets: &[Vec<XYZ<T>>], _blend_factor: T) -> Vec<XYZ<T>> {
    let mut result = Vec::new();

    if fillets.is_empty() {
        return result;
    }

    // 找到最短的圆角长度
    let min_len = fillets.iter().map(|f| f.len()).min().unwrap_or(0);

    for i in 0..min_len {
        let mut blended = XYZ::new(T::zero(), T::zero(), T::zero());
        let count = T::from_f32(fillets.len() as f32);

        for fillet in fillets {
            if i < fillet.len() {
                blended = blended + fillet[i];
            }
        }

        blended = blended * (T::one() / count);
        result.push(blended);
    }

    result
}

/// 自适应圆角
///
/// 根据曲率自动调整圆角半径
pub fn adaptive_fillet<T: FloatScalar>(
    p0: XYZ<T>,
    p1: XYZ<T>,
    p2: XYZ<T>,
    base_radius: T,
    curvature_factor: T,
    segments: usize,
) -> Vec<XYZ<T>> {
    // 计算曲率
    let dir1 = (p1 - p0).normalize();
    let dir2 = (p2 - p1).normalize();
    let curvature = (dir2 - dir1).length();

    // 根据曲率调整半径
    let adjusted_radius = base_radius * (T::one() + curvature * curvature_factor);

    let params = FilletParams::constant(adjusted_radius, segments);
    fillet_edge(p0, p1, p2, &params)
}

#[cfg(test)]
mod tests;
