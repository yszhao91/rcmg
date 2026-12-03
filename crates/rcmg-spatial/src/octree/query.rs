use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use super::node::OctreeNode;

pub(crate) fn aabb<'a, I: Ord>(
    nodes: &'a [OctreeNode<I>],
    entries: &'a BTreeMap<I, AABB>,
    query: &AABB,
) -> Vec<&'a I> {
    collect(nodes, entries, |bounds| bounds.intersects(query))
}

pub(crate) fn sphere<'a, I: Ord>(
    nodes: &'a [OctreeNode<I>],
    entries: &'a BTreeMap<I, AABB>,
    center: XYZ<f32>,
    radius: f32,
) -> Vec<&'a I> {
    let radius_squared = radius.max(0.0).powi(2);
    collect(nodes, entries, |bounds| {
        point_aabb_distance_squared(center, bounds) <= radius_squared
    })
}

pub(crate) fn ray<'a, I: Ord>(
    nodes: &'a [OctreeNode<I>],
    entries: &'a BTreeMap<I, AABB>,
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    max_distance: f32,
) -> Vec<&'a I> {
    let limit = max_distance.max(0.0);
    collect(nodes, entries, |bounds| {
        ray_aabb_distance(origin, direction, bounds).is_some_and(|distance| distance <= limit)
    })
}

fn collect<'a, I: Ord>(
    nodes: &'a [OctreeNode<I>],
    entries: &'a BTreeMap<I, AABB>,
    mut predicate: impl FnMut(&AABB) -> bool,
) -> Vec<&'a I> {
    if nodes.is_empty() {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut stack = alloc::vec![0usize];
    while let Some(index) = stack.pop() {
        let node = &nodes[index];
        if !predicate(&node.loose_bounds) {
            continue;
        }
        result.extend(node.entries.iter().filter(|id| predicate(&entries[*id])));
        if let Some(children) = node.children {
            stack.extend(children.into_iter().rev());
        }
    }
    result.sort_unstable();
    result
}

fn point_aabb_distance_squared(point: XYZ<f32>, bounds: &AABB) -> f32 {
    let dx = axis_distance(point.x, bounds.min.x, bounds.max.x);
    let dy = axis_distance(point.y, bounds.min.y, bounds.max.y);
    let dz = axis_distance(point.z, bounds.min.z, bounds.max.z);
    dx * dx + dy * dy + dz * dz
}

fn axis_distance(value: f32, minimum: f32, maximum: f32) -> f32 {
    if value < minimum {
        minimum - value
    } else if value > maximum {
        value - maximum
    } else {
        0.0
    }
}

fn ray_aabb_distance(origin: XYZ<f32>, direction: XYZ<f32>, bounds: &AABB) -> Option<f32> {
    let mut near = 0.0f32;
    let mut far = f32::INFINITY;
    for (origin_axis, direction_axis, minimum, maximum) in [
        (origin.x, direction.x, bounds.min.x, bounds.max.x),
        (origin.y, direction.y, bounds.min.y, bounds.max.y),
        (origin.z, direction.z, bounds.min.z, bounds.max.z),
    ] {
        if direction_axis.abs() <= f32::EPSILON {
            if origin_axis < minimum || origin_axis > maximum {
                return None;
            }
            continue;
        }
        let inverse = direction_axis.recip();
        let first = (minimum - origin_axis) * inverse;
        let second = (maximum - origin_axis) * inverse;
        near = near.max(first.min(second));
        far = far.min(first.max(second));
        if near > far {
            return None;
        }
    }
    (far >= 0.0).then_some(near)
}
