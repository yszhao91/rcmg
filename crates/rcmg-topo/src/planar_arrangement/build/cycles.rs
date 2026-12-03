//! 原有向环追踪、曲线积分和规范来源身份。

use super::super::diagnostic::{PlanarDiagnostic, PlanarDiagnosticCode};
use super::super::types::{
    PlanarArrangement, PlanarArrangementCurve, PlanarBounds2D, PlanarCurveInput, PlanarCycle,
    PlanarHalfEdge,
};
use super::cycle_boundary::{input_domains, net_boundary};
use super::line_area;
use alloc::{collections::BTreeSet, format, string::String, vec, vec::Vec};
use core::fmt::Display;
use rcmg_scalar::Interval64;

pub(super) fn trace_cycles<I, C>(
    inputs: &[PlanarCurveInput<I, C>],
    result: &mut PlanarArrangement<I>,
    minimum_area: f32,
    tolerance: f32,
    line_bounds: Option<&[[Interval64; 2]]>,
) where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
{
    let mut visited = vec![false; result.half_edges.len()];
    let mut membership = vec![usize::MAX; result.half_edges.len()];
    let domains = input_domains(inputs);
    let mut integrals = vec![0.0_f32; result.half_edges.len()];
    for seed in 0..result.half_edges.len() {
        if visited[seed] {
            continue;
        }
        let mut edges = Vec::new();
        let mut current = seed;
        for _ in 0..=result.half_edges.len() {
            if visited[current] && current != seed {
                break;
            }
            visited[current] = true;
            edges.push(current);
            let Some(next) = result.half_edges[current].next else {
                break;
            };
            current = next;
            if current == seed {
                break;
            }
        }
        if current != seed || edges.is_empty() {
            continue;
        }
        if edges.len() == 1 && !closed_single_edge(inputs, result, seed, tolerance) {
            result.diagnostics.push(PlanarDiagnostic::error(
                PlanarDiagnosticCode::UncertifiedInterval,
                "单边环的原参数闭合或twin/next/previous不满足合同",
                vec![result.half_edges[seed].source_id.clone()],
                None,
            ));
            continue;
        }
        // 默认积分和finite访问保原；认证Line只借其有限性，不从有端点gap的采样积分签面积。
        let original_area = edges
            .iter()
            .map(|edge| {
                let value = edge_area(inputs, &result.half_edges[*edge]);
                integrals[*edge] = value;
                value
            })
            .sum::<f32>()
            * 0.5;
        if !finite_area(result, &edges, original_area) {
            continue;
        }
        let boundary = match net_boundary(result, &edges, &mut membership, seed, &domains) {
            Ok(boundary) => boundary,
            Err(()) => {
                result.diagnostics.push(PlanarDiagnostic::error(
                    PlanarDiagnosticCode::UncertifiedInterval,
                    "曲线环twin/来源/原生参数关系无效，不能确证净边界",
                    edges
                        .iter()
                        .map(|edge| result.half_edges[*edge].source_id.clone())
                        .collect(),
                    None,
                ));
                continue;
            }
        };
        let area = if let Some(bounds) = line_bounds {
            if boundary.is_empty() {
                continue;
            } // 净twin抵消为空，不是删除正微面。
            match line_area::measure(inputs, result, &boundary, bounds) {
                Ok(area) => area,
                Err(()) => {
                    result.diagnostics.push(PlanarDiagnostic::error(
                        PlanarDiagnosticCode::UncertifiedInterval,
                        "认证Line真实闭域面积未获严格符号或唯一非零f32报告资格",
                        edges
                            .iter()
                            .map(|edge| result.half_edges[*edge].source_id.clone())
                            .collect(),
                        None,
                    ));
                    continue;
                }
            }
        } else {
            let area = boundary.iter().map(|edge| integrals[*edge]).sum::<f32>() * 0.5;
            if !finite_area(result, &edges, area) || area.abs() <= minimum_area {
                continue;
            }
            area
        };
        let cycle = result.cycles.len();
        for edge in &edges {
            result.half_edges[*edge].cycle = Some(cycle);
        }
        let nodes = edges
            .iter()
            .map(|edge| result.half_edges[*edge].origin)
            .collect();
        // 几何面积仍每物理half只计一次，语义来源必须包含共享atom的全部span。
        let mut sources = BTreeSet::new();
        for &edge in &edges {
            // 构建/attach已生成合法canonical侧表；异常侧表不隐式回退代表来源。
            let Some(spans) = result.atom_sources(edge) else {
                result.diagnostics.push(PlanarDiagnostic::error(
                    PlanarDiagnosticCode::UncertifiedInterval,
                    "环的共享来源侧表无效，不能只取代表来源",
                    Vec::new(),
                    None,
                ));
                return;
            };
            sources.extend(spans.map(|span| span.source_id.clone()));
        }
        let sources = sources.into_iter().collect();
        result.cycles.push(PlanarCycle {
            id: stable_cycle_id(&edges, &result.half_edges),
            node_ids: nodes,
            half_edge_ids: edges,
            source_ids: sources,
            signed_area: area,
            bounds: PlanarBounds2D::default(),
            face: None,
        });
    }
}

