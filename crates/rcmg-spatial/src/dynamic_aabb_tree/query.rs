use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use super::DynamicAabbTree;

pub(super) fn aabb<'a, I: Ord + Clone>(tree: &'a DynamicAabbTree<I>, query: &AABB) -> Vec<&'a I> {
    let mut result = Vec::new();
    let mut stack = tree.root.into_iter().collect::<Vec<_>>();
    while let Some(index) = stack.pop() {
        let node = tree.node(index);
        if !node.bounds.intersects(query) {
            continue;
        }
        if let Some(id) = node.id.as_ref() {
            if tree
                .exact_bounds
                .get(id)
                .is_some_and(|bounds| bounds.intersects(query))
            {
                result.push(id);
            }
        } else {
            stack.push(node.left.expect("分支必须有左子节点"));
            stack.push(node.right.expect("分支必须有右子节点"));
        }
    }
    result.sort_unstable();
    result
}

pub(super) fn ray<I: Ord + Clone>(
    tree: &DynamicAabbTree<I>,
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    max_distance: f32,
) -> Vec<&I> {
    let mut result = Vec::new();
    let mut stack = tree.root.into_iter().collect::<Vec<_>>();
    while let Some(index) = stack.pop() {
        let node = tree.node(index);
        if !intersects_ray_segment(&node.bounds, origin, direction, max_distance) {
            continue;
        }
        if let Some(id) = node.id.as_ref() {
            if tree.exact_bounds.get(id).is_some_and(|bounds| {
                intersects_ray_segment(bounds, origin, direction, max_distance)
            }) {
                result.push(id);
            }
        } else {
            stack.push(node.left.expect("分支必须有左子节点"));
            stack.push(node.right.expect("分支必须有右子节点"));
        }
    }
    result.sort_unstable();
    result
}

fn intersects_ray_segment(
    bounds: &AABB,
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    max_distance: f32,
) -> bool {
    let origins = [origin.x, origin.y, origin.z];
    let directions = [direction.x, direction.y, direction.z];
    let minimums = [bounds.min.x, bounds.min.y, bounds.min.z];
    let maximums = [bounds.max.x, bounds.max.y, bounds.max.z];
    let mut near = 0.0_f32;
    let mut far = max_distance;
    for axis in 0..3 {
        if directions[axis].abs() <= f32::EPSILON {
            if origins[axis] < minimums[axis] || origins[axis] > maximums[axis] {
                return false;
            }
            continue;
        }
        let inverse = directions[axis].recip();
        let mut first = (minimums[axis] - origins[axis]) * inverse;
        let mut second = (maximums[axis] - origins[axis]) * inverse;
        if first > second {
            core::mem::swap(&mut first, &mut second);
        }
        near = near.max(first);
        far = far.min(second);
        if near > far {
            return false;
        }
    }
    true
}
