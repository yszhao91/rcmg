use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use super::RStarTree;
use super::node::RStarNode;

pub(super) fn aabb<'a, I: Ord + Clone>(tree: &'a RStarTree<I>, query: &AABB) -> Vec<&'a I> {
    traverse(
        tree,
        |bounds| bounds.intersects(query),
        |bounds| bounds.intersects(query),
    )
}

pub(super) fn sphere<I: Ord + Clone>(
    tree: &RStarTree<I>,
    center: XYZ<f32>,
    radius: f32,
) -> Vec<&I> {
    let squared = radius * radius;
    traverse(
        tree,
        |bounds| bounds.distance_squared(center) <= squared,
        |bounds| bounds.distance_squared(center) <= squared,
    )
}

pub(super) fn ray<I: Ord + Clone>(
    tree: &RStarTree<I>,
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    maximum: f32,
) -> Vec<&I> {
    traverse(
        tree,
        |bounds| ray_segment(bounds, origin, direction, maximum),
        |bounds| ray_segment(bounds, origin, direction, maximum),
    )
}

fn traverse<I: Ord + Clone>(
    tree: &RStarTree<I>,
    accepts_node: impl Fn(&AABB) -> bool,
    accepts_entry: impl Fn(&AABB) -> bool,
) -> Vec<&I> {
    let mut result = Vec::new();
    let mut stack = alloc::vec![tree.root];
    while let Some(index) = stack.pop() {
        let node = tree.node(index);
        if node.len() == 0 || !accepts_node(node.bounds()) {
            continue;
        }
        match node {
            RStarNode::Leaf { entries, .. } => result.extend(
                entries
                    .iter()
                    .filter(|id| accepts_entry(&tree.entries[*id])),
            ),
            RStarNode::Branch { children, .. } => stack.extend(children),
        }
    }
    result.sort_unstable();
    result
}

fn ray_segment(bounds: &AABB, origin: XYZ<f32>, direction: XYZ<f32>, maximum: f32) -> bool {
    let origins = [origin.x, origin.y, origin.z];
    let directions = [direction.x, direction.y, direction.z];
    let minimums = [bounds.min.x, bounds.min.y, bounds.min.z];
    let maximums = [bounds.max.x, bounds.max.y, bounds.max.z];
    let mut near = 0.0_f32;
    let mut far = maximum;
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
