//! 几何atom候选与获证来源附着；不构造另一张图，不自行求交或按坐标聚类。
use super::super::{
    intersections::{PlanarIntersectionRecords, canonical_pair},
    sources::PlanarSourceSpan,
    types::{PlanarArrangement, PlanarArrangementCurve, PlanarCurveInput},
};
use alloc::vec;
/// 同端点只表示候选；来源 ID 和曲线变体均不是几何身份证书。
pub(super) struct EdgeCandidate {
    pub input_index: usize,
    pub range: (f32, f32),
    pub half: usize,
}

pub(super) fn coincident_candidate<I, C: PlanarArrangementCurve>(
    inputs: &[PlanarCurveInput<I, C>],
    candidates: &[EdgeCandidate],
    current: usize,
    range: (f32, f32),
    tolerance: f32,
) -> Option<usize> {
    candidates.iter().find_map(|candidate| {
        (inputs[current].curve.coincident_interval(
            &inputs[candidate.input_index].curve,
            range,
            candidate.range,
            tolerance,
        ) == Some(true))
        .then_some(candidate.input_index)
    })
}

/// 原Line端口计划已证明同node身份及RN严格保序；这里要求同pair正长Overlap覆盖两侧区间。
pub(super) fn certified_overlap<I: Clone + Ord, C: PlanarArrangementCurve>(
    inputs: &[PlanarCurveInput<I, C>],
    records: &PlanarIntersectionRecords<I>,
    previous: &EdgeCandidate,
    current: usize,
    range: (f32, f32),
) -> bool {
    let (key, reversed) = canonical_pair(
        &inputs[previous.input_index].source_id,
        &inputs[current].source_id,
    );
    if !records.overlap_evidence.contains_key(&key) {
        return false;
    }
    let Some(hits) = records.pair_hits.get(&key) else {
        return false;
    };
    if hits.len() != 2 {
        return false;
    }
    let first = if reversed { range } else { previous.range };
    let second = if reversed { previous.range } else { range };
    let inside = |range: (f32, f32), a: f32, b: f32| {
        range.0 >= a.min(b) && range.1 <= a.max(b) && range.0 < range.1
    };
    inside(first, hits[0].first_parameter, hits[1].first_parameter)
        && inside(second, hits[0].second_parameter, hits[1].second_parameter)
}

/// canonical侧表只计真实存储条目，不重复计反向借用或给单来源分配Vec。
pub(super) fn attach<I: Clone + Ord, C>(
    result: &mut PlanarArrangement<I>,
    existing: usize,
    input: &PlanarCurveInput<I, C>,
    endpoints: (usize, usize),
    range: (f32, f32),
    entries: &mut usize,
    limit: usize,
) -> Result<(), ()> {
    let edge = result.half_edges.get(existing).ok_or(())?;
    let key = existing.min(edge.twin);
    let canonical = result.half_edges.get(key).ok_or(())?;
    let (start, end) = if endpoints == (canonical.origin, canonical.target) {
        range
    } else if endpoints == (canonical.target, canonical.origin) {
        (range.1, range.0)
    } else {
        return Err(());
    };
    let rows = result.shared_source_spans.get(&key);
    let last = rows
        .and_then(|r| r.last())
        .map_or(&canonical.source_id, |r| &r.source_id);
    if last >= &input.source_id {
        return Err(());
    }
    let added = if rows.is_some() { 1 } else { 2 };
    let next = entries.checked_add(added).ok_or(())?;
    if next > limit {
        return Err(());
    }
    let current = PlanarSourceSpan {
        source_id: input.source_id.clone(),
        parameter_start: start,
        parameter_end: end,
    };
    result
        .shared_source_spans
        .entry(key)
        .or_insert_with(|| {
            vec![PlanarSourceSpan {
                source_id: canonical.source_id.clone(),
                parameter_start: canonical.parameter_start,
                parameter_end: canonical.parameter_end,
            }]
        })
        .push(current);
    *entries = next;
    Ok(())
}
