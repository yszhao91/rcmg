//! 参数曲线交点到 DCEL 平面排列的构建管线。

mod atoms;
#[cfg(test)]
#[path = "build/closed_leaf_tests.rs"]
mod closed_leaf_tests;
mod cycle_boundary;
mod cycles;
mod graph;
mod input;
use atoms::{EdgeCandidate, coincident_candidate};
use input::{initial_splits, normalized};
mod line_area;
mod region_boundaries;
pub use region_boundaries::{
    PlanarRegionBoundary, PlanarRegionBoundaryError, planar_region_boundaries,
};
#[cfg(test)]
mod twin_boundary_tests;

use super::connections::{PlanarConnectionPolicy, ToleranceConnections, plan};
use super::diagnostic::{PlanarDiagnostic, PlanarDiagnosticCode};
use super::faces::assemble_faces;
use super::intersections::{PlanarIntersectionRecords, apply, apply_certified, collect};
use super::types::{
    PlanarArrangement, PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveInput,
};
use alloc::{collections::BTreeMap, format, vec, vec::Vec};
use core::fmt::Display;
use cycles::trace_cycles;
use graph::{add_edge, connect, count_open_components, distance, weld};

/// 从参数曲线集合构建容差一致的 DCEL 平面排列。
pub fn build_planar_arrangement<I, C>(
    inputs: &[PlanarCurveInput<I, C>],
    options: PlanarArrangementOptions,
) -> PlanarArrangement<I>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
{
    let options = normalized(options);
    let records = collect(inputs, options.tolerance);
    build_with_records(inputs, options, &records, &ToleranceConnections)
}

