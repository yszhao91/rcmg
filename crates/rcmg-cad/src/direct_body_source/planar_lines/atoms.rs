//! 原批切source→原子child适配；Line与侧壁Region消费同一映射，不按坐标找重合。
use super::*;
use rcmg_topo::EdgeId;
pub(in crate::direct_body_source) fn native_atoms(
    graph: &PlanarArrangement<usize>,
    mappings: &BTreeMap<EdgeId, Vec<EdgeId>>,
    aliases: &BTreeMap<EdgeId, EdgeId>,
) -> Result<BTreeMap<(usize, u32, u32), EdgeId>, Error> {
    let mut spans = BTreeMap::<usize, Vec<(f32, f32)>>::new();
    for (at, h) in graph.half_edges.iter().enumerate() {
        if at < h.twin {
            for source in graph.atom_sources(at).ok_or(Error::UncertifiedJunction)? {
                spans.entry(*source.source_id).or_default().push((
                    source.parameter_start.min(source.parameter_end),
                    source.parameter_start.max(source.parameter_end),
                ));
            }
        }
    }
    let mut atoms = BTreeMap::new();
    for (source, rows) in &mut spans {
        rows.sort_by(|a, b| a.0.total_cmp(&b.0));
        let children = mappings.get(&EdgeId(*source));
        if children.map_or(rows.len() != 1, |c| c.len() != rows.len()) {
            return Err(Error::UncertifiedJunction);
        }
        for (at, &(a, b)) in rows.iter().enumerate() {
            atoms.insert(span_key(*source, a, b), {
                let raw = children.map_or(EdgeId(*source), |c| c[at]);
                aliases.get(&raw).copied().unwrap_or(raw)
            });
        }
    }
    Ok(atoms)
}
pub(in crate::direct_body_source) fn span_key(
    source: usize,
    start: f32,
    end: f32,
) -> (usize, u32, u32) {
    let bits = |t: f32| if t == 0. { 0 } else { t.to_bits() };
    (source, bits(start), bits(end))
}
