//! 原Face外环拼接的唯一有向EdgeUse序列正文；不构造假Face或按坐标猜后继。
use super::OuterBoundaryJoinError;
use crate::{BRepTopology, EdgeId, EdgeOrientation, OrientedEdge, VertexId};
use alloc::vec::Vec;

/// 两个真实EdgeUse外环沿唯一分隔边拼接；保留其余原ID/循环方向。
/// 调用者另证面域、同向共面、owner及pcurve。来源可以是原Face或同图已映射的真实边界。
/// 空环、开口、重复端口/边、非唯一或同向分隔明确拒绝，不返回部分结果。
pub fn join_brep_outer_edge_uses(
    topology: &BRepTopology,
    first: &[OrientedEdge],
    second: &[OrientedEdge],
    separator: EdgeId,
    max_occurrences: usize,
) -> Result<Vec<OrientedEdge>, OuterBoundaryJoinError> {
    use OuterBoundaryJoinError as Error;
    let endpoints = |oriented: OrientedEdge| -> Result<(VertexId, VertexId), Error> {
        let edge = topology
            .edges
            .get(oriented.edge_id.0)
            .ok_or(Error::InvalidTopology)?;
        if topology.vertices.get(edge.start_vertex.0).is_none()
            || topology.vertices.get(edge.end_vertex.0).is_none()
        {
            return Err(Error::InvalidTopology);
        }
        Ok(if oriented.orientation == EdgeOrientation::Forward {
            (edge.start_vertex, edge.end_vertex)
        } else {
            (edge.end_vertex, edge.start_vertex)
        })
    };
    super::join_cycles(
        first,
        second,
        separator,
        max_occurrences,
        |edge| edge.edge_id,
        |edge| edge.orientation == EdgeOrientation::Forward,
        endpoints,
    )
}
