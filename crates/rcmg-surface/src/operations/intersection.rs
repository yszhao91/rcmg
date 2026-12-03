//! NURBS求交仅作原生域/错误适配，共同搜索与追踪在intersection Owner。
use crate::{
    NurbsSurface,
    intersection::{
        IntersectionError, NurbsIntersectionSurface, SurfaceSearchOptions, SurfaceSearchReport,
        discover_surface_intersections,
    },
};
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 返回已找到的有序局部交线；**空结果绝不证明两面无交，也不保证找全分支**。
/// 需要欠秩、未收敛、预算及部分追踪状态时使用 intersect_surfaces_checked。
///
/// # Panics
/// 无效作者数据、非法容差或不可表示的数值结果会明确失败，不静默转成空集。
pub fn intersect_surfaces(
    a: &NurbsSurface,
    b: &NurbsSurface,
    tolerance: f32,
) -> Vec<Vec<XYZ<f32>>> {
    intersect_surfaces_checked(a, b, SurfaceSearchOptions::new(tolerance))
        .expect("NURBS求交失败；请使用intersect_surfaces_checked处理明确错误")
        .branches
        .into_iter()
        .map(|branch| branch.intersection.points)
        .filter(|points| points.len() >= 2)
        .collect()
}
/// 带显式预算与失败分类的有限NURBS交线发现，不具备全局完备性证明。
pub fn intersect_surfaces_checked(
    a: &NurbsSurface,
    b: &NurbsSurface,
    options: SurfaceSearchOptions<f32>,
) -> Result<SurfaceSearchReport<f32>, IntersectionError> {
    let a = NurbsIntersectionSurface::new(a)?;
    let b = NurbsIntersectionSurface::new(b)?;
    discover_surface_intersections(&a, &b, options)
}
