//! 双向装配只复用同一追踪驱动，不另设求解器。
use super::trace::{refine_seed, walk};
use super::{
    IntersectionError as Error, Surface, SurfaceBranch, SurfaceIntersectionSeed, numeric as n,
};
use rcmg_core::FloatScalar;

/// 从同一种子沿两个方向追踪，保留边界、预算和中途失败的独立状态。
/// 周期缝作为参数边界，闭合空间曲线不自动视作周期拓扑证明。
pub fn trace_surface_branch<T: FloatScalar>(
    a: &dyn Surface<T>,
    b: &dyn Surface<T>,
    seed: SurfaceIntersectionSeed<T>,
    tolerance: T,
    step_length: T,
    points_per_direction: usize,
) -> Result<SurfaceBranch<T>, Error> {
    n::tolerance(step_length, points_per_direction)?;
    let x = refine_seed(a, b, seed, tolerance)?;
    from_refined(a, b, x, tolerance, step_length, points_per_direction)
}
pub(super) fn from_refined<T: FloatScalar>(
    a: &dyn Surface<T>,
    b: &dyn Surface<T>,
    x: [T; 4],
    tolerance: T,
    step: T,
    max_points: usize,
) -> Result<SurfaceBranch<T>, Error> {
    let reverse = walk(a, b, x, tolerance, step, max_points, T::zero() - T::one())?;
    let forward = walk(a, b, x, tolerance, step, max_points, T::one())?;
    let mut data = reverse.intersection;
    data.points.reverse();
    data.params1.reverse();
    data.params2.reverse();
    let additional = forward.intersection.points.len().saturating_sub(1);
    data.points
        .try_reserve(additional)
        .map_err(|_| Error::Allocation)?;
    data.params1
        .try_reserve(additional)
        .map_err(|_| Error::Allocation)?;
    data.params2
        .try_reserve(additional)
        .map_err(|_| Error::Allocation)?;
    data.points
        .extend(forward.intersection.points.into_iter().skip(1));
    data.params1
        .extend(forward.intersection.params1.into_iter().skip(1));
    data.params2
        .extend(forward.intersection.params2.into_iter().skip(1));
    Ok(SurfaceBranch {
        intersection: data,
        start: reverse.termination,
        end: forward.termination,
    })
}
