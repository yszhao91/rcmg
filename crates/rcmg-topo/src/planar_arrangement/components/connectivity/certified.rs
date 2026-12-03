//! 认证来源只认共同Key与原pair关系；分组复用Core DSU，不作端点两两扫描。
use super::*;
use rcmg_core::disjoint_set::DisjointSet;

pub(super) fn source_components<I, C, P>(
    curves: &BTreeMap<I, C>,
    records: &PlanarIntersectionRecords<I>,
    policy: &P,
) -> Vec<BTreeSet<I>>
where
    I: Clone + Ord,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    let slots = curves
        .keys()
        .enumerate()
        .map(|(at, id)| (id, at))
        .collect::<BTreeMap<_, _>>();
    let mut sets = DisjointSet::with_len(slots.len());
    for (a, b) in records
        .pair_hits
        .keys()
        .chain(records.overlaps.iter())
        .chain(records.uncertified.iter())
    {
        if let (Some(&a), Some(&b)) = (slots.get(a), slots.get(b)) {
            sets.union(a, b).expect("两端均来自本次已建槽表");
        }
    }
    let mut keys = BTreeMap::new();
    for (id, curve) in curves {
        let Ok(line) = policy.project_line(id, curve) else {
            continue;
        };
        for key in line.endpoint_keys.into_iter().flatten() {
            let at = slots[id];
            if let Some(&first) = keys.get(&key) {
                sets.union(first, at).expect("Key行仅保存本次槽索引");
            } else {
                keys.insert(key, at);
            }
        }
    }
    let mut groups = BTreeMap::<usize, BTreeSet<I>>::new();
    for (id, &at) in &slots {
        let root = sets.find(at).expect("槽索引来自同一完整DSU长度");
        groups.entry(root).or_default().insert((*id).clone());
    }
    let mut result = groups.into_values().collect::<Vec<_>>();
    // DSU结构root不是对外顺序；保持原组件以最小source递增的确定性。
    result.sort_by(|a, b| a.first().cmp(&b.first()));
    result
}
