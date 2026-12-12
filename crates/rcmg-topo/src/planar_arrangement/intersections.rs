//! 可复用的曲线对求交证据缓存格式。

use alloc::{format, vec, vec::Vec};
use core::fmt::Display;

use super::diagnostic::{PlanarDiagnostic, PlanarDiagnosticCode};
use super::types::{PlanarArrangementCurve, PlanarCurveInput, PlanarCurveIntersection};
mod apply;
mod coverage;
pub(super) use coverage::append as append_query_coverage;
mod ports;
pub(super) use apply::{apply, apply_certified};
pub(super) use ports::{EventRef, SplitOccurrence};
mod query;
use super::connections::{PlanarConnectionPolicy, ToleranceConnections, capacity_ok};
mod records;
pub(super) use query::{pair_query, self_query};
pub(super) use records::PlanarIntersectionRecords;

pub(super) fn collect<I, C>(
    inputs: &[PlanarCurveInput<I, C>],
    tolerance: f32,
) -> PlanarIntersectionRecords<I>
where
    I: Clone + Ord,
    C: PlanarArrangementCurve,
{
    collect_with_connections(inputs, tolerance, &ToleranceConnections)
}

pub(super) fn collect_with_connections<I, C, P>(
    inputs: &[PlanarCurveInput<I, C>],
    tolerance: f32,
    policy: &P,
) -> PlanarIntersectionRecords<I>
where
    I: Clone + Ord,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    let mut records = PlanarIntersectionRecords::default();
    if !capacity_ok(inputs.len(), policy)
        || (P::CERTIFIED_LINES
            && records
                .reset_ports(inputs.len(), policy.max_ports())
                .is_err())
    {
        for input in inputs {
            records
                .uncertified
                .insert((input.source_id.clone(), input.source_id.clone()));
        }
        return records;
    }
    for (index, input) in inputs.iter().enumerate() {
        self_query(
            &mut records,
            (&input.source_id, &input.curve),
            tolerance,
            policy,
        );
        for other in inputs.iter().skip(index + 1) {
            pair_query(
                &mut records,
                (&input.source_id, &input.curve),
                (&other.source_id, &other.curve),
                tolerance,
                policy,
                policy.max_ports(),
            );
        }
    }
    records
}

pub(super) fn canonical_pair<I: Clone + Ord>(first: &I, second: &I) -> ((I, I), bool) {
    if first <= second {
        ((first.clone(), second.clone()), false)
    } else {
        ((second.clone(), first.clone()), true)
    }
}

pub(super) fn swap_parameters(values: &mut [PlanarCurveIntersection]) {
    for value in values {
        core::mem::swap(&mut value.first_parameter, &mut value.second_parameter);
    }
}

/// 求交实现可以采用比拓扑更宽的候选搜索预算，但写入排列前必须回到统一几何容差。
pub(super) fn intersection_matches<C: PlanarArrangementCurve>(
    first: &C,
    second: &C,
    hit: &PlanarCurveIntersection,
    tolerance: f32,
) -> bool {
    if !hit.first_parameter.is_finite()
        || !hit.second_parameter.is_finite()
        || hit.point.iter().any(|value| !value.is_finite())
    {
        return false;
    }
    let tolerance2 = tolerance.max(1.0e-7).powi(2);
    [
        first.point(hit.first_parameter),
        second.point(hit.second_parameter),
    ]
    .iter()
    .all(|point| distance_squared(*point, hit.point) <= tolerance2)
}

fn distance_squared(first: [f32; 2], second: [f32; 2]) -> f32 {
    (first[0] - second[0]).powi(2) + (first[1] - second[1]).powi(2)
}
