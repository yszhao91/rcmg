//! 同一个出现/诊断投影正文；Metric保原slot双循环，认证输入只遍历稀疏records。
use super::*;
use alloc::collections::{BTreeMap, BTreeSet};
use core::ops::Bound::{Included, Unbounded};

pub(in crate::planar_arrangement) fn apply<'a, I, C>(
    inputs: &[PlanarCurveInput<I, C>],
    records: &'a PlanarIntersectionRecords<I>,
    splits: &mut [Vec<SplitOccurrence<'a, I>>],
    diagnostics: &mut Vec<PlanarDiagnostic<I>>,
) where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
{
    uncertified(inputs, records, diagnostics);
    for index in 0..inputs.len() {
        self_hits(index, inputs, records, splits, diagnostics);
        for other in index + 1..inputs.len() {
            pair(index, other, inputs, records, splits, diagnostics);
        }
    }
}

pub(in crate::planar_arrangement) fn apply_certified<'a, I, C>(
    inputs: &[PlanarCurveInput<I, C>],
    records: &'a PlanarIntersectionRecords<I>,
    splits: &mut [Vec<SplitOccurrence<'a, I>>],
    diagnostics: &mut Vec<PlanarDiagnostic<I>>,
) where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
{
    let mut slots = BTreeMap::new();
    for (at, input) in inputs.iter().enumerate() {
        if slots.insert(&input.source_id, at).is_some() {
            diagnostics.push(PlanarDiagnostic::error(
                PlanarDiagnosticCode::UncertifiedInterval,
                "认证record来源ID重复，无法确定原input slot",
                vec![input.source_id.clone()],
                None,
            ));
            return;
        }
    }
    // 原组件分组已把失败pair两端纳入同一组件；按first源范围取，不反复扫全U。
    let mut errors = BTreeSet::new();
    for input in inputs {
        let id = &input.source_id;
        for pair in records
            .uncertified
            .range((Included((id.clone(), id.clone())), Unbounded))
            .take_while(|(first, _)| first == id)
        {
            errors.insert(pair);
        }
    }
    for (a, b) in errors {
        uncertified_pair(a, b, diagnostics);
    }
    let mut pairs = BTreeMap::<usize, BTreeSet<usize>>::new();
    for input in inputs {
        let id = &input.source_id;
        // canonical first==id的range；每pair只在其first源扫一次，不扫描其它组件记录。
        let first = (Included((id.clone(), id.clone())), Unbounded);
        let hits = records
            .pair_hits
            .range(first.clone())
            .map(|(key, _)| key)
            .take_while(|(a, _)| a == id);
        let overlaps = records.overlaps.range(first).take_while(|(a, _)| a == id);
        for (a, b) in hits.chain(overlaps) {
            if let (Some(&a), Some(&b)) = (slots.get(a), slots.get(b))
                && a != b
            {
                pairs.entry(a.min(b)).or_default().insert(a.max(b));
            }
        }
    }
    // 遍历顺序仍是原input slot→other slot→event slot；不以source ID重排出现。
    for index in 0..inputs.len() {
        self_hits(index, inputs, records, splits, diagnostics);
        if let Some(others) = pairs.get(&index) {
            for &other in others {
                pair(index, other, inputs, records, splits, diagnostics);
            }
        }
    }
}

fn uncertified<I: Clone + Ord, C>(
    inputs: &[PlanarCurveInput<I, C>],
    records: &PlanarIntersectionRecords<I>,
    diagnostics: &mut Vec<PlanarDiagnostic<I>>,
) {
    super::coverage::append(inputs, records, diagnostics);
    for (a, b) in &records.uncertified {
        if inputs
            .iter()
            .any(|input| &input.source_id == a || &input.source_id == b)
        {
            uncertified_pair(a, b, diagnostics);
        }
    }
}

fn uncertified_pair<I: Clone>(a: &I, b: &I, diagnostics: &mut Vec<PlanarDiagnostic<I>>) {
    diagnostics.push(PlanarDiagnostic::error(
        PlanarDiagnosticCode::UncertifiedInterval,
        "Line连接证书、原端点身份或预付容量未取得资格",
        vec![a.clone(), b.clone()],
        None,
    ));
}

fn self_hits<'a, I: Clone + Ord + Display, C>(
    at: usize,
    inputs: &[PlanarCurveInput<I, C>],
    records: &'a PlanarIntersectionRecords<I>,
    splits: &mut [Vec<SplitOccurrence<'a, I>>],
    diagnostics: &mut Vec<PlanarDiagnostic<I>>,
) {
    let input = &inputs[at];
    if let Some((source, hits)) = records.self_hits.get_key_value(&input.source_id) {
        for hit in hits {
            let event = EventRef::SelfHit { source, hit };
            splits[at].extend([
                SplitOccurrence::Intersection { event, side: 0 },
                SplitOccurrence::Intersection { event, side: 1 },
            ]);
            diagnostics.push(PlanarDiagnostic::error(
                PlanarDiagnosticCode::SelfIntersection,
                format!("来源 {} 存在自交", input.source_id),
                vec![input.source_id.clone()],
                Some(hit.point),
            ));
        }
    }
}

fn pair<'a, I: Clone + Ord + Display, C>(
    at: usize,
    other: usize,
    inputs: &[PlanarCurveInput<I, C>],
    records: &'a PlanarIntersectionRecords<I>,
    splits: &mut [Vec<SplitOccurrence<'a, I>>],
    diagnostics: &mut Vec<PlanarDiagnostic<I>>,
) {
    let (input, other_input) = (&inputs[at], &inputs[other]);
    let (key, reversed) = canonical_pair(&input.source_id, &other_input.source_id);
    if records.overlaps.contains(&key) {
        diagnostics.push(PlanarDiagnostic::error(
            PlanarDiagnosticCode::CurveOverlap,
            format!(
                "来源 {} 与 {} 存在连续重合",
                input.source_id, other_input.source_id
            ),
            vec![input.source_id.clone(), other_input.source_id.clone()],
            None,
        ));
        return;
    }
    if let Some((sources, hits)) = records.pair_hits.get_key_value(&key) {
        for (slot, hit) in hits.iter().enumerate() {
            let event = EventRef::Pair { sources, hit, slot };
            splits[at].push(SplitOccurrence::Intersection {
                event,
                side: usize::from(reversed),
            });
            splits[other].push(SplitOccurrence::Intersection {
                event,
                side: usize::from(!reversed),
            });
        }
    }
}
