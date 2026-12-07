//! 原子边去重、显式容差焊接及来源参数方向。
use super::types::*;
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XY;
type NodeIndex = BTreeMap<u64, BTreeMap<u64, Vec<usize>>>;

pub(super) fn build(
    edges: &[Edge],
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<(Vec<XY<f64>>, Vec<Atom>), PolygonError> {
    let mut nodes = Vec::new();
    let mut index = BTreeMap::new();
    let mut segments: BTreeMap<(usize, usize), Vec<PolygonEdgeSource>> = BTreeMap::new();
    for edge in edges {
        let mut cuts = edge.cuts.clone();
        cuts.sort_by(|a, b| a.0.total_cmp(&b.0));
        for pair in cuts.windows(2) {
            let [(t, p), (u, q)] = [pair[0], pair[1]];
            if t == u {
                continue;
            }
            let from = node(p, &mut nodes, &mut index, work)?;
            let to = node(q, &mut nodes, &mut index, work)?;
            if from == to {
                continue;
            }
            let key = (from.min(to), from.max(to));
            let mut source = edge.source;
            source.parameters = if from < to { [t, u] } else { [u, t] };
            segments.entry(key).or_default().push(source);
            work.capacity(segments.len())?;
        }
    }
    Ok((
        nodes,
        segments
            .into_iter()
            .map(|((from, to), sources)| Atom { from, to, sources })
            .collect(),
    ))
}
fn ordered(v: f64) -> u64 {
    let bits = if v == 0. { 0 } else { v.to_bits() };
    if v < 0. { !bits } else { bits ^ (1 << 63) }
}
fn node(
    p: XY<f64>,
    nodes: &mut Vec<XY<f64>>,
    index: &mut NodeIndex,
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<usize, PolygonError> {
    let tol = work.options.tolerance_m;
    for rows in index
        .range(ordered(p.x - tol)..=ordered(p.x + tol))
        .map(|(_, v)| v)
    {
        let mut first = None;
        for ids in rows
            .range(ordered(p.y - tol)..=ordered(p.y + tol))
            .map(|(_, ids)| ids)
        {
            for &id in ids {
                work.add(1)?;
                let delta: XY<f64> = nodes[id] - p;
                if rcmg_scalar::Root::hypot(delta.x, delta.y) <= tol {
                    first = Some(first.map_or(id, |old: usize| old.min(id)));
                }
            }
        }
        // 保原x排序/最早节点选择，不因增加y索引改变等容差候选的身份。
        if let Some(id) = first {
            return Ok(id);
        }
    }
    work.capacity(
        nodes
            .len()
            .checked_add(1)
            .ok_or(PolygonError::BudgetExceeded)?,
    )?;
    let id = nodes.len();
    nodes.push(p);
    index
        .entry(ordered(p.x))
        .or_default()
        .entry(ordered(p.y))
        .or_default()
        .push(id);
    Ok(id)
}
