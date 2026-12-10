//! 原派生无向边环的方向推断；只读原ID，不按坐标猜相邻或焊接。
use super::{BRep, EdgeIndex};
use alloc::{collections::BTreeSet, vec::Vec};

pub(crate) fn ring_uses(brep: &BRep, ring: &[EdgeIndex]) -> Result<Vec<(usize, bool)>, ()> {
    if ring.len() < 3 {
        return Err(());
    }
    let first = brep.edges.get(ring[0]).ok_or(())?;
    for start in [first.start, first.end] {
        let mut at = start;
        let mut edges = BTreeSet::new();
        let mut vertices = BTreeSet::new();
        let mut uses = Vec::with_capacity(ring.len());
        for &id in ring {
            let edge = brep.edges.get(id).ok_or(())?;
            if edge.start >= brep.vertices.len()
                || edge.end >= brep.vertices.len()
                || edge.start == edge.end
                || !edges.insert(id)
                || !vertices.insert(at)
            {
                break;
            }
            let forward = edge.start == at;
            if !forward && edge.end != at {
                break;
            }
            uses.push((id, forward));
            at = if forward { edge.end } else { edge.start };
        }
        if at == start && uses.len() == ring.len() {
            return Ok(uses);
        }
    }
    Err(())
}
