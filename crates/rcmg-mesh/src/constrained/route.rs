//! 多孔环只复用原准备、域传播和输出；资格不适用与执行失败严格分开。
use super::{backend, domains, output, *};
use alloc::vec::Vec;

/// 原多孔环不能直接当作唯一顶点、原子约束图的确定原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ConstraintExclusion {
    RepeatedPoint,
    CoordinateRange,
    NonAtomicConstraint,
    CrossingConstraint,
}

/// 未接受的来源仍由调用者完整保留；不返回部分三角或隐藏错误。
#[derive(Debug)]
pub(crate) enum ConstraintRoute<T> {
    Ready(T),
    NotApplicable(ConstraintExclusion),
}

pub(crate) fn prepare_polygon<R: Clone + Eq, E>(
    points: &[[f64; 2]],
    constraints: &[PlanarConstraint<R>],
    limits: PlanarConstraintLimits,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<ConstraintRoute<backend::Prepared<R>>, PlanarConstraintWorkError<E>> {
    backend::prepare_routed(points, constraints, limits, true, work)
}

/// 资格确认后直接消费同一个Prepared；域矛盾/容量/停止都是硬错误，不回耳切。
pub(crate) fn finish_polygon<R: Clone + Eq, E>(
    prepared: backend::Prepared<R>,
    limits: PlanarConstraintLimits,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<PlanarConstrainedTriangle<R>>, PlanarConstraintWorkError<E>> {
    let regions = domains::assign(&prepared, work)?;
    output::collect(&prepared, &regions, limits.max_triangles, work)
}
