//! Algo只投影闭包与有限参数域；共同搜索/校正/有序追踪唯一归Surface。
use super::intersection::IntersectionCurve;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};
use rcmg_surface::intersection::{
    FunctionSurface, IntersectionError, SurfaceSearchOptions, SurfaceSearchReport,
    discover_surface_intersections,
};

/// 找到的正则局部交线，不是全局布尔求交的完备证明。
#[derive(Debug, Clone)]
pub struct SurfaceSurfaceIntersection<T: FloatScalar> {
    /// 有序交线片段；可能因周期缝、点预算或局部失败而不完整。
    pub curves: Vec<IntersectionCurve<T>>,
    /// 预留孤立交点；当前正则追踪不会伪造相切孤立点。
    pub points: Vec<XYZ<T>>,
}
/// 兼容候选入口：空搜索返回未认证错误，不代表无交；只返回有序已验局部段。
/// 完整诊断、相切/重合欠秩及预算状态请使用 intersect_surfaces_checked。
pub fn intersect_surfaces<T, F1, F2>(
    a: F1,
    domain1: (T, T, T, T),
    b: F2,
    domain2: (T, T, T, T),
    resolution: usize,
    tolerance: T,
) -> Result<SurfaceSurfaceIntersection<T>, &'static str>
where
    T: FloatScalar + Into<f64>,
    F1: Fn(T, T) -> XYZ<T>,
    F2: Fn(T, T) -> XYZ<T>,
{
    if resolution < 2 {
        return Err("分辨率必须至少为 2");
    }
    let mut options = SurfaceSearchOptions::new(tolerance);
    options.resolution = resolution;
    let report =
        intersect_surfaces_checked(a, domain1, b, domain2, options).map_err(
            |error| match error {
                IntersectionError::InvalidInput => "求交参数域、容差或预算无效",
                IntersectionError::BudgetExceeded => "曲面求交请求超过显式预算",
                IntersectionError::Allocation => "曲面求交输出存储分配失败",
                IntersectionError::NonFinite => "曲面求值或数值结果非有限",
                IntersectionError::OutsideDomain => "曲面求交参数超出原生域",
                IntersectionError::SingularJacobian => "相切、重合或退化曲面未获正则交线认证",
                IntersectionError::NoConvergence => "曲面局部求交未收敛",
            },
        )?;
    let curves: Vec<_> = report
        .branches
        .into_iter()
        .map(|branch| branch.intersection.points)
        .filter(|points| points.len() >= 2)
        .map(IntersectionCurve::Polyline)
        .collect();
    if curves.is_empty() {
        return Err("有限种子搜索未发现正则交线；未证明无交，请检查checked报告");
    }
    Ok(SurfaceSurfaceIntersection {
        curves,
        points: Vec::new(),
    })
}
/// 对有限域闭包执行公共求交，保留部分段、欠秩和所有预算终止状态。
pub fn intersect_surfaces_checked<T, F1, F2>(
    a: F1,
    domain1: (T, T, T, T),
    b: F2,
    domain2: (T, T, T, T),
    options: SurfaceSearchOptions<T>,
) -> Result<SurfaceSearchReport<T>, IntersectionError>
where
    T: FloatScalar + Into<f64>,
    F1: Fn(T, T) -> XYZ<T>,
    F2: Fn(T, T) -> XYZ<T>,
{
    let a = FunctionSurface::new(a, domain1)?;
    let b = FunctionSurface::new(b, domain2)?;
    discover_surface_intersections(&a, &b, options)
}
#[cfg(test)]
mod tests;
