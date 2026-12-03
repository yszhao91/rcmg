//! 原Spade遍历只提供原子边资格，不自建相交算法、空间索引或焊点规则。
//! 每次next可能遍历顶点扇区；随后try_add_constraint仍会走原内部冲突遍历/翻边。
//! 检查点计访问尝试，不声称全部比较已计费或后端原子操作可定时抢占。
use super::{PlanarConstraintWorkError, backend::Cdt, route::ConstraintExclusion};
use spade::{Intersection, LineIntersectionIterator, handles::FixedVertexHandle};

pub(super) fn constraint<E>(
    mesh: &Cdt,
    from: FixedVertexHandle,
    to: FixedVertexHandle,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Option<ConstraintExclusion>, PlanarConstraintWorkError<E>> {
    // 迭代器创建和每次推进前收费；末次空推进也算一次实际访问尝试。
    work(1).map_err(PlanarConstraintWorkError::Stopped)?;
    let mut intersections = LineIntersectionIterator::new_from_handles(mesh, from, to);
    loop {
        work(1).map_err(PlanarConstraintWorkError::Stopped)?;
        match intersections.next() {
            None => return Ok(None),
            Some(Intersection::VertexIntersection(vertex))
                if vertex.fix() != from && vertex.fix() != to =>
            {
                return Ok(Some(ConstraintExclusion::NonAtomicConstraint));
            }
            Some(Intersection::EdgeIntersection(edge)) if edge.is_constraint_edge() => {
                return Ok(Some(ConstraintExclusion::CrossingConstraint));
            }
            // 重合整边可由原来源事实处理；部分重合必含内部Vertex，由上面拒绝。
            _ => {}
        }
    }
}
