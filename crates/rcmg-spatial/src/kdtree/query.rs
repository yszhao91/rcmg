use alloc::vec::Vec;

use super::{KdMetric, KdPoint, types::KDNode};

pub(crate) fn nearest<'a, T, P: KdPoint, M: KdMetric<P>>(
    root: Option<&'a KDNode<T, P>>,
    target: &P,
    metric: &M,
) -> Option<(&'a P, &'a T, f32)> {
    let mut best = None;
    nearest_recursive(root, target, metric, &mut best);
    best.map(|(distance, node)| (&node.entry.point, &node.entry.data, distance))
}

pub(crate) fn k_nearest<'a, T, P: KdPoint, M: KdMetric<P>>(
    root: Option<&'a KDNode<T, P>>,
    target: &P,
    count: usize,
    metric: &M,
) -> Vec<(&'a P, &'a T, f32)> {
    if count == 0 {
        return Vec::new();
    }
    let mut best = Vec::with_capacity(count);
    k_nearest_recursive(root, target, count, metric, &mut best);
    best.into_iter()
        .map(|(distance, node)| (&node.entry.point, &node.entry.data, distance))
        .collect()
}

pub(crate) fn radius<'a, T, P: KdPoint, M: KdMetric<P>>(
    root: Option<&'a KDNode<T, P>>,
    target: &P,
    radius: f32,
    metric: &M,
) -> Vec<(&'a P, &'a T, f32)> {
    let limit = radius.max(0.0);
    let mut matches = Vec::new();
    radius_recursive(root, target, limit * limit, metric, &mut matches);
    matches.sort_by(|left, right| left.0.total_cmp(&right.0));
    matches
        .into_iter()
        .map(|(distance, node)| (&node.entry.point, &node.entry.data, distance))
        .collect()
}

pub(crate) fn range<'a, T, P: KdPoint>(
    root: Option<&'a KDNode<T, P>>,
    minimum: &P,
    maximum: &P,
) -> Vec<(&'a P, &'a T)> {
    let mut matches = Vec::new();
    range_recursive(root, minimum, maximum, &mut matches);
    matches
}

fn nearest_recursive<'a, T, P: KdPoint, M: KdMetric<P>>(
    node: Option<&'a KDNode<T, P>>,
    target: &P,
    metric: &M,
    best: &mut Option<(f32, &'a KDNode<T, P>)>,
) {
    let Some(node) = node else {
        return;
    };
    let distance = metric.distance_squared(target, &node.entry.point);
    if best.is_none_or(|(best_distance, _)| distance < best_distance) {
        *best = Some((distance, node));
    }
    let delta = target.coordinate(node.axis) - node.entry.point.coordinate(node.axis);
    let (near, far) = if delta < 0.0 {
        (node.left.as_deref(), node.right.as_deref())
    } else {
        (node.right.as_deref(), node.left.as_deref())
    };
    nearest_recursive(near, target, metric, best);
    let limit = best.map_or(f32::INFINITY, |(value, _)| value);
    if metric.axis_lower_bound_squared(delta, node.axis) <= limit {
        nearest_recursive(far, target, metric, best);
    }
}

fn k_nearest_recursive<'a, T, P: KdPoint, M: KdMetric<P>>(
    node: Option<&'a KDNode<T, P>>,
    target: &P,
    count: usize,
    metric: &M,
    best: &mut Vec<(f32, &'a KDNode<T, P>)>,
) {
    let Some(node) = node else {
        return;
    };
    let distance = metric.distance_squared(target, &node.entry.point);
    best.push((distance, node));
    best.sort_by(|left, right| left.0.total_cmp(&right.0));
    best.truncate(count);
    let delta = target.coordinate(node.axis) - node.entry.point.coordinate(node.axis);
    let (near, far) = if delta < 0.0 {
        (node.left.as_deref(), node.right.as_deref())
    } else {
        (node.right.as_deref(), node.left.as_deref())
    };
    k_nearest_recursive(near, target, count, metric, best);
    let limit = best.last().map_or(f32::INFINITY, |(value, _)| *value);
    if best.len() < count || metric.axis_lower_bound_squared(delta, node.axis) <= limit {
        k_nearest_recursive(far, target, count, metric, best);
    }
}

fn radius_recursive<'a, T, P: KdPoint, M: KdMetric<P>>(
    node: Option<&'a KDNode<T, P>>,
    target: &P,
    radius_squared: f32,
    metric: &M,
    matches: &mut Vec<(f32, &'a KDNode<T, P>)>,
) {
    let Some(node) = node else {
        return;
    };
    let distance = metric.distance_squared(target, &node.entry.point);
    if distance <= radius_squared {
        matches.push((distance, node));
    }
    let delta = target.coordinate(node.axis) - node.entry.point.coordinate(node.axis);
    let (near, far) = if delta < 0.0 {
        (node.left.as_deref(), node.right.as_deref())
    } else {
        (node.right.as_deref(), node.left.as_deref())
    };
    radius_recursive(near, target, radius_squared, metric, matches);
    if metric.axis_lower_bound_squared(delta, node.axis) <= radius_squared {
        radius_recursive(far, target, radius_squared, metric, matches);
    }
}

fn range_recursive<'a, T, P: KdPoint>(
    node: Option<&'a KDNode<T, P>>,
    minimum: &P,
    maximum: &P,
    matches: &mut Vec<(&'a P, &'a T)>,
) {
    let Some(node) = node else {
        return;
    };
    let inside = (0..P::DIMENSIONS).all(|axis| {
        let coordinate = node.entry.point.coordinate(axis);
        coordinate >= minimum.coordinate(axis) && coordinate <= maximum.coordinate(axis)
    });
    if inside {
        matches.push((&node.entry.point, &node.entry.data));
    }
    let split = node.entry.point.coordinate(node.axis);
    if minimum.coordinate(node.axis) <= split {
        range_recursive(node.left.as_deref(), minimum, maximum, matches);
    }
    if maximum.coordinate(node.axis) >= split {
        range_recursive(node.right.as_deref(), minimum, maximum, matches);
    }
}