fn finite_area<I: Clone>(result: &mut PlanarArrangement<I>, edges: &[usize], area: f32) -> bool {
    if area.is_finite() {
        return true;
    }
    result.diagnostics.push(PlanarDiagnostic::error(
        PlanarDiagnosticCode::UncertifiedInterval,
        "曲线环面积无法进行有限数验证",
        edges
            .iter()
            .map(|edge| result.half_edges[*edge].source_id.clone())
            .collect(),
        None,
    ));
    false
}

/// 一边环仍须满足真实曲线闭合；不能只由焊接后的同一节点猜测闭合。
fn closed_single_edge<I: PartialEq, C: PlanarArrangementCurve>(
    inputs: &[PlanarCurveInput<I, C>],
    result: &PlanarArrangement<I>,
    index: usize,
    tolerance: f32,
) -> bool {
    let edge = &result.half_edges[index];
    let Some(twin) = result.half_edges.get(edge.twin) else {
        return false;
    };
    let Some(input) = inputs
        .iter()
        .find(|input| input.source_id == edge.source_id)
    else {
        return false;
    };
    let (a, b) = input.curve.parameter_range();
    let valid_parameter = |t: f32| t.is_finite() && t >= a.min(b) && t <= a.max(b);
    if !a.is_finite()
        || !b.is_finite()
        || edge.origin != edge.target
        || edge.origin >= result.nodes.len()
        || edge.twin == index
        || twin.twin != index
        || twin.origin != edge.target
        || twin.target != edge.origin
        || twin.source_id != edge.source_id
        || twin.parameter_start != edge.parameter_end
        || twin.parameter_end != edge.parameter_start
        || edge.next != Some(index)
        || edge.previous != Some(index)
        || !valid_parameter(edge.parameter_start)
        || !valid_parameter(edge.parameter_end)
        || edge.parameter_start == edge.parameter_end
    {
        return false;
    }
    let first = input.curve.point(edge.parameter_start);
    let last = input.curve.point(edge.parameter_end);
    first.into_iter().chain(last).all(f32::is_finite)
        && super::graph::distance(first, last) <= tolerance
}

pub(super) fn edge_area<I: PartialEq, C: PlanarArrangementCurve>(
    inputs: &[PlanarCurveInput<I, C>],
    edge: &PlanarHalfEdge<I>,
) -> f32 {
    let Some(input) = inputs
        .iter()
        .find(|input| input.source_id == edge.source_id)
    else {
        return 0.0;
    };
    let steps = 16;
    let h = (edge.parameter_end - edge.parameter_start) / steps as f32;
    (0..=steps)
        .map(|index| {
            let t = edge.parameter_start + h * index as f32;
            let p = input.curve.point(t);
            let d = input.curve.derivative(t);
            let weight = if index == 0 || index == steps {
                1.0
            } else if index % 2 == 0 {
                2.0
            } else {
                4.0
            };
            weight * (p[0] * d[1] - p[1] * d[0])
        })
        .sum::<f32>()
        * h
        / 3.0
}

fn stable_cycle_id<I: Display>(edge_ids: &[usize], edges: &[PlanarHalfEdge<I>]) -> String {
    let labels = edge_ids
        .iter()
        .map(|index| {
            let edge = &edges[*index];
            let a = parameter_key(edge.parameter_start);
            let b = parameter_key(edge.parameter_end);
            format!("{}:{}:{}", edge.source_id, a.min(b), a.max(b))
        })
        .collect::<Vec<_>>();
    let mut candidates = Vec::with_capacity(labels.len() * 2);
    for offset in 0..labels.len() {
        candidates.push(
            (0..labels.len())
                .map(|i| labels[(offset + i) % labels.len()].clone())
                .collect::<Vec<_>>(),
        );
        candidates.push(
            (0..labels.len())
                .map(|i| labels[(offset + labels.len() - i) % labels.len()].clone())
                .collect::<Vec<_>>(),
        );
    }
    let mut hash = 1469598103934665603_u64;
    for label in candidates.into_iter().min().unwrap_or_default() {
        for byte in label.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(1099511628211);
        }
    }
    format!("cycle_{hash:016x}")
}

fn parameter_key(value: f32) -> i64 {
    (value * 1.0e7).round() as i64
}
