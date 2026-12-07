//! 在已分割的原子图上沿单出口链传播材料绕数；分叉处重新实际定位。
//! 参考 iOverlay 图的 Bridge/Cross 组织，非其整数扫描线正文移植。
//! 只保存本次操作的索引/绕数；不复制公共拓扑、来源或坐标数据模型。
use super::types::{Atom, PolygonError, Work};
use alloc::{vec, vec::Vec};

/// 原有向边的左/右侧，每侧依次为 A/B 的有向绕数。
pub(super) type Counts = [[i64; 2]; 2];

pub(super) fn classify<F: FnMut(usize) -> bool>(
    nodes: usize,
    atoms: &[Atom],
    work: &mut Work<F>,
    mut sample: impl FnMut(usize, &mut Work<F>) -> Result<Counts, PolygonError>,
) -> Result<Vec<Counts>, PolygonError> {
    work.capacity(nodes)?;
    work.capacity(
        atoms
            .len()
            .checked_mul(2)
            .ok_or(PolygonError::BudgetExceeded)?,
    )?;
    let mut incident = vec![Vec::new(); nodes];
    for (id, edge) in atoms.iter().enumerate() {
        work.add(2)?;
        incident[edge.from].push(id);
        incident[edge.to].push(id);
    }
    let mut counts = vec![None; atoms.len()];
    let mut stack = Vec::new();
    for first in 0..atoms.len() {
        if counts[first].is_some() {
            continue;
        }
        counts[first] = Some(sample(first, work)?);
        stack.push(first);
        while let Some(id) = stack.pop() {
            work.add(1)?;
            let edge = &atoms[id];
            let sides = counts[id].ok_or(PolygonError::InvalidTopology)?;
            let delta = increment(edge, work)?;
            for (operand, change) in delta.into_iter().enumerate() {
                if sides[0][operand].checked_sub(sides[1][operand]) != Some(change) {
                    return Err(PolygonError::NumericResolution);
                }
            }
            for node in [edge.from, edge.to] {
                work.add(1)?;
                let links = &incident[node];
                if links.len() != 2 {
                    // 度数1/分叉不具备唯一连续材料侧；不能靠随机选边传播。
                    continue;
                }
                let next = if links[0] == id { links[1] } else { links[0] };
                let mut expected = sides;
                // 两边均指入/指出该节点时方向相反，左右侧必须交换。
                if (edge.from == node) == (atoms[next].from == node) {
                    expected.swap(0, 1);
                }
                match counts[next] {
                    Some(existing) if existing != expected => {
                        return Err(PolygonError::NumericResolution);
                    }
                    Some(_) => {}
                    None => {
                        counts[next] = Some(expected);
                        stack.push(next);
                    }
                }
            }
        }
    }
    counts
        .into_iter()
        .map(|value| value.ok_or(PolygonError::InvalidTopology))
        .collect()
}

pub(super) fn increment(
    atom: &Atom,
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<[i64; 2], PolygonError> {
    let mut delta = [0i64; 2];
    for source in &atom.sources {
        work.add(1)?;
        let change = if source.parameters[1] > source.parameters[0] {
            1
        } else {
            -1
        };
        delta[source.operand as usize] = delta[source.operand as usize]
            .checked_add(change)
            .ok_or(PolygonError::BudgetExceeded)?;
    }
    Ok(delta)
}
