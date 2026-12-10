//! 两个有向身份环沿单一分隔拼接的共同正文；数值/几何/数据所有权由适配方保留。
use super::OuterBoundaryJoinError as Error;
use alloc::{collections::BTreeSet, vec::Vec};
pub(crate) fn join_cycles<U: Copy, K: Copy + Ord, V: Ord>(
    first: &[U],
    second: &[U],
    separator: K,
    maximum: usize,
    key: impl Fn(U) -> K,
    direction: impl Fn(U) -> bool,
    endpoints: impl Fn(U) -> Result<(V, V), Error>,
) -> Result<Vec<U>, Error> {
    let count = first.len().checked_add(second.len()).ok_or(Error::Budget)?;
    if count > maximum {
        return Err(Error::Budget);
    }
    let positions = |ring: &[U]| {
        ring.iter()
            .enumerate()
            .filter(|(_, e)| key(**e) == separator)
            .map(|(i, _)| i)
            .collect::<Vec<_>>()
    };
    let (at, bt) = (positions(first), positions(second));
    let ([at], [bt]) = (at.as_slice(), bt.as_slice()) else {
        return Err(Error::UnsupportedSeparator);
    };
    if direction(first[*at]) == direction(second[*bt]) {
        return Err(Error::UnsupportedSeparator);
    }
    let common = first.iter().map(|e| key(*e)).collect::<BTreeSet<_>>();
    if second.iter().filter(|e| common.contains(&key(**e))).count() != 1 {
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
    let mut seen_edges = BTreeSet::new();
    let mut seen_vertices = BTreeSet::new();
    // 拼接后的闭环不能掩盖原分隔边本身的越界或错误端点。
    for (ring, at) in [(first, *at), (second, *bt)] {
        let (start, end) = endpoints(ring[at])?;
        let (_, previous_end) = endpoints(ring[(at + ring.len() - 1) % ring.len()])?;
        let (next_start, _) = endpoints(ring[(at + 1) % ring.len()])?;
        if previous_end != start || end != next_start {
            return Err(Error::NonSimpleBoundary);
        }
    }
    for i in 0..joined.len() {
        let (start, end) = endpoints(joined[i])?;
        let (next, _) = endpoints(joined[(i + 1) % joined.len()])?;
        if end != next || !seen_edges.insert(key(joined[i])) || !seen_vertices.insert(start) {
            return Err(Error::NonSimpleBoundary);
        }
    }
    Ok(joined)
}
