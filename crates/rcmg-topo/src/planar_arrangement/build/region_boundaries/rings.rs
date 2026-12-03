//! 原认证弱行走的有序栈分环；共点拆suffix，真桥抵消后的跳跃暂停/恢复原前缀。
use super::{PlanarArrangement, PlanarRegionBoundaryError as Error};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
#[derive(Default)]
struct Path {
    edges: Vec<usize>,
    nodes: Vec<usize>,
    positions: BTreeMap<usize, usize>,
}
impl Path {
    fn start(node: usize) -> Self {
        Self {
            nodes: alloc::vec![node],
            positions: BTreeMap::from([(node, 0)]),
            ..Self::default()
        }
    }
}
/// 先核原cycle的完整拓扑顺序；净向量只能是保序子序列，不能按同origin猜后继。
fn certify_walk<I>(
    graph: &PlanarArrangement<I>,
    boundary: &[usize],
    walk: &[usize],
) -> Result<(), Error> {
    let first = *walk.first().ok_or(Error::Uncertified)?;
    let cycle = graph
        .half_edges
        .get(first)
        .and_then(|e| e.cycle)
        .ok_or(Error::Uncertified)?;
    if graph
        .cycles
        .get(cycle)
        .is_none_or(|c| c.half_edge_ids.as_slice() != walk)
    {
        return Err(Error::Uncertified);
    }
    let mut seen = BTreeSet::new();
    let mut net_at = 0;
    for (i, &at) in walk.iter().enumerate() {
        let edge = graph.half_edges.get(at).ok_or(Error::Uncertified)?;
        let next_at = walk[(i + 1) % walk.len()];
        let next = graph.half_edges.get(next_at).ok_or(Error::Uncertified)?;
        if !seen.insert(at)
            || edge.cycle != Some(cycle)
            || edge.origin >= graph.nodes.len()
            || edge.target >= graph.nodes.len()
            || edge.next != Some(next_at)
            || next.previous != Some(at)
            || edge.target != next.origin
        {
            return Err(Error::Uncertified);
        }
        if boundary.get(net_at) == Some(&at) {
            net_at += 1;
        }
    }
    if net_at != boundary.len() {
        return Err(Error::Uncertified);
    }
    Ok(())
}
pub(super) fn split<I>(
    graph: &PlanarArrangement<I>,
    boundary: &[usize],
    walk: &[usize],
) -> Result<Vec<Vec<usize>>, Error> {
    if boundary.is_empty() {
        return Err(Error::Uncertified);
    }
    certify_walk(graph, boundary, walk)?;
    let mut active = Path::default();
    let mut paused = Vec::new();
    let mut visited = BTreeSet::new();
    let mut result = Vec::new();
    for &at in boundary {
        let edge = &graph.half_edges[at];
        if !visited.insert(at) {
            return Err(Error::Uncertified);
        }
        if active.nodes.last() != Some(&edge.origin) {
            // 原walk中的真bridge已消去：暂存尚未闭合的原前缀，不能连接两不同节点。
            if !active.edges.is_empty() {
                paused.push(active);
            }
            active = Path::start(edge.origin);
        }
        active.edges.push(at);
        if let Some(&start) = active.positions.get(&edge.target) {
            // 真实node再次出现，原序列suffix恰闭环；不查询/排序该node的其它出边。
            result.push(active.edges.split_off(start));
            for node in active.nodes.drain(start + 1..) {
                active.positions.remove(&node);
            }
            if active.edges.is_empty() {
                active = paused.pop().unwrap_or_default();
            }
        } else {
            active.positions.insert(edge.target, active.nodes.len());
            active.nodes.push(edge.target);
        }
    }
    if !active.edges.is_empty() || !paused.is_empty() || visited.len() != boundary.len() {
        return Err(Error::Uncertified);
    }
    let mut covered = 0usize;
    for ring in &result {
        covered = covered.checked_add(ring.len()).ok_or(Error::Uncertified)?;
        for (i, &at) in ring.iter().enumerate() {
            if graph.half_edges[at].target != graph.half_edges[ring[(i + 1) % ring.len()]].origin {
                return Err(Error::Uncertified);
            }
        }
    }
    if covered != boundary.len() {
        return Err(Error::Uncertified);
    }
    Ok(result)
}
