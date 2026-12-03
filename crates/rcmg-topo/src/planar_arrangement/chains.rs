//! 已认证排列子图的开放链排序；不执行求交、坐标焊接或领域分面。
use super::PlanarArrangement;
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};

/// 拓扑链提取失败；调用方不得把闭圈、分叉或坏引用当成可发布的部分链。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarOpenChainError {
    /// 子图关联工作超过调用者显式预算。
    Budget,
    /// 半边、反边或节点引用无效，或同一无向边重复。
    InvalidHalfEdge,
    /// 子图某节点连接超过两条边，无法表达为无分叉链。
    Branch,
    /// 存在无端点的闭圈，不能当成开放分隔链。
    ClosedCycle,
    /// 声明域内的候选边却只有一侧有界，不能解释为内部公共分隔线。
    UnboundedSide,
}

/// 原域键和沿链有向半边；每条链保留原图索引，不重新分配来源身份。
pub type PlanarRegionChains<R> = Vec<(R, Vec<usize>)>;
type HalfPair<'a, I> = (&'a super::PlanarHalfEdge<I>, &'a super::PlanarHalfEdge<I>);

/// 从已认证排列及领域给出的原域归属，提取不同有界面之间的共享开放链。
///
/// 相同左右面是悬挂桥，仍保留在作者中但不构成分隔链；原域键仅做分组。
/// 一次调用统一收取至多4*K关联/遍历预算；各域不能重置同一事件额度。
/// 不判断几何内外，不接受近邻焊接作为证书，不把已有闭圈强制转成开放链。
pub fn planar_region_separator_chains<I, R: Ord + Clone>(
    graph: &PlanarArrangement<I>,
    candidates: &[(R, usize)],
    max_work: usize,
) -> Result<PlanarRegionChains<R>, PlanarOpenChainError> {
    use PlanarOpenChainError as Error;
    if candidates
        .len()
        .checked_mul(4)
        .is_none_or(|work| work > max_work)
    {
        return Err(Error::Budget);
    }
    let mut groups = BTreeMap::<R, Vec<usize>>::new();
    let mut seen = BTreeSet::new();
    for (region, at) in candidates {
        let at = *at;
        let (half, twin) = checked_pair(graph, at)?;
        if !seen.insert(at.min(half.twin)) {
            return Err(Error::InvalidHalfEdge);
        }
        if half.face == twin.face {
            continue;
        }
        if half.face.is_none() || twin.face.is_none() {
            return Err(Error::UnboundedSide);
        }
        groups.entry(region.clone()).or_default().push(at);
    }
    let mut result = Vec::new();
    for (region, edges) in groups {
        // 单次总额度已在上面按所有域合计预扣；这里的额度只是该组的实际份额。
        for chain in order_planar_open_chains(graph, &edges, edges.len() * 3)? {
            result.push((region.clone(), chain));
        }
    }
    Ok(result)
}

fn checked_pair<I>(
    graph: &PlanarArrangement<I>,
    at: usize,
) -> Result<HalfPair<'_, I>, PlanarOpenChainError> {
    use PlanarOpenChainError as Error;
    let half = graph.half_edges.get(at).ok_or(Error::InvalidHalfEdge)?;
    let twin = graph
        .half_edges
        .get(half.twin)
        .ok_or(Error::InvalidHalfEdge)?;
    if twin.twin != at
        || twin.origin != half.target
        || twin.target != half.origin
        || half.origin == half.target
        || half.origin >= graph.nodes.len()
        || half.target >= graph.nodes.len()
    {
        return Err(Error::InvalidHalfEdge);
    }
    Ok((half, twin))
}

/// 按公共DCEL的节点身份将指定无向原子边排序为开放链。
///
/// 输入每对twin只出现一次；输出半边方向沿链，链间按端点节点序确定。
/// 图的几何证书和完整DCEL有效性由调用方保证；这里仍检查消费的twin与端点。
/// 预算按每条输入边的两次关联和一次遍历收费，总额3*K；O(K log K)时间、O(K)存储。
/// 不依赖source ID类型、数值容差、Face/作者/应用对象。
pub fn order_planar_open_chains<I>(
    graph: &PlanarArrangement<I>,
    half_edges: &[usize],
    max_work: usize,
) -> Result<Vec<Vec<usize>>, PlanarOpenChainError> {
    use PlanarOpenChainError as Error;
    if half_edges
        .len()
        .checked_mul(3)
        .is_none_or(|work| work > max_work)
    {
        return Err(Error::Budget);
    }
    let mut adjacency = BTreeMap::<usize, Vec<usize>>::new();
    let mut pending = BTreeSet::new();
    for &at in half_edges {
        let (half, _) = checked_pair(graph, at)?;
        if !pending.insert(at.min(half.twin)) {
            return Err(Error::InvalidHalfEdge);
        }
        let canonical = at.min(half.twin);
        for node in [half.origin, half.target] {
            let neighbors = adjacency.entry(node).or_default();
            neighbors.push(canonical);
            if neighbors.len() > 2 {
                return Err(Error::Branch);
            }
        }
    }
    let ends = adjacency
        .iter()
        .filter_map(|(&node, edges)| (edges.len() == 1).then_some(node));
    let mut result = Vec::new();
    for start in ends {
        if adjacency[&start].iter().all(|at| !pending.contains(at)) {
            continue;
        }
        let mut node = start;
        let mut chain = Vec::new();
        while let Some(&at) = adjacency[&node].iter().find(|at| pending.contains(*at)) {
            pending.remove(&at);
            let half = &graph.half_edges[at];
            let oriented = if half.origin == node { at } else { half.twin };
            let next = &graph.half_edges[oriented];
            chain.push(oriented);
            node = next.target;
        }
        if node == start || adjacency[&node].len() != 1 {
            return Err(Error::ClosedCycle);
        }
        result.push(chain);
    }
    if !pending.is_empty() {
        return Err(Error::ClosedCycle);
    }
    Ok(result)
}

#[cfg(test)]
mod tests;
