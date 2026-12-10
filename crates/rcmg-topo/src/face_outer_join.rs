//! 两个原外环沿唯一共享边拼接；只做拓扑，不猜坐标焊接、共面或几何重参数化。
use crate::{BRepTopology, EdgeId, FaceId, OrientedEdge};
use alloc::vec::Vec;
use core::fmt;
mod cycles;
pub(crate) use cycles::join_cycles;
mod edge_uses;
mod selected;
pub use edge_uses::join_brep_outer_edge_uses;
pub use selected::{BRepBoundaryOccurrence, splice_brep_selected_face_boundaries};

/// 外环单分隔边拼接的有限错误；未修改输入，不返回部分环。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OuterBoundaryJoinError {
    /// 原Face/Loop/Edge/Vertex关联越界或环非外环。
    InvalidTopology,
    /// 两输入外环的关联数量超过明确预算。
    Budget,
    /// 不是唯一共享边，或共享边方向并非相反。
    UnsupportedSeparator,
    /// 拼接结果开口、重复边或重复顶点，不能作为单一简单外环。
    NonSimpleBoundary,
}
impl fmt::Display for OuterBoundaryJoinError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "外环共享边拼接被拒绝: {self:?}")
    }
}

/// 拼接两个原面外环，移除唯一共同边，保留其余边的原ID及循环方向。
///
/// 调用者须另证同壳、同向共面、面内域及pcurve；本函数不授予面合并的几何资格。
/// 只接受单共享边和单一简单合并外环；孔环不参与拼接，由原所有权适配保留。
pub fn join_brep_face_outer_boundaries(
    topology: &BRepTopology,
    first: FaceId,
    second: FaceId,
    separator: EdgeId,
    max_occurrences: usize,
) -> Result<Vec<OrientedEdge>, OuterBoundaryJoinError> {
    use OuterBoundaryJoinError as Error;
    if first == second {
        return Err(Error::UnsupportedSeparator);
    }
    let a = topology.faces.get(first.0).ok_or(Error::InvalidTopology)?;
    let b = topology.faces.get(second.0).ok_or(Error::InvalidTopology)?;
    if a.outer_loop == b.outer_loop {
        return Err(Error::InvalidTopology);
    }
    let a = topology
        .loops
        .get(a.outer_loop.0)
        .ok_or(Error::InvalidTopology)?;
    let b = topology
        .loops
        .get(b.outer_loop.0)
        .ok_or(Error::InvalidTopology)?;
    if !a.is_outer || !b.is_outer {
        return Err(Error::InvalidTopology);
    }
    join_brep_outer_edge_uses(topology, &a.edges, &b.edges, separator, max_occurrences)
}

#[cfg(test)]
mod tests;
