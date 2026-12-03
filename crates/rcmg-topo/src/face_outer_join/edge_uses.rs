//! 原Face外环拼接的唯一有向EdgeUse序列正文；不构造假Face或按坐标猜后继。
use super::OuterBoundaryJoinError;
use crate::{BRepTopology, EdgeId, EdgeOrientation, OrientedEdge, VertexId};
use alloc::{collections::BTreeSet, vec::Vec};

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
    let count = first.len().checked_add(second.len()).ok_or(Error::Budget)?;
    if count > max_occurrences {
        return Err(Error::Budget);
    }
    let positions = |ring: &[OrientedEdge]| {
        ring.iter()
            .enumerate()
            .filter(|(_, e)| e.edge_id == separator)
            .map(|(i, _)| i)
            .collect::<Vec<_>>()
    };
    let (at, bt) = (positions(first), positions(second));
    let ([at], [bt]) = (at.as_slice(), bt.as_slice()) else {
        return Err(Error::UnsupportedSeparator);
    };
    if first[*at].orientation == second[*bt].orientation {
        return Err(Error::UnsupportedSeparator);
    }
    let common = first.iter().map(|e| e.edge_id).collect::<BTreeSet<_>>();
    if second
        .iter()
        .filter(|e| common.contains(&e.edge_id))
        .count()
        != 1
    {
        return Err(Error::UnsupportedSeparator);
    }
    let mut joined = Vec::with_capacity(count - 2);
    for (ring, at) in [(first, *at), (second, *bt)] {
        joined.extend(
            ring.iter()
                .cycle()
                .skip(at + 1)
                .take(ring.len() - 1)
                .copied(),
        );
    }
    if joined.len() < 3 {
        return Err(Error::NonSimpleBoundary);
    }
    let endpoints = |oriented: &OrientedEdge| -> Result<(VertexId, VertexId), Error> {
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
    let mut seen_edges = BTreeSet::new();
    let mut seen_vertices = BTreeSet::new();
    // 拼接后的闭环不能掩盖原分隔边本身的越界或错误端点。
    for (ring, at) in [(first, *at), (second, *bt)] {
        let (start, end) = endpoints(&ring[at])?;
        let (_, previous_end) = endpoints(&ring[(at + ring.len() - 1) % ring.len()])?;
        let (next_start, _) = endpoints(&ring[(at + 1) % ring.len()])?;
        if previous_end != start || end != next_start {
            return Err(Error::NonSimpleBoundary);
        }
    }
    for i in 0..joined.len() {
        let (start, end) = endpoints(&joined[i])?;
        let (next, _) = endpoints(&joined[(i + 1) % joined.len()])?;
        if end != next || !seen_edges.insert(joined[i].edge_id) || !seen_vertices.insert(start) {
            return Err(Error::NonSimpleBoundary);
        }
    }
    Ok(joined)
}
