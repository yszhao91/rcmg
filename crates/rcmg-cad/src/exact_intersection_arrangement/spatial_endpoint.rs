//! 跨来源面的三维交边端点 arrangement。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;
use rcmg_spatial::{PackedRTree, PackedRTreeOptions};

use crate::{
    ExactIntersectionCurve3, ExactIntersectionEdge, ExactIntersectionGraph, IntersectionEdgeId,
};

const ANALYTIC_STEPS: usize = 32;
const SPLINE_STEPS_PER_SEGMENT: usize = 4;
const MAX_SEARCH_STEPS: usize = 4096;
const MINIMIZATION_STEPS: usize = 24;

/// 将任意交边端点落在另一条交边内部的关系提升为权威图切点。
pub(super) fn collect_global_endpoint_cuts(
    graph: &ExactIntersectionGraph,
    cuts: &mut [Vec<f32>],
) {
    let index = PackedRTree::build(
        graph
            .edges
            .iter()
            .map(|edge| (edge.id.0, conservative_edge_bounds(edge))),
        PackedRTreeOptions::default(),
    )
    .ok();
    for source in &graph.edges {
        for source_parameter in [source.parameter_range.0, source.parameter_range.1] {
            let point = source.curve.evaluate(source_parameter);
            let candidates = index
                .as_ref()
                .map(|tree| {
                    tree.query_sphere(point, graph.tolerance)
                        .into_iter()
                        .copied()
                        .collect::<Vec<_>>()
                })
                .unwrap_or_else(|| (0..graph.edges.len()).collect());
            for target_id in candidates {
                let target = &graph.edges[target_id];
                if source.id == target.id {
                    continue;
                }
                let Some((parameter, distance)) = nearest_parameter(target, point) else {
                    continue;
                };
                if distance > graph.tolerance || near_endpoint(target, parameter, graph.tolerance) {
                    continue;
                }
                if cuts[target.id.0].iter().any(|existing| {
                    (target.curve.evaluate(*existing) - target.curve.evaluate(parameter)).length()
                        <= graph.tolerance
                }) {
                    continue;
                }
                cuts[target.id.0].push(parameter);
            }
        }
    }
}

/// 返回同一来源面内包围盒可能相交的局部边索引对。
pub(super) fn candidate_edge_pairs(
    graph: &ExactIntersectionGraph,
    edges: &[IntersectionEdgeId],
    tolerance: f32,
) -> Vec<(usize, usize)> {
    let index = PackedRTree::build(
        edges.iter().enumerate().map(|(local_index, edge)| {
            (
                local_index,
                conservative_edge_bounds(&graph.edges[edge.0]).expand(tolerance),
            )
        }),
        PackedRTreeOptions::default(),
    );
    let Ok(index) = index else {
        return all_edge_pairs(edges.len());
    };
    let mut pairs = index
        .query_self_pairs()
        .into_iter()
        .map(|(first, second)| (*first, *second))
        .collect::<Vec<_>>();
    pairs.sort_unstable();
    pairs
}

fn all_edge_pairs(count: usize) -> Vec<(usize, usize)> {
    let mut pairs = Vec::new();
    for first in 0..count.saturating_sub(1) {
        for second in first + 1..count {
            pairs.push((first, second));
        }
    }
    pairs
}

/// 返回包含整段解析交线的保守包围盒；空间索引只剔除确定不可能命中的边。
fn conservative_edge_bounds(edge: &ExactIntersectionEdge) -> AABB {
    let bounds = match &edge.curve {
        ExactIntersectionCurve3::Line(_) => AABB::from_points(&[
            edge.curve.evaluate(edge.parameter_range.0),
            edge.curve.evaluate(edge.parameter_range.1),
        ]),
        ExactIntersectionCurve3::Circle(circle) => {
            let (frame_u, frame_v) = circle_frame(circle.normal);
            trigonometric_bounds(
                circle.center,
                frame_u * circle.radius,
                frame_v * circle.radius,
                edge.parameter_range,
            )
        }
        ExactIntersectionCurve3::Ellipse(ellipse) => trigonometric_bounds(
            ellipse.center,
            ellipse.axis_u,
            ellipse.axis_v,
            edge.parameter_range,
        ),
        ExactIntersectionCurve3::Spline(spline) => {
            let mut bounds = AABB::EMPTY;
            for point in spline.segments().iter().flatten() {
                bounds.expand_to_include(*point);
            }
            bounds
        }
    };
    let scale = [
        bounds.min.x,
        bounds.min.y,
        bounds.min.z,
        bounds.max.x,
        bounds.max.y,
        bounds.max.z,
    ]
    .into_iter()
    .map(f32::abs)
    .fold(1.0_f32, f32::max);
    bounds.expand(scale * f32::EPSILON * 32.0)
}

