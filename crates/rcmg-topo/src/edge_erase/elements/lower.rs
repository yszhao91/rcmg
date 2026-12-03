//! 仅容器删除的独占下级退役；用原闭包结果/原面域计划，不按坐标找所有者。
use super::*;
pub(super) fn prune(
    t: &BRepTopology,
    roots: &[E],
    closure: &[E],
    removed_loops: &BTreeSet<LoopId>,
    plan: &mut BRepEdgeErasePlan,
) {
    let invalid = plan.invalid_faces.iter().copied().collect::<BTreeSet<_>>();
    let merged = plan
        .merged_domains
        .iter()
        .flat_map(|d| d.sources.iter().copied())
        .collect::<BTreeSet<_>>();
    let mut used = BTreeSet::new();
    for f in &t.faces {
        if invalid.contains(&f.id) || merged.contains(&f.id) {
            continue;
        }
        for l in core::iter::once(f.outer_loop).chain(f.inner_loops.iter().copied()) {
            used.extend(t.loops[l.0].edges.iter().map(|e| e.edge_id));
        }
    }
    for domain in &plan.merged_domains {
        used.extend(domain.boundaries.iter().flatten().map(|e| e.edge_id));
    }
    let selected = plan.erased_edges.iter().copied().collect::<BTreeSet<_>>();
    for root in roots {
        match *root {
            E::Edge(e) => {
                used.insert(e);
            }
            E::Loop(l)
                if !removed_loops.contains(&l)
                    && t.loops[l.0]
                        .edges
                        .iter()
                        .all(|e| !selected.contains(&e.edge_id)) =>
            {
                used.extend(t.loops[l.0].edges.iter().map(|e| e.edge_id));
            }
            _ => {}
        }
    }
    let mut erased = selected;
    erased.extend(closure.iter().filter_map(|e| match e {
        E::Edge(edge) if !used.contains(edge) => Some(*edge),
        _ => None,
    }));
    plan.erased_edges = erased.into_iter().collect();
}
