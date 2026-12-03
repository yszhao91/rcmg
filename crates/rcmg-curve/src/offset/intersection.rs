use super::OffsetCurve;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 检测自相交
pub(super) fn detect_self_intersection<T: FloatScalar>(points: &[XYZ<T>], tolerance: T) -> bool {
    let n = points.len();

    for i in 0..n.saturating_sub(3) {
        for j in (i + 2)..n.saturating_sub(1) {
            if segments_intersect(
                points[i],
                points[i + 1],
                points[j],
                points[j + 1],
                tolerance,
            ) {
                return true;
            }
        }
    }

    false
}

/// 判断两条线段是否相交（2D）
pub(super) fn segments_intersect<T: FloatScalar>(
    p1: XYZ<T>,
    p2: XYZ<T>,
    p3: XYZ<T>,
    p4: XYZ<T>,
    tolerance: T,
) -> bool {
    let d1 = p2 - p1;
    let d2 = p4 - p3;
    let d3 = p3 - p1;

    let cross1 = d1.x * d2.y - d1.y * d2.x;

    if cross1.abs() < tolerance {
        // 平行或共线
        return false;
    }

    let t1 = (d3.x * d2.y - d3.y * d2.x) / cross1;
    let t2 = (d3.x * d1.y - d3.y * d1.x) / cross1;

    t1 > T::zero() && t1 < T::one() && t2 > T::zero() && t2 < T::one()
}

/// 处理自相交（裁剪）
///
/// 移除自相交部分，保留外部轮廓
///
/// # 参数
/// - `offset_curve`: 偏移曲线
/// - `tolerance`: 容差
///
/// # 返回
/// 处理后的曲线点集
pub fn trim_self_intersections<T: FloatScalar>(
    offset_curve: &OffsetCurve<T>,
    tolerance: T,
) -> Vec<XYZ<T>> {
    if !offset_curve.has_self_intersection {
        return offset_curve.points.clone();
    }

    let points = &offset_curve.points;
    let n = points.len();
    let mut result = Vec::new();

    let mut i = 0;
    while i < n {
        result.push(points[i]);

        // 查找下一个交点
        let mut found_intersection = false;
        for j in (i + 2)..n.saturating_sub(1) {
            if i + 1 < n
                && segments_intersect(
                    points[i],
                    points[i + 1],
                    points[j],
                    points[j + 1],
                    tolerance,
                )
            {
                // 跳过自相交部分
                i = j;
                found_intersection = true;
                break;
            }
        }

        if !found_intersection {
            i += 1;
        }
    }

    result
}
