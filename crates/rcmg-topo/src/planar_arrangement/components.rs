//! 平面排列连通分量的构建、复用与索引合并。

use alloc::{
    collections::BTreeMap, collections::BTreeSet, format, string::ToString, vec, vec::Vec,
};
use core::fmt::Display;

use super::build::build_with_records;
use super::connections::{PlanarConnectionPolicy, capacity_ok};
mod connectivity;
mod merge;
use super::faces::assemble_faces;
use super::intersections::PlanarIntersectionRecords;
use super::types::{
    PlanarArrangement, PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveInput,
};
use connectivity::source_components;
pub(super) use merge::merge;

/// 一个来源连通分量及其独立 DCEL。
#[derive(Debug, Clone)]
pub(super) struct PlanarComponent<I> {
    pub sources: BTreeSet<I>,
    pub arrangement: PlanarArrangement<I>,
}

pub(super) fn build_all<I, C, P>(
    curves: &BTreeMap<I, C>,
    records: &PlanarIntersectionRecords<I>,
    options: PlanarArrangementOptions,
    connections: &P,
) -> Vec<PlanarComponent<I>>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    if !capacity_ok(curves.len(), connections) {
        return vec![budget_component(curves)];
    }
    source_components(curves, records, options.tolerance, connections)
        .into_iter()
        .map(|sources| build_component(curves, records, options, sources, connections))
        .collect()
}

pub(super) fn rebuild_affected<I, C, P>(
    curves: &BTreeMap<I, C>,
    records: &PlanarIntersectionRecords<I>,
    options: PlanarArrangementOptions,
    previous: &[PlanarComponent<I>],
    affected: &BTreeSet<I>,
    connections: &P,
) -> (Vec<PlanarComponent<I>>, usize, usize)
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    if !capacity_ok(curves.len(), connections) {
        return (vec![budget_component(curves)], 1, 0);
    }
    let mut rebuilt = 0;
    let mut reused = 0;
    let components = source_components(curves, records, options.tolerance, connections)
        .into_iter()
        .map(|sources| {
            if sources.is_disjoint(affected)
                && let Some(existing) = previous.iter().find(|value| value.sources == sources)
            {
                reused += 1;
                existing.clone()
            } else {
                rebuilt += 1;
                build_component(curves, records, options, sources, connections)
            }
        })
        .collect();
    (components, rebuilt, reused)
}

fn build_component<I, C, P>(
    curves: &BTreeMap<I, C>,
    records: &PlanarIntersectionRecords<I>,
    options: PlanarArrangementOptions,
    sources: BTreeSet<I>,
    connections: &P,
) -> PlanarComponent<I>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    let inputs = sources
        .iter()
        .map(|source_id| PlanarCurveInput {
            source_id: source_id.clone(),
            curve: curves[source_id].clone(),
        })
        .collect::<Vec<_>>();
    let arrangement = build_with_records(&inputs, options, records, connections);
    PlanarComponent {
        sources,
        arrangement,
    }
}

fn budget_component<I: Clone + Ord, C>(curves: &BTreeMap<I, C>) -> PlanarComponent<I> {
    let mut arrangement = PlanarArrangement::default();
    arrangement
        .diagnostics
        .push(super::diagnostic::PlanarDiagnostic::error(
            super::diagnostic::PlanarDiagnosticCode::UncertifiedInterval,
            "认证Line在证书/组件扫描前已超过来源及端口容量",
            Vec::new(),
            None,
        ));
    PlanarComponent {
        sources: curves.keys().cloned().collect(),
        arrangement,
    }
}
