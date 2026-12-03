//! 单一装配：严格输入→原子约束后端→域传播→带来源输出。
use super::*;
use alloc::vec::Vec;
use core::convert::Infallible;

/// 三角化已原子化PSLG；不求交、不近点焊接、不修改输入或生成作者点。
pub fn triangulate_planar_constraints<R: Clone + Eq>(
    points: &[[f64; 2]],
    constraints: &[PlanarConstraint<R>],
    limits: PlanarConstraintLimits,
) -> Result<Vec<PlanarConstrainedTriangle<R>>, PlanarConstraintError> {
    match triangulate_planar_constraints_with_work(points, constraints, limits, &mut |_| {
        Ok::<(), Infallible>(())
    }) {
        Ok(output) => Ok(output),
        Err(PlanarConstraintWorkError::Geometry(error)) => Err(error),
        Err(PlanarConstraintWorkError::Stopped(error)) => match error {},
    }
}

/// 每点/约束/图边/输出借原work检查；单次Spade原子操作内部不另建取消运行时。
pub fn triangulate_planar_constraints_with_work<R: Clone + Eq, E>(
    points: &[[f64; 2]],
    constraints: &[PlanarConstraint<R>],
    limits: PlanarConstraintLimits,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<PlanarConstrainedTriangle<R>>, PlanarConstraintWorkError<E>> {
    let prepared = backend::prepare(points, constraints, limits, work)?;
    let regions = domains::assign(&prepared, work)?;
    output::collect(&prepared, &regions, limits.max_triangles, work)
}
