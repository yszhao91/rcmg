//! 游戏射线到公共环面求交核的适配。

use crate::{Ray, Vec3};

/// 射线-圆环（Torus）相交测试
///
/// # 参数
///
/// - `ray`: 射线
/// - `torus_center`: 圆环中心
/// - `torus_axis`: 圆环轴向（有限非零向量，无须预先归一化）
/// - `major_radius`: 主半径（从中心到管道中心的距离）
/// - `minor_radius`: 次半径（管道半径）
///
/// - `options`: 参数、空间残差及运算预算，默认值由调用方显式传入。
///
/// 返回最近正向管壁交点；`Ok(None)`仅表示成功确认未命中。
/// 非法输入、预算不足和输出不可表示均返回错误，不 panic 或伪报未命中。
/// 此入口现返回 `Result<Option<f32>, _>`；`try_`名称只是同一实现的别名。
/// 复用 Geometry 的完整环面根集合，仅施加游戏射线的最近正参数规则。
/// `t` 保持原 direction 的参数单位，输入坐标和半径单位必须一致。
pub fn ray_torus_intersection(
    ray: &Ray,
    torus_center: Vec3,
    torus_axis: Vec3,
    major_radius: f32,
    minor_radius: f32,
    options: rcmg_geometry::ray_torus::TorusIntersectionOptions,
) -> Result<Option<f32>, rcmg_geometry::ray_torus::TorusIntersectionError> {
    let roots = rcmg_geometry::ray_torus::torus_line_intersections(
        ray,
        torus_center,
        torus_axis,
        major_radius,
        minor_radius,
        options,
    )?;
    Ok(roots.into_iter().find(|parameter| *parameter > 0.0))
}
