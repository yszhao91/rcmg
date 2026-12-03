//! 给定有限f32的三维无限直线同支撑关系；仅组合原认证方向谓词，不猜容差共线。
use crate::{PredicateError, PredicateSign, orient2d_sign};
use rcmg_core::XYZ;

/// 声明Line支撑关系无法认证的输入原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineSupportRelationError {
    /// 原端点至少一个坐标非有限。
    NonFinite,
    /// 至少一条Line两个端点完全相同。
    DegenerateLine,
    /// 原公共方向谓词拒绝，不把未知改为相同或不同。
    Predicate(PredicateError),
}

/// 判断两条原三维Line是否恰处于同一无限支撑线上，不比较参数化或trim。
///
/// 每个second端点的三个二维坐标投影均对first方向精确共线才为true；
/// 这等价于三维叉积的三个分量皆零，但本函数不复制行列式/展开式实现。
/// f32只精确扩宽给原orient2d_sign，最多6次原谓词；不估计角度、距离或身份。
pub fn same_line_support_f32(
    first: [XYZ<f32>; 2],
    second: [XYZ<f32>; 2],
) -> Result<bool, LineSupportRelationError> {
    let first = first.map(|p| [p.x, p.y, p.z]);
    let second = second.map(|p| [p.x, p.y, p.z]);
    if first
        .iter()
        .chain(&second)
        .flatten()
        .any(|v| !v.is_finite())
    {
        return Err(LineSupportRelationError::NonFinite);
    }
    if first[0] == first[1] || second[0] == second[1] {
        return Err(LineSupportRelationError::DegenerateLine);
    }
    for point in second {
        for axes in [[0, 1], [0, 2], [1, 2]] {
            let project = |p: [f32; 3]| axes.map(|a| f64::from(p[a]));
            if orient2d_sign(project(first[0]), project(first[1]), project(point))
                .map_err(LineSupportRelationError::Predicate)?
                .sign
                != PredicateSign::Zero
            {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

#[cfg(test)]
mod tests;
