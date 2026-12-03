use super::*;

/// 原边身份与有向循环顺序是环保真的见证；不按坐标找“相似环”。
pub(super) fn key(edges: &[DirectBodyEdgeUse]) -> Vec<(String, bool)> {
    let pairs = edges
        .iter()
        .map(|e| (e.edge_id.clone(), e.reversed))
        .collect::<Vec<_>>();
    let first = pairs
        .iter()
        .enumerate()
        .min_by(|a, b| a.1.cmp(b.1))
        .map_or(0, |x| x.0);
    pairs
        .iter()
        .cycle()
        .skip(first)
        .take(pairs.len())
        .cloned()
        .collect()
}
pub(super) fn lineage(
    previous: &DirectBodySource,
    decoded: &super::super::super::super::DecodedDirectBody,
    domain: &rcmg_topo::BRepErasedFaceDomain,
    output: &[(String, Vec<DirectBodyEdgeUse>)],
    trial: &mut Trial,
) {
    let loops = domain
        .sources
        .iter()
        .flat_map(|f| {
            let f = &previous.faces[f.0];
            core::iter::once(&f.outer_loop).chain(f.inner_loops.iter())
        })
        .collect::<BTreeSet<_>>();
    let mut destinations: BTreeMap<&str, BTreeSet<&String>> = BTreeMap::new();
    for (id, edges) in output {
        for edge in edges {
            destinations
                .entry(edge.edge_id.as_str())
                .or_default()
                .insert(id);
        }
    }
    for old in loops {
        let ring = &previous.loops[decoded.index[old].index];
        let to = ring
            .edges
            .iter()
            .filter_map(|e| destinations.get(e.edge_id.as_str()))
            .flat_map(|ids| ids.iter().copied())
            .collect::<BTreeSet<_>>();
        if to.len() == 1 && to.first().is_some_and(|id| *id == old) {
            continue;
        }
        for id in to {
            trial.relates(
                Ref {
                    kind: Kind::Loop,
                    id: old.clone(),
                },
                Ref {
                    kind: Kind::Loop,
                    id: id.clone(),
                },
            );
        }
    }
}
