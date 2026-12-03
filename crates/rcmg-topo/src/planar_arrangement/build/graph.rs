//! 原节点焊接、半边创建、径向连接与开放分量计数。

use super::super::types::{
    PlanarArrangement, PlanarArrangementCurve, PlanarCurveInput, PlanarHalfEdge, PlanarNode,
};
use alloc::{collections::BTreeMap, format, vec, vec::Vec};

pub(super) fn weld(
    nodes: &mut Vec<PlanarNode>,
    grid: &mut BTreeMap<(i64, i64), Vec<usize>>,
    point: [f32; 2],
    tolerance: f32,
) -> usize {
    let key = quantize(point, tolerance);
    for x in key.0 - 1..=key.0 + 1 {
        for y in key.1 - 1..=key.1 + 1 {
            if let Some(found) = grid.get(&(x, y)).and_then(|values| {
                values
                    .iter()
                    .copied()
                    .find(|index| distance(nodes[*index].point, point) <= tolerance)
            }) {
                return found;
            }
        }
    }
    let index = nodes.len();
    nodes.push(PlanarNode {
        id: format!("node_{}_{}", key.0, key.1),
        point,
        outgoing: Vec::new(),
    });
    grid.entry(key).or_default().push(index);
    index
}

pub(super) fn add_edge<I: Clone, C: PlanarArrangementCurve>(
    result: &mut PlanarArrangement<I>,
    input: &PlanarCurveInput<I, C>,
    origin: usize,
    target: usize,
    start: f32,
    end: f32,
) -> usize {
    let forward = result.half_edges.len();
    let backward = forward + 1;
    let tangent = input.curve.derivative(start);
    let reverse = input.curve.derivative(end);
    result.half_edges.push(PlanarHalfEdge {
        id: format!("edge_{forward}"),
        origin,
        target,
        twin: backward,
        next: None,
        previous: None,
        cycle: None,
        face: None,
        source_id: input.source_id.clone(),
        parameter_start: start,
        parameter_end: end,
        tangent,
    });
    result.half_edges.push(PlanarHalfEdge {
        id: format!("edge_{backward}"),
        origin: target,
        target: origin,
        twin: forward,
        next: None,
        previous: None,
        cycle: None,
        face: None,
        source_id: input.source_id.clone(),
        parameter_start: end,
        parameter_end: start,
        tangent: [-reverse[0], -reverse[1]],
    });
    result.nodes[origin].outgoing.push(forward);
    result.nodes[target].outgoing.push(backward);
    forward
}

pub(super) fn connect<I>(result: &mut PlanarArrangement<I>) {
    for node in &mut result.nodes {
        node.outgoing.sort_by(|left, right| {
            angle(result.half_edges[*left].tangent)
                .total_cmp(&angle(result.half_edges[*right].tangent))
        });
    }
    for edge in 0..result.half_edges.len() {
        let target = result.half_edges[edge].target;
        let twin = result.half_edges[edge].twin;
        let outgoing = &result.nodes[target].outgoing;
        if let Some(position) = outgoing.iter().position(|candidate| *candidate == twin) {
            result.half_edges[edge].next =
                Some(outgoing[(position + outgoing.len() - 1) % outgoing.len()]);
        }
    }
    for edge in 0..result.half_edges.len() {
        if let Some(next) = result.half_edges[edge].next {
            result.half_edges[next].previous = Some(edge);
        }
    }
}

pub(super) fn count_open_components<I>(result: &PlanarArrangement<I>) -> usize {
    let mut visited = vec![false; result.nodes.len()];
    let mut count = 0;
    for seed in 0..result.nodes.len() {
        if visited[seed] || result.nodes[seed].outgoing.is_empty() {
            continue;
        }
        let mut stack = vec![seed];
        let mut open = false;
        visited[seed] = true;
        while let Some(node) = stack.pop() {
            open |= !result.nodes[node].outgoing.len().is_multiple_of(2);
            for edge in &result.nodes[node].outgoing {
                let target = result.half_edges[*edge].target;
                if !visited[target] {
                    visited[target] = true;
                    stack.push(target);
                }
            }
        }
        if open {
            count += 1;
        }
    }
    count
}

fn quantize(point: [f32; 2], tolerance: f32) -> (i64, i64) {
    (
        (point[0] / tolerance).round() as i64,
        (point[1] / tolerance).round() as i64,
    )
}

pub(super) fn distance(a: [f32; 2], b: [f32; 2]) -> f32 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()
}

fn angle(value: [f32; 2]) -> f32 {
    value[1].atan2(value[0])
}
