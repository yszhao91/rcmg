//! 仅从已由唯一source_segment核取得完整原域资格的来源做单源集合包含投影。
use super::super::super::PlanarArrangement;
use alloc::collections::{BTreeMap, BTreeSet};
use rcmg_scalar::F32RoundError;

/// 所有来源（含Partial）已先核原输入/端口；这里只选完整来源。
/// proper单源包含优先、相等集合按ID；不得用其它来源并集贪心删除。
/// 每个物理atom必须恰由一个活跃完整来源覆盖，否则仍Uncertain；不修改图或面积核。
pub(super) fn select<'a, I: Ord>(
    graph: &'a PlanarArrangement<I>,
    boundary: &[usize],
    complete: impl Fn(&I) -> bool,
) -> Result<BTreeSet<&'a I>, F32RoundError> {
    let uncertain = F32RoundError::Uncertain;
    let mut sets = BTreeMap::<&I, BTreeSet<usize>>::new();
    for (position, &half) in boundary.iter().enumerate() {
        for span in graph.atom_sources(half).ok_or(uncertain)? {
            if complete(span.source_id) {
                sets.entry(span.source_id).or_default().insert(position);
            }
        }
    }
    let mut redundant = BTreeSet::new();
    for (&source, atoms) in &sets {
        let first = *atoms.first().ok_or(uncertain)?;
        for candidate in graph.atom_sources(boundary[first]).ok_or(uncertain)? {
            let Some(other) = sets.get(&candidate.source_id) else {
                continue;
            };
            let dominates = other.len() > atoms.len()
                || (other.len() == atoms.len() && candidate.source_id < source);
            if dominates && atoms.is_subset(other) {
                redundant.insert(source);
                break;
            }
        }
    }
    let mut selected = BTreeSet::new();
    for &half in boundary {
        let mut active = graph
            .atom_sources(half)
            .ok_or(uncertain)?
            .filter(|span| complete(span.source_id) && !redundant.contains(span.source_id));
        selected.insert(active.next().ok_or(uncertain)?.source_id);
        if active.next().is_some() {
            return Err(uncertain);
        }
    }
    Ok(selected)
}
