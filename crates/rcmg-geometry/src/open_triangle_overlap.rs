//! 有限f32开三角形的严格正面积相交；只组合唯一认证方向谓词。
use crate::{PredicateError, PredicateSign, orient2d_sign};

/// 开三角形无法通过原认证谓词或非零面积准入。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenTriangleOverlapError {
    /// 原方向谓词拒绝非有限输入或动态范围。
    Predicate(PredicateError),
    /// 至少一个三角形的三个给定顶点精确共线。
    DegenerateTriangle,
}
impl core::fmt::Display for OpenTriangleOverlapError {
    fn fmt(&self, out: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Predicate(error) => write!(out, "开三角形方向无法认证: {error:?}"),
            Self::DegenerateTriangle => out.write_str("开三角形给定顶点精确共线"),
        }
    }
}
#[cfg(feature = "std")]
impl std::error::Error for OpenTriangleOverlapError {}

/// 判断两个非退化三角形的开内部是否具有严格正面积交集。
///
/// 输入为给定有限f32顶点，直接精确扩宽给原 `orient2d_sign`；不构造内部点、
/// 交点或近似面积，不需要存在可表示的f32内点。绕向任意；仅共边/点接触返回false。
/// 按两凸集的边半平面检查分离：若某边的另一个三角形没有顶点严格位于内侧，
/// 两开内部即分离；全部六边均无此分离才返回true。不是解析曲线/来源身份证书。
/// 固定最多20次认证方向查询，原谓词精确后备可分配；不提供内部可中断保证。
pub fn open_triangles_overlap_f32(
    first: [[f32; 2]; 3],
    second: [[f32; 2]; 3],
) -> Result<bool, OpenTriangleOverlapError> {
    let first = first.map(|point| point.map(f64::from));
    let second = second.map(|point| point.map(f64::from));
    let orientation = |triangle: [[f64; 2]; 3]| {
        let sign = orient2d_sign(triangle[0], triangle[1], triangle[2])
            .map_err(OpenTriangleOverlapError::Predicate)?
            .sign;
        if sign == PredicateSign::Zero {
            Err(OpenTriangleOverlapError::DegenerateTriangle)
        } else {
            Ok(sign)
        }
    };
    let first_sign = orientation(first)?;
    let second_sign = orientation(second)?;
    for (boundary, other, inside) in [(first, second, first_sign), (second, first, second_sign)] {
        for at in 0..3 {
            let mut has_strict_inside = false;
            for point in other {
                if orient2d_sign(boundary[at], boundary[(at + 1) % 3], point)
                    .map_err(OpenTriangleOverlapError::Predicate)?
                    .sign
                    == inside
                {
                    has_strict_inside = true;
                    break;
                }
            }
            if !has_strict_inside {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
#[path = "open_triangle_overlap/tests.rs"]
mod tests;
