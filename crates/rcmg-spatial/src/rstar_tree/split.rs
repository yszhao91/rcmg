use alloc::vec::Vec;
use rcmg_geometry::AABB;

use super::RStarTree;
use super::node::RStarNode;

impl<I: Ord + Clone> RStarTree<I> {
    pub(super) fn split_node(&mut self, index: usize) -> usize {
        let parent = self.node(index).parent();
        if self.node(index).is_leaf() {
            let entries = match self.node_mut(index) {
                RStarNode::Leaf { entries, .. } => core::mem::take(entries),
                _ => unreachable!(),
            };
            let item_bounds = entries
                .iter()
                .map(|id| self.entries[id])
                .collect::<Vec<_>>();
            let (left_indices, right_indices) = distribution(&item_bounds, self.options.minimum());
            let left = left_indices
                .into_iter()
                .map(|item| entries[item].clone())
                .collect::<Vec<_>>();
            let right = right_indices
                .into_iter()
                .map(|item| entries[item].clone())
                .collect::<Vec<_>>();
            let left_bounds = self.entry_bounds(&left);
            let right_bounds = self.entry_bounds(&right);
            *self.node_mut(index) = RStarNode::leaf(parent, left_bounds, left.clone());
            let sibling = self.allocate(RStarNode::leaf(parent, right_bounds, right.clone()));
            for id in left {
                self.locations.insert(id, index);
            }
            for id in right {
                self.locations.insert(id, sibling);
            }
            sibling
        } else {
            let children = match self.node_mut(index) {
                RStarNode::Branch { children, .. } => core::mem::take(children),
                _ => unreachable!(),
            };
            let item_bounds = children
                .iter()
                .map(|child| *self.node(*child).bounds())
                .collect::<Vec<_>>();
            let (left_indices, right_indices) = distribution(&item_bounds, self.options.minimum());
            let left = left_indices
                .into_iter()
                .map(|item| children[item])
                .collect::<Vec<_>>();
            let right = right_indices
                .into_iter()
                .map(|item| children[item])
                .collect::<Vec<_>>();
            let left_bounds = self.child_bounds(&left);
            let right_bounds = self.child_bounds(&right);
            *self.node_mut(index) = RStarNode::branch(parent, left_bounds, left.clone());
            let sibling = self.allocate(RStarNode::branch(parent, right_bounds, right.clone()));
            for child in left {
                self.node_mut(child).set_parent(Some(index));
            }
            for child in right {
                self.node_mut(child).set_parent(Some(sibling));
            }
            sibling
        }
    }
}

fn distribution(bounds: &[AABB], minimum: usize) -> (Vec<usize>, Vec<usize>) {
    let mut axis_scores = [0.0_f32; 3];
    for (axis, score) in axis_scores.iter_mut().enumerate() {
        for upper_order in [false, true] {
            let order = ordered(bounds, axis, upper_order);
            for split in minimum..=bounds.len() - minimum {
                *score += group_bounds(bounds, &order[..split]).surface_area()
                    + group_bounds(bounds, &order[split..]).surface_area();
            }
        }
    }
    let axis = (0..3)
        .min_by(|left, right| axis_scores[*left].total_cmp(&axis_scores[*right]))
        .unwrap_or(0);
    let mut best: Option<(f32, f32, bool, usize)> = None;
    for upper_order in [false, true] {
        let order = ordered(bounds, axis, upper_order);
        for split in minimum..=bounds.len() - minimum {
            let left = group_bounds(bounds, &order[..split]);
            let right = group_bounds(bounds, &order[split..]);
            let overlap = left
                .intersection(&right)
                .map_or(0.0, |value| value.volume());
            let area = left.volume() + right.volume();
            let replace = best.as_ref().is_none_or(|current| {
                overlap
                    .total_cmp(&current.0)
                    .then_with(|| area.total_cmp(&current.1))
                    .is_lt()
            });
            if replace {
                best = Some((overlap, area, upper_order, split));
            }
        }
    }
    let (_, _, upper_order, split) = best.expect("R*-Tree 溢出节点必须存在合法分布");
    let order = ordered(bounds, axis, upper_order);
    (order[..split].to_vec(), order[split..].to_vec())
}

fn ordered(bounds: &[AABB], axis: usize, upper: bool) -> Vec<usize> {
    let mut order = (0..bounds.len()).collect::<Vec<_>>();
    order.sort_by(|left, right| {
        coordinate(&bounds[*left], axis, upper)
            .total_cmp(&coordinate(&bounds[*right], axis, upper))
            .then(left.cmp(right))
    });
    order
}

fn coordinate(bounds: &AABB, axis: usize, upper: bool) -> f32 {
    let point = if upper { bounds.max } else { bounds.min };
    [point.x, point.y, point.z][axis]
}

fn group_bounds(bounds: &[AABB], indices: &[usize]) -> AABB {
    indices
        .iter()
        .fold(AABB::EMPTY, |result, index| result.union(&bounds[*index]))
}