fn trigonometric_bounds(
    center: XYZ<f32>,
    axis_u: XYZ<f32>,
    axis_v: XYZ<f32>,
    range: (f32, f32),
) -> AABB {
    let lower = range.0.min(range.1);
    let upper = range.0.max(range.1);
    if upper - lower >= core::f32::consts::TAU {
        let extent = XYZ::new(
            axis_u.x.hypot(axis_v.x),
            axis_u.y.hypot(axis_v.y),
            axis_u.z.hypot(axis_v.z),
        );
        return AABB::from_min_max(center - extent, center + extent);
    }
    let evaluate = |parameter: f32| {
        center + axis_u * parameter.cos() + axis_v * parameter.sin()
    };
    let mut bounds = AABB::from_points(&[evaluate(range.0), evaluate(range.1)]);
    for (u, v) in [
        (axis_u.x, axis_v.x),
        (axis_u.y, axis_v.y),
        (axis_u.z, axis_v.z),
    ] {
        let maximum = v.atan2(u);
        for base in [maximum, maximum + core::f32::consts::PI] {
            if let Some(parameter) = periodic_parameter_in_range(base, lower, upper) {
                bounds.expand_to_include(evaluate(parameter));
            }
        }
    }
    bounds
}

fn periodic_parameter_in_range(base: f32, lower: f32, upper: f32) -> Option<f32> {
    let turns = ((lower - base) / core::f32::consts::TAU).ceil();
    let parameter = base + turns * core::f32::consts::TAU;
    (parameter <= upper).then_some(parameter)
}

fn circle_frame(normal: XYZ<f32>) -> (XYZ<f32>, XYZ<f32>) {
    let reference = if normal.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    };
    let u = (reference - normal * reference.dot(normal)).normalize();
    (u, normal.cross(u))
}

fn nearest_parameter(edge: &ExactIntersectionEdge, point: XYZ<f32>) -> Option<(f32, f32)> {
    let range = edge.parameter_range;
    let span = (range.1 - range.0).abs();
    if !span.is_finite() || span == 0.0 {
        return None;
    }
    if let ExactIntersectionCurve3::Line(line) = &edge.curve {
        let denominator = line.direction.dot(line.direction);
        if !denominator.is_finite() || denominator <= f32::MIN_POSITIVE {
            return None;
        }
        let unbounded = (point - line.origin).dot(line.direction) / denominator;
        let parameter = unbounded.clamp(range.0.min(range.1), range.0.max(range.1));
        let distance = (line.origin + line.direction * parameter - point).length();
        return distance.is_finite().then_some((parameter, distance));
    }
    let steps = match &edge.curve {
        ExactIntersectionCurve3::Circle(_) | ExactIntersectionCurve3::Ellipse(_) => {
            ((span / (core::f32::consts::PI / 8.0)).ceil() as usize)
                .clamp(ANALYTIC_STEPS, MAX_SEARCH_STEPS)
        }
        ExactIntersectionCurve3::Spline(_) => ((span.ceil() as usize)
            .saturating_mul(SPLINE_STEPS_PER_SEGMENT))
        .clamp(1, MAX_SEARCH_STEPS),
        ExactIntersectionCurve3::Line(_) => unreachable!("直线已由闭式投影处理"),
    };
    let mut best = None;
    for index in 0..steps {
        let start = lerp(range, index as f32 / steps as f32);
        let end = lerp(range, (index + 1) as f32 / steps as f32);
        let parameter = minimize_interval(&edge.curve, point, start, end);
        let distance = (edge.curve.evaluate(parameter) - point).length();
        if distance.is_finite()
            && best
                .as_ref()
                .is_none_or(|(_, best_distance)| distance < *best_distance)
        {
            best = Some((parameter, distance));
        }
    }
    best
}

fn minimize_interval(
    curve: &ExactIntersectionCurve3,
    point: XYZ<f32>,
    mut start: f32,
    mut end: f32,
) -> f32 {
    const INVERSE_GOLDEN: f32 = 0.381_966;
    for _ in 0..MINIMIZATION_STEPS {
        let first = start + (end - start) * INVERSE_GOLDEN;
        let second = end - (end - start) * INVERSE_GOLDEN;
        if first == start || second == end || first == second {
            break;
        }
        if squared_distance(curve.evaluate(first), point)
            <= squared_distance(curve.evaluate(second), point)
        {
            end = second;
        } else {
            start = first;
        }
    }
    let middle = (start + end) * 0.5;
    [start, middle, end]
        .into_iter()
        .min_by(|first, second| {
            squared_distance(curve.evaluate(*first), point)
                .total_cmp(&squared_distance(curve.evaluate(*second), point))
        })
        .unwrap_or(middle)
}

fn near_endpoint(edge: &ExactIntersectionEdge, parameter: f32, tolerance: f32) -> bool {
    let point = edge.curve.evaluate(parameter);
    [edge.parameter_range.0, edge.parameter_range.1]
        .into_iter()
        .any(|endpoint| (edge.curve.evaluate(endpoint) - point).length() <= tolerance)
}

fn lerp(range: (f32, f32), fraction: f32) -> f32 {
    range.0 + (range.1 - range.0) * fraction
}

fn squared_distance(first: XYZ<f32>, second: XYZ<f32>) -> f32 {
    let delta = first - second;
    delta.dot(delta)
}
