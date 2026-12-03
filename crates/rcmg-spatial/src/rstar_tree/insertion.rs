use alloc::{collections::BTreeSet, vec, vec::Vec};
use rcmg_geometry::AABB;

use super::RStarTree;
use super::node::RStarNode;

pub(super) enum ReinsertItem<I> {
    Entry(I),
    Subtree { node: usize, parent_level: usize },
}

impl<I: Ord + Clone> RStarTree<I> {
    pub fn insert(&mut self, id: I, bounds: AABB) -> Result<(), super::RStarTreeError> {
        super::validate_bounds(&bounds)?;
        if self.entries.contains_key(&id) {
            return Err(super::RStarTreeError::DuplicateId);
        }
        self.entries.insert(id.clone(), bounds);
        self.insert_existing_entry(id, &mut BTreeSet::new());
        Ok(())
    }

    pub(super) fn insert_existing_entry(&mut self, id: I, reinserted: &mut BTreeSet<usize>) {
        let leaf = self.choose_node(0, self.entries[&id]);
        match self.node_mut(leaf) {
            RStarNode::Leaf { entries, .. } => entries.push(id.clone()),
            _ => unreachable!("目标层 0 必须是叶节点"),
        }
        self.locations.insert(id, leaf);
        self.recompute_upwards(Some(leaf));
        self.handle_overflow(leaf, reinserted);
    }

    pub(super) fn reinsert_item(
        &mut self,
        item: ReinsertItem<I>,
        reinserted: &mut BTreeSet<usize>,
    ) {
        match item {
            ReinsertItem::Entry(id) => self.insert_existing_entry(id, reinserted),
            ReinsertItem::Subtree { node, parent_level } => {
                let target = self.choose_node(parent_level, *self.node(node).bounds());
                match self.node_mut(target) {
                    RStarNode::Branch { children, .. } => children.push(node),
                    _ => unreachable!("子树只能插入分支节点"),
                }
                self.node_mut(node).set_parent(Some(target));
                self.recompute_upwards(Some(target));
                self.handle_overflow(target, reinserted);
            }
        }
    }

    fn handle_overflow(&mut self, mut index: usize, reinserted: &mut BTreeSet<usize>) {
        loop {
            if self.node(index).len() <= self.options.max_children {
                self.recompute_upwards(Some(index));
                return;
            }
            let level = self.level(index);
            if index != self.root && reinserted.insert(level) {
                let items = self.forced_reinsert(index, level);
                self.recompute_upwards(Some(index));
                for item in items {
                    self.reinsert_item(item, reinserted);
                }
                return;
            }
            let sibling = self.split_node(index);
            if index == self.root {
                let bounds = self.node(index).bounds().union(self.node(sibling).bounds());
                let root = self.allocate(RStarNode::branch(None, bounds, vec![index, sibling]));
                self.node_mut(index).set_parent(Some(root));
                self.node_mut(sibling).set_parent(Some(root));
                self.root = root;
                return;
            }
            let parent = self.node(index).parent().expect("非根节点必须有父节点");
            match self.node_mut(parent) {
                RStarNode::Branch { children, .. } => children.push(sibling),
                _ => unreachable!(),
            }
            self.node_mut(sibling).set_parent(Some(parent));
            self.recompute(parent);
            index = parent;
        }
    }

    fn forced_reinsert(&mut self, index: usize, level: usize) -> Vec<ReinsertItem<I>> {
        let count = ((self.options.max_children as f32 * self.options.reinsertion_fraction).ceil()
            as usize)
            .max(1)
            .min(self.node(index).len() - self.options.minimum());
        let center = self.node(index).bounds().center();
        if self.node(index).is_leaf() {
            let mut ranked = match self.node(index) {
                RStarNode::Leaf { entries, .. } => entries.clone(),
                _ => unreachable!(),
            };
            ranked.sort_by(|left, right| {
                distance2(self.entries[right].center(), center)
                    .total_cmp(&distance2(self.entries[left].center(), center))
                    .then_with(|| left.cmp(right))
            });
            let removed_order = ranked[..count].to_vec();
            let removed = removed_order.iter().cloned().collect::<BTreeSet<_>>();
            match self.node_mut(index) {
                RStarNode::Leaf { entries, .. } => entries.retain(|id| !removed.contains(id)),
                _ => unreachable!(),
            }
            for id in &removed_order {
                self.locations.remove(id);
            }
            removed_order.into_iter().map(ReinsertItem::Entry).collect()
        } else {
            let mut ranked = match self.node(index) {
                RStarNode::Branch { children, .. } => children.clone(),
                _ => unreachable!(),
            };
            ranked.sort_by(|left, right| {
                distance2(self.node(*right).bounds().center(), center)
                    .total_cmp(&distance2(self.node(*left).bounds().center(), center))
                    .then_with(|| left.cmp(right))
            });
            let removed_order = ranked[..count].to_vec();
            let removed = removed_order.iter().copied().collect::<BTreeSet<_>>();
            match self.node_mut(index) {
                RStarNode::Branch { children, .. } => {
                    children.retain(|child| !removed.contains(child))
                }
                _ => unreachable!(),
            }
            for child in &removed_order {
                self.node_mut(*child).set_parent(None);
            }
            removed_order
                .into_iter()
                .map(|node| ReinsertItem::Subtree {
                    node,
                    parent_level: level,
                })
                .collect()
        }
    }

    fn choose_node(&self, target_level: usize, bounds: AABB) -> usize {
        let mut current = self.root;
        let mut level = self.level(current);
        while level > target_level {
            current = self.choose_child(current, bounds, level == 1);
            level -= 1;
        }
        current
    }

    fn choose_child(&self, parent: usize, bounds: AABB, children_are_leaves: bool) -> usize {
        let children = match self.node(parent) {
            RStarNode::Branch { children, .. } => children,
            _ => unreachable!(),
        };
        children
            .iter()
            .copied()
            .min_by(|left, right| {
                let left_key = self.child_choice_key(*left, children, bounds, children_are_leaves);
                let right_key =
                    self.child_choice_key(*right, children, bounds, children_are_leaves);
                left_key
                    .0
                    .total_cmp(&right_key.0)
                    .then_with(|| left_key.1.total_cmp(&right_key.1))
                    .then_with(|| left_key.2.total_cmp(&right_key.2))
                    .then(left.cmp(right))
            })
            .expect("R*-Tree 分支必须至少有一个子节点")
    }

    fn child_choice_key(
        &self,
        child: usize,
        siblings: &[usize],
        addition: AABB,
        use_overlap: bool,
    ) -> (f32, f32, f32) {
        let current = *self.node(child).bounds();
        let expanded = current.union(&addition);
        let overlap_enlargement = if use_overlap {
            siblings
                .iter()
                .filter(|sibling| **sibling != child)
                .map(|sibling| {
                    let other = self.node(*sibling).bounds();
                    overlap_volume(&expanded, other) - overlap_volume(&current, other)
                })
                .sum()
        } else {
            0.0
        };
        (
            overlap_enlargement,
            expanded.volume() - current.volume(),
            current.volume(),
        )
    }
}

fn overlap_volume(left: &AABB, right: &AABB) -> f32 {
    left.intersection(right).map_or(0.0, |value| value.volume())
}

fn distance2(left: rcmg_core::XYZ<f32>, right: rcmg_core::XYZ<f32>) -> f32 {
    (left - right).length_squared()
}
