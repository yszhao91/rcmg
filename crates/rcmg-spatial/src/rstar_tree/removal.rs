use alloc::{collections::BTreeSet, vec::Vec};

use super::RStarTree;
use super::insertion::ReinsertItem;
use super::node::RStarNode;

impl<I: Ord + Clone> RStarTree<I> {
    pub fn remove(&mut self, id: &I) -> Option<rcmg_geometry::AABB> {
        let leaf = self.locations.remove(id)?;
        match self.node_mut(leaf) {
            RStarNode::Leaf { entries, .. } => entries.retain(|candidate| candidate != id),
            _ => unreachable!(),
        }
        let bounds = self.entries.remove(id)?;
        let mut orphans = Vec::new();
        let mut current = leaf;
        while current != self.root {
            let parent = self.node(current).parent().expect("非根节点必须有父节点");
            if self.node(current).len() < self.options.minimum() {
                match self.node_mut(parent) {
                    RStarNode::Branch { children, .. } => {
                        children.retain(|child| *child != current)
                    }
                    _ => unreachable!(),
                }
                orphans.extend(self.drain_for_condense(current));
                self.release(current);
            } else {
                self.recompute(current);
            }
            current = parent;
        }
        self.recompute(self.root);
        self.collapse_root();
        let mut reinserted = BTreeSet::new();
        for item in orphans.into_iter().rev() {
            self.reinsert_item(item, &mut reinserted);
        }
        Some(bounds)
    }

    pub fn update(
        &mut self,
        id: &I,
        bounds: rcmg_geometry::AABB,
    ) -> Result<(), super::RStarTreeError> {
        super::validate_bounds(&bounds)?;
        if !self.entries.contains_key(id) {
            return Err(super::RStarTreeError::MissingId);
        }
        self.remove(id).expect("已验证 R*-Tree ID 必须可删除");
        self.insert(id.clone(), bounds)
    }

    fn drain_for_condense(&mut self, index: usize) -> Vec<ReinsertItem<I>> {
        let level = self.level(index);
        match self.node_mut(index) {
            RStarNode::Leaf { entries, .. } => {
                let entries = core::mem::take(entries);
                for id in &entries {
                    self.locations.remove(id);
                }
                entries.into_iter().map(ReinsertItem::Entry).collect()
            }
            RStarNode::Branch { children, .. } => {
                let children = core::mem::take(children);
                for child in &children {
                    self.node_mut(*child).set_parent(None);
                }
                children
                    .into_iter()
                    .map(|node| ReinsertItem::Subtree {
                        node,
                        parent_level: level,
                    })
                    .collect()
            }
        }
    }

    fn collapse_root(&mut self) {
        loop {
            let children = match self.node(self.root) {
                RStarNode::Branch { children, .. } => children.clone(),
                RStarNode::Leaf { .. } => return,
            };
            if children.len() == 1 {
                let old = self.root;
                self.root = children[0];
                self.node_mut(self.root).set_parent(None);
                self.release(old);
            } else if children.is_empty() {
                let old = self.root;
                self.root = self.allocate(RStarNode::empty_leaf());
                self.release(old);
                return;
            } else {
                return;
            }
        }
    }
}
