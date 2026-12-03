//! 只投影原DCEL的完整来源谱系与TX子边序号；不求交、不并边、不按坐标建身份。
use super::*;

pub(super) struct PendingAlias {
    pub old_source: usize,
    pub old_part: usize,
    pub pending_part: usize,
}

/// 本片仅扩展一笔pending覆盖原atomic网；旧旧重复不能借新笔吞并作者身份。
pub(in crate::direct_body_source::line) fn require_atomic(
    graph: &PlanarArrangement<usize>,
) -> Result<(), Error> {
    for (at, half) in graph.half_edges.iter().enumerate() {
        if at < half.twin
            && graph
                .atom_sources(at)
                .ok_or(Error::UncertifiedJunction)?
                .len()
                != 1
        {
            return Err(Error::UnsupportedIntersection);
        }
    }
    Ok(())
}

/// shared含pending不代表新增几何；沿原孔边覆盖不得授权填void。
pub(in crate::direct_body_source::line) fn pending_only(
    graph: &PlanarArrangement<usize>,
    half: usize,
    pending: usize,
) -> Result<bool, Error> {
    Ok(graph
        .atom_sources(half)
        .ok_or(Error::UncertifiedJunction)?
        .all(|span| *span.source_id == pending))
}

// rows已由原certify按每source局部参数排序、认证连续覆盖0..1；只将共享span投影为序号。
pub(super) fn pending_aliases(
    graph: &PlanarArrangement<usize>,
    rows: &BTreeMap<usize, Vec<Span>>,
    pending: usize,
) -> Result<Vec<PendingAlias>, Error> {
    let mut parts = BTreeMap::new();
    for (&source, row) in rows {
        for (part, span) in row.iter().enumerate() {
            if parts.insert(key(source, span.0, span.1), part).is_some() {
                return Err(Error::UncertifiedJunction);
            }
        }
    }
    let mut aliases = Vec::new();
    for (at, half) in graph.half_edges.iter().enumerate() {
        if at >= half.twin {
            continue;
        }
        let mut sources = graph.atom_sources(at).ok_or(Error::UncertifiedJunction)?;
        if sources.len() == 1 {
            continue;
        }
        if sources.len() != 2 {
            return Err(Error::UnsupportedIntersection);
        }
        let a = sources.next().ok_or(Error::UncertifiedJunction)?;
        let z = sources.next().ok_or(Error::UncertifiedJunction)?;
        let (old, new) = if *a.source_id == pending {
            (z, a)
        } else {
            (a, z)
        };
        if *old.source_id == pending || *new.source_id != pending {
            return Err(Error::UnsupportedIntersection);
        }
        aliases.push(PendingAlias {
            old_source: *old.source_id,
            old_part: *parts
                .get(&key(*old.source_id, old.parameter_start, old.parameter_end))
                .ok_or(Error::UncertifiedJunction)?,
            pending_part: *parts
                .get(&key(pending, new.parameter_start, new.parameter_end))
                .ok_or(Error::UncertifiedJunction)?,
        });
    }
    Ok(aliases)
}
fn key(source: usize, a: f32, z: f32) -> (usize, u32, u32) {
    let bits = |x: f32| if x == 0. { 0 } else { x.to_bits() };
    (source, bits(a.min(z)), bits(a.max(z)))
}
