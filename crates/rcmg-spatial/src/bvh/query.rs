use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use super::{BVH, BVHNode};

mod overlap_query;
pub(crate) use overlap_query::budgeted as overlap_budgeted;
pub(crate) use overlap_query::{exact as overlap_exact, exact_budgeted as overlap_exact_budgeted};
pub(crate) fn overlap(tree: &BVH, query: &AABB) -> Vec<usize> {
    overlap_query::legacy(tree, query)
}

pub(crate) fn ray(tree: &BVH, origin: XYZ<f32>, direction: XYZ<f32>) -> Vec<usize> {
    let mut result = Vec::new();
    let mut stack = root_stack(tree);
    while let Some(index) = stack.pop() {
        let node = &tree.nodes()[index];
        if !ray_hits_aabb(origin, direction, node.aabb()) {
            continue;
        }
        match node {
            BVHNode::Leaf {
                primitive_indices, ..
            } => result.extend_from_slice(primitive_indices),
            BVHNode::Internal { left, right, .. } => {
                stack.push(*right);
                stack.push(*left);
            }
        }
    }
    result.sort_unstable();
    result
}

pub(crate) fn nearest(tree: &BVH, point: &XYZ<f32>, max_distance: f32) -> Vec<usize> {
    let limit = max_distance.max(0.0);
    let limit_squared = limit * limit;
    let mut candidates = Vec::new();
    let mut stack = root_stack(tree);
    while let Some(index) = stack.pop() {
        let node = &tree.nodes()[index];
        let distance = point_aabb_distance_squared(*point, node.aabb());
        if distance > limit_squared {
            continue;
        }
        match node {
            BVHNode::Leaf {
                primitive_indices, ..
            } => candidates.extend(
                primitive_indices
                    .iter()
                    .map(|primitive| (distance, *primitive)),
            ),
            BVHNode::Internal { left, right, .. } => {
                stack.push(*right);
                stack.push(*left);
            }
        }
    }
    candidates.sort_by(|left, right| {
        left.0
            .total_cmp(&right.0)
            .then_with(|| left.1.cmp(&right.1))
    });
    candidates.into_iter().map(|(_, index)| index).collect()
}

pub(crate) fn pairs(left_tree: &BVH, right_tree: &BVH) -> Vec<(usize, usize)> {
    if left_tree.nodes().is_empty() || right_tree.nodes().is_empty() {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut stack = alloc::vec![(0usize, 0usize)];
    while let Some((left_index, right_index)) = stack.pop() {
        let left = &left_tree.nodes()[left_index];
        let right = &right_tree.nodes()[right_index];
        if !left.aabb().intersects(right.aabb()) {
            continue;
        }
        match (left, right) {
            (
                BVHNode::Leaf {
                    primitive_indices: left_primitives,
                    ..
                },
                BVHNode::Leaf {
                    primitive_indices: right_primitives,
                    ..
                },
            ) => {
                for left_primitive in left_primitives {
                    for right_primitive in right_primitives {
                        result.push((*left_primitive, *right_primitive));
                    }
                }
            }
            (BVHNode::Leaf { .. }, BVHNode::Internal { left, right, .. }) => {
                stack.push((left_index, *right));
                stack.push((left_index, *left));
            }
            (BVHNode::Internal { left, right, .. }, BVHNode::Leaf { .. }) => {
                stack.push((*right, right_index));
                stack.push((*left, right_index));
            }
            (
                BVHNode::Internal {
                    left: ll,
                    right: lr,
                    ..
                },
                BVHNode::Internal {
                    left: rl,
                    right: rr,
                    ..
                },
            ) => {
                stack.push((*lr, *rr));
                stack.push((*lr, *rl));
                stack.push((*ll, *rr));
                stack.push((*ll, *rl));
            }
        }
    }
    result.sort_unstable();
    result.dedup();
    result
}

fn root_stack(tree: &BVH) -> Vec<usize> {
    if tree.nodes().is_empty() {
        Vec::new()
    } else {
        alloc::vec![0]
    }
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

fn ray_hits_aabb(origin: XYZ<f32>, direction: XYZ<f32>, bounds: &AABB) -> bool {
    let mut near = 0.0f64;
    let mut far = f64::INFINITY;
    for (origin_axis, direction_axis, minimum, maximum) in [
        (origin.x, direction.x, bounds.min.x, bounds.max.x),
        (origin.y, direction.y, bounds.min.y, bounds.max.y),
        (origin.z, direction.z, bounds.min.z, bounds.max.z),
    ] {
        // 局部射线方向受实例尺度影响；只有精确零才平行，不以固定epsilon漏掉远交点。
        if direction_axis == 0.0 {
            if origin_axis < minimum || origin_axis > maximum {
                return false;
            }
            continue;
        }
        // f64商避免f32极小方向倒数溢出，以及边界0*Infinity产生NaN。
        let first = (f64::from(minimum) - f64::from(origin_axis)) / f64::from(direction_axis);
        let second = (f64::from(maximum) - f64::from(origin_axis)) / f64::from(direction_axis);
        near = near.max(first.min(second));
        far = far.min(first.max(second));
        if near > far {
            return false;
        }
    }
    far >= 0.0
}
