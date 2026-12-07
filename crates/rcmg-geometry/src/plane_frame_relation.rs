//! 原f32坐标框的严格同向支撑证书；只复用既有展开式行列式，不归一化或引入容差。
mod affine;
pub use affine::{
    affine_point_on_plane_support_f32, frame_point_interval_f32, frame_point_matches_f32,
};

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_scalar::{Expansion64, expansion_determinant};

/// 严格平面框输入错误；非同面/法向反向属于有效false，不吞成输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaneFrameRelationError {
    /// 原点/轴有非有限系数。
    NonFinite,
    /// 一框的U/V精确线性相关，无法确定平面。
    Degenerate,
}

/// 两框是否严格表示同一个有向无限支撑平面。
///
/// 每框按`[原点,U轴,V轴]`借用既有`XYZ<f32>`；按输入二进制系数的精确数学值判断。
/// 允许平移、非单位/非正交基及同向重参数化；近共面但不精确共面的输入返回false。
/// 有限f32指数域保证此处最高三次行列式不溢出/下溢f64展开式，不能改成任意f64输入。
pub fn same_oriented_plane_support_f32(
    first: [XYZ<f32>; 3],
    second: [XYZ<f32>; 3],
) -> Result<bool, PlaneFrameRelationError> {
    if first
        .iter()
        .chain(&second)
        .any(|p| ![p.x, p.y, p.z].into_iter().all(f32::is_finite))
    {
        return Err(PlaneFrameRelationError::NonFinite);
    }
    let first = first.map(|p| [p.x, p.y, p.z].map(f64::from));
    let second = second.map(|p| [p.x, p.y, p.z].map(f64::from));
    let normal_signs = |frame: [[f64; 3]; 3]| -> [i8; 3] {
        [(1, 2), (2, 0), (0, 1)].map(|(i, j)| {
            det(&[
                alloc::vec![frame[1][i], frame[1][j]],
                alloc::vec![frame[2][i], frame[2][j]],
            ])
            .sign()
        })
    };
    let a = normal_signs(first);
    let b = normal_signs(second);
    if a == [0; 3] || b == [0; 3] {
        return Err(PlaneFrameRelationError::Degenerate);
    }
    // 第二框两轴都严格在第一框方向平面内，且两个原点对应精确同一平面常数。
    let determinant =
        |value: [f64; 3]| det(&[first[1].to_vec(), first[2].to_vec(), value.to_vec()]);
    if determinant(second[1]).sign() != 0
        || determinant(second[2]).sign() != 0
        || determinant(second[0]).sub(&determinant(first[0])).sign() != 0
    {
        return Ok(false);
    }
    let axis = a
        .iter()
        .position(|sign| *sign != 0)
        .expect("前面已证非退化");
    Ok(a[axis] == b[axis])
}

/// 原f32点是否严格属于原支撑Plane；不按来源容差合并相邻几何层。
/// 沿同一展开式行列式Owner与原Frame有限/非退化门，不计算舍入后的法向常数。
pub fn point_on_plane_support_f32(
    frame: [XYZ<f32>; 3],
    point: XYZ<f32>,
) -> Result<bool, PlaneFrameRelationError> {
    if ![point.x, point.y, point.z].into_iter().all(f32::is_finite) {
        return Err(PlaneFrameRelationError::NonFinite);
    }
    same_oriented_plane_support_f32(frame, frame)?;
    let [origin, u, v] = frame.map(|p| [p.x, p.y, p.z].map(f64::from));
    let point = [point.x, point.y, point.z].map(f64::from);
    Ok(det(&[u.to_vec(), v.to_vec(), point.to_vec()])
        .sub(&det(&[u.to_vec(), v.to_vec(), origin.to_vec()]))
        .sign()
        == 0)
}

fn det(rows: &[Vec<f64>]) -> Expansion64 {
    let rows = rows
        .iter()
        .map(|row| row.iter().copied().map(Expansion64::scalar).collect())
        .collect::<Vec<_>>();
    expansion_determinant(&rows)
}

#[cfg(test)]
mod tests;
