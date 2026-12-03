//! 三角形分割算法
//!
//! 用于将跨越平面的三角形分割成多个子三角形

extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::bsp_tree::{BspPlane, PointClassification, Triangle};
use crate::PlaneBspBuildError;

/// 分割结果
#[derive(Debug, Clone)]
pub struct SplitResult {
    /// 前侧三角形
    pub front: Vec<Triangle>,
    /// 后侧三角形
    pub back: Vec<Triangle>,
}

/// 线段与平面的交点
fn intersect_segment_plane(
    p0: XYZ<f32>,
    p1: XYZ<f32>,
    plane: &BspPlane,
) -> Result<Option<XYZ<f32>>, PlaneBspBuildError> {
    let d0 = plane.distance_to_point(p0)?;
    let d1 = plane.distance_to_point(p1)?;

    // 如果 p0 在平面上，返回 p0
    if d0 == 0.0 {
        return Ok(Some(p0));
    }

    // 如果 p1 在平面上，返回 p1
    if d1 == 0.0 {
        return Ok(Some(p1));
    }

    // 如果两点在同侧，没有交点
    if d0.is_sign_positive() == d1.is_sign_positive() {
        return Ok(None);
    }

    // 计算交点参数 t
    let t = d0 / (d0 - d1);

    // 复用公共向量插值；扩大中间精度，避免有限 f32 端点差值先溢出。
    let wide = |p: XYZ<f32>| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z));
    let point = wide(p0).lerp(wide(p1), t);
    let point = XYZ::new(point.x as f32, point.y as f32, point.z as f32);
    if !t.is_finite() || ![point.x, point.y, point.z].into_iter().all(f32::is_finite) {
        return Err(PlaneBspBuildError::NumericalFailure);
    }
    Ok(Some(point))
}

/// 分割三角形
///
/// 将跨越平面的三角形分割成前侧和后侧的子三角形。
///
/// 输入为有限三角形、有效平面及非负容差，长度与容差使用同一空间单位。
/// 保持原边界绕序；容差带中的顶点由两侧共享，全共面三角形只归前侧。
/// 未跨越两侧时原样返回，不因触碰边界制造重复或零面积片。
pub fn split_triangle(
    triangle: &Triangle,
    plane: &BspPlane,
    tolerance: f64,
) -> Result<SplitResult, PlaneBspBuildError> {
    if triangle.plane()?.is_none() {
        return Err(PlaneBspBuildError::InvalidPrimitive);
    }
    let classes = [
        plane.classify_point(triangle.vertices[0], tolerance)?,
        plane.classify_point(triangle.vertices[1], tolerance)?,
        plane.classify_point(triangle.vertices[2], tolerance)?,
    ];
    if !classes.contains(&PointClassification::Back) {
        return Ok(SplitResult {
            front: alloc::vec![*triangle],
            back: Vec::new(),
        });
    }
    if !classes.contains(&PointClassification::Front) {
        return Ok(SplitResult {
            front: Vec::new(),
            back: alloc::vec![*triangle],
        });
    }

    // 顺着原有向边建立两个凸环。不能先筛顶点再拼交点，否则会翻面或跨接对角线。
    let mut front = Vec::with_capacity(4);
    let mut back = Vec::with_capacity(4);
    for index in 0..3 {
        let next = (index + 1) % 3;
        let point = triangle.vertices[index];
        if classes[index] != PointClassification::Back {
            front.push(point);
        }
        if classes[index] != PointClassification::Front {
            back.push(point);
        }
        let crosses = matches!(
            (classes[index], classes[next]),
            (PointClassification::Front, PointClassification::Back)
                | (PointClassification::Back, PointClassification::Front)
        );
        // 严格异侧才插入一次交点；on-plane 顶点已由上面的原顶点路径共享。
        if crosses {
            let point = intersect_segment_plane(point, triangle.vertices[next], plane)?
                .ok_or(PlaneBspBuildError::NumericalFailure)?;
            // 原作者存储仍为f32；发布后的交点也必须满足同一切平面长度容差。
            if plane.distance_to_point(point)?.abs() > tolerance {
                return Err(PlaneBspBuildError::NumericalFailure);
            }
            front.push(point);
            back.push(point);
        }
    }
    let result = SplitResult {
        front: triangulate(&front),
        back: triangulate(&back),
    };
    // 窄化交点若使合法片塌缩，必须拒绝本次切分，不能悄悄删片或发布破洞。
    for fragment in result.front.iter().chain(&result.back) {
        if fragment.plane()?.is_none() {
            return Err(PlaneBspBuildError::NumericalFailure);
        }
    }
    Ok(result)
}

/// 凸裁剪环沿原绕序扇形三角化；最多四个点，不另建拓扑作者或翻面补丁。
fn triangulate(polygon: &[XYZ<f32>]) -> Vec<Triangle> {
    (1..polygon.len().saturating_sub(1))
        .map(|index| Triangle::new(polygon[0], polygon[index], polygon[index + 1]))
        .collect()
}

#[cfg(test)]
mod tests;