pub(super) fn build_with_records<I, C, P>(
    inputs: &[PlanarCurveInput<I, C>],
    options: PlanarArrangementOptions,
    records: &PlanarIntersectionRecords<I>,
    connections: &P,
) -> PlanarArrangement<I>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    let options = normalized(options);
    let mut result = PlanarArrangement::default();
    let mut splits = initial_splits(inputs);
    if P::CERTIFIED_LINES {
        apply_certified(inputs, records, &mut splits, &mut result.diagnostics);
    } else {
        apply(inputs, records, &mut splits, &mut result.diagnostics);
    }
    if P::CERTIFIED_LINES && !result.diagnostics.is_empty() {
        return result;
    }
    let mut certified = match plan::prepare(inputs, records, &splits, connections) {
        Ok(plan) => plan,
        Err(_) => {
            result.diagnostics.push(PlanarDiagnostic::error(
                PlanarDiagnosticCode::UncertifiedInterval,
                "认证Line端口同一性、存储嵌入或容量冲突，不能退回容差焊接",
                inputs.iter().map(|input| input.source_id.clone()).collect(),
                None,
            ));
            return result;
        }
    };
    if let Some(plan) = &mut certified {
        result.nodes = core::mem::take(&mut plan.nodes);
    }

    let mut node_grid = BTreeMap::<(i64, i64), Vec<usize>>::new();
    let mut undirected = BTreeMap::<(usize, usize), Vec<EdgeCandidate>>::new();
    // 仅发生认证重叠时按I排序，确定最小来源为代表；Metric保持原顺序/不分配。
    let mut source_order = Vec::new();
    if P::CERTIFIED_LINES && !records.overlap_evidence.is_empty() {
        source_order.extend(0..inputs.len());
        source_order.sort_by(|&a, &b| inputs[a].source_id.cmp(&inputs[b].source_id));
    }
    let mut shared_entries = 0usize;
    for at in 0..inputs.len() {
        let input_index = if source_order.is_empty() {
            at
        } else {
            source_order[at]
        };
        let input = &inputs[input_index];
        // 默认代表参数保原排序/去重；认证plan已消费全部record双侧及精确参数证书。
        // 不能把默认代表参数的相等/接近升级为事件同一性。
        let mut parameters = if let Some(plan) = &certified {
            plan.ports[input_index]
                .iter()
                .map(|port| port.0)
                .collect::<Vec<_>>()
        } else {
            splits[input_index]
                .iter()
                .map(|port| port.parameter_for(&input.source_id))
                .collect::<Vec<_>>()
        };
        if certified.is_none() {
            parameters.sort_by(f32::total_cmp);
            parameters.dedup_by(|a, b| (*a - *b).abs() <= options.minimum_parameter_span);
        }
        for (span, range) in parameters.windows(2).enumerate() {
            if certified.is_none() && (range[1] - range[0]).abs() <= options.minimum_parameter_span
            {
                continue;
            }
            let start = input.curve.point(range[0]);
            let end = input.curve.point(range[1]);
            if start.into_iter().chain(end).any(|value| !value.is_finite())
                || input
                    .curve
                    .derivative(range[0])
                    .into_iter()
                    .chain(input.curve.derivative(range[1]))
                    .any(|value| !value.is_finite())
            {
                result.diagnostics.push(PlanarDiagnostic::error(
                    PlanarDiagnosticCode::UncertifiedInterval,
                    format!("来源 {} 的区间端点或切向量不是有限数", input.source_id),
                    vec![input.source_id.clone()],
                    None,
                ));
                continue;
            }
            let degeneracy = if certified.is_some() {
                // 原Line非零、精确端口严格保序且不同存储端口已获证；不借tol删正短段。
                Some(false)
            } else {
                input
                    .curve
                    .interval_is_degenerate((range[0], range[1]), options.tolerance)
            };
            if degeneracy == Some(true) {
                result.diagnostics.push(PlanarDiagnostic::error(
                    PlanarDiagnosticCode::ZeroLengthEdge,
                    format!("来源 {} 产生零长度拓扑边", input.source_id),
                    vec![input.source_id.clone()],
                    Some(start),
                ));
                continue;
            }
            if distance(start, end) <= options.tolerance && degeneracy.is_none() {
                // 未找到非零witness不是常量证明；保留真实参数轨迹和自环。
                result.diagnostics.push(PlanarDiagnostic::warning(
                    PlanarDiagnosticCode::UncertifiedInterval,
                    format!("来源 {} 的闭区间退化未获认证，保留原曲线", input.source_id),
                    vec![input.source_id.clone()],
                    Some(start),
                ));
            }
            let (origin, target) = if let Some(plan) = &certified {
                (
                    plan.ports[input_index][span].1,
                    plan.ports[input_index][span + 1].1,
                )
            } else {
                (
                    weld(&mut result.nodes, &mut node_grid, start, options.tolerance),
                    weld(&mut result.nodes, &mut node_grid, end, options.tolerance),
                )
            };
            // 同节点是合法闭曲线区间；graph保原source/native range，环追踪核闭合。
            let key = (origin.min(target), origin.max(target));
            let candidates = undirected.entry(key).or_default();
            if P::CERTIFIED_LINES && !candidates.is_empty() {
                let shared = candidates.iter().find(|previous| {
                    atoms::certified_overlap(
                        inputs,
                        records,
                        previous,
                        input_index,
                        (range[0], range[1]),
                    )
                });
                if shared.is_none_or(|previous| {
                    atoms::attach(
                        &mut result,
                        previous.half,
                        input,
                        (origin, target),
                        (range[0], range[1]),
                        &mut shared_entries,
                        connections.max_ports(),
                    )
                    .is_err()
                }) {
                    result.diagnostics.push(PlanarDiagnostic::error(
                        PlanarDiagnosticCode::UncertifiedInterval,
                        "同端口Line atom缺少共线来源证书或谱系容量，不能复制边/近点并边",
                        vec![input.source_id.clone()],
                        Some(start),
                    ));
                }
                continue;
            }
            if let Some(previous_index) = coincident_candidate(
                inputs,
                candidates,
                input_index,
                (range[0], range[1]),
                options.tolerance,
            ) {
                let previous = &inputs[previous_index].source_id;
                result.diagnostics.push(PlanarDiagnostic::error(
                    PlanarDiagnosticCode::CoincidentEdge,
                    format!("来源 {previous} 与 {} 生成同一拓扑边", input.source_id),
                    vec![previous.clone(), input.source_id.clone()],
                    Some(start),
                ));
                continue;
            }
            let half = add_edge(&mut result, input, origin, target, range[0], range[1]);
            candidates.push(EdgeCandidate {
                input_index,
                range: (range[0], range[1]),
                half,
            });
        }
    }
    connect(&mut result);
    trace_cycles(
        inputs,
        &mut result,
        options.minimum_cycle_area,
        options.tolerance,
        certified.as_ref().map(|plan| plan.bounds.as_slice()),
    );
    assemble_faces(inputs, &mut result, options.tolerance);
    result.open_components = count_open_components(&result);
    if result.open_components > 0 {
        result.diagnostics.push(PlanarDiagnostic::warning(
            PlanarDiagnosticCode::OpenComponent,
            format!("平面排列包含 {} 个开放连通分量", result.open_components),
            Vec::new(),
            None,
        ));
    }
    result
}
