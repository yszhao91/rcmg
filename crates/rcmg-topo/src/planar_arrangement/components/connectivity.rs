//! 原组件邻接与扫描正文；默认端点容差不变，认证端点只认同Key。
use super::*;
mod certified;
pub(super) fn source_components<I, C, P>(
    curves: &BTreeMap<I, C>,
    records: &PlanarIntersectionRecords<I>,
    tolerance: f32,
    connections: &P,
) -> Vec<BTreeSet<I>>
where
    I: Clone + Ord,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    if P::CERTIFIED_LINES {
        return certified::source_components(curves, records, connections);
    }
    let mut adjacency = curves
        .keys()
        .cloned()
        .map(|id| (id, BTreeSet::new()))
        .collect::<BTreeMap<_, _>>();
    for (first, second) in records
        .pair_hits
        .keys()
        .chain(records.overlaps.iter())
        .chain(records.uncertified.iter())
        .chain(
            records
                .query_coverage
                .iter()
                .filter(|(_, q)| q.is_err())
                .map(|(pair, _)| pair),
        )
    {
        connect(&mut adjacency, first, second);
    }
    // 共享端点本身就是拓扑连接，不应依赖曲线求交器再次发现。尤其在相切处，
    // 解析求交可能按数值容差返回空集；若据此拆分增量组件，后续合并不会跨组件焊接。
    let source_ids = curves.keys().cloned().collect::<Vec<_>>();
    for (index, first) in source_ids.iter().enumerate() {
        for second in source_ids.iter().skip(index + 1) {
            if endpoints_touch(&curves[first], &curves[second], tolerance) {
                connect(&mut adjacency, first, second);
            }
        }
    }
    let mut remaining = curves.keys().cloned().collect::<BTreeSet<_>>();
    let mut output = Vec::new();
    while let Some(seed) = remaining.pop_first() {
        let mut component = BTreeSet::new();
        let mut stack = vec![seed];
        while let Some(id) = stack.pop() {
            if !component.insert(id.clone()) {
                continue;
            }
            if let Some(neighbors) = adjacency.get(&id) {
                for neighbor in neighbors {
                    if remaining.remove(neighbor) {
                        stack.push(neighbor.clone());
                    }
                }
            }
        }
        output.push(component);
    }
    output
}

fn connect<I: Clone + Ord>(adjacency: &mut BTreeMap<I, BTreeSet<I>>, first: &I, second: &I) {
    if adjacency.contains_key(first) && adjacency.contains_key(second) {
        adjacency
            .get_mut(first)
            .expect("来源存在")
            .insert(second.clone());
        adjacency
            .get_mut(second)
            .expect("来源存在")
            .insert(first.clone());
    }
}

fn endpoints_touch<C: PlanarArrangementCurve>(first: &C, second: &C, tolerance: f32) -> bool {
    let first_domain = first.parameter_range();
    let second_domain = second.parameter_range();
    let first_points = [first.point(first_domain.0), first.point(first_domain.1)];
    let second_points = [second.point(second_domain.0), second.point(second_domain.1)];
    let tolerance2 = tolerance.max(1.0e-7).powi(2);
    first_points.iter().any(|first| {
        second_points.iter().any(|second| {
            (first[0] - second[0]).powi(2) + (first[1] - second[1]).powi(2) <= tolerance2
        })
    })
}
