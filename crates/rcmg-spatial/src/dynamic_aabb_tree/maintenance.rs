use super::DynamicAabbTree;

impl<I: Ord + Clone> DynamicAabbTree<I> {
    pub(super) fn fix_upward(&mut self, mut current: Option<usize>) {
        while let Some(index) = current {
            let balanced = self.balance(index);
            self.recompute(balanced);
            current = self.node(balanced).parent;
        }
    }

    fn balance(&mut self, index: usize) -> usize {
        if self.node(index).is_leaf() || self.node(index).height < 2 {
            return index;
        }
        let left = self.node(index).left.expect("分支必须有左子节点");
        let right = self.node(index).right.expect("分支必须有右子节点");
        let factor = self.node(right).height - self.node(left).height;
        if factor > 1 {
            self.rotate_left(index, left, right)
        } else if factor < -1 {
            self.rotate_right(index, left, right)
        } else {
            index
        }
    }

    fn rotate_left(&mut self, root: usize, left: usize, promoted: usize) -> usize {
        let first = self.node(promoted).left.expect("旋转分支必须有左子节点");
        let second = self.node(promoted).right.expect("旋转分支必须有右子节点");
        let parent = self.node(root).parent;
        self.replace_parent_link(parent, root, promoted);
        self.node_mut(promoted).parent = parent;
        self.node_mut(promoted).left = Some(root);
        self.node_mut(root).parent = Some(promoted);
        let (outer, inner) = if self.node(first).height > self.node(second).height {
            (first, second)
        } else {
            (second, first)
        };
        self.node_mut(promoted).right = Some(outer);
        self.node_mut(outer).parent = Some(promoted);
        self.node_mut(root).right = Some(inner);
        self.node_mut(inner).parent = Some(root);
        debug_assert_eq!(self.node(root).left, Some(left));
        self.recompute(root);
        self.recompute(promoted);
        promoted
    }

    fn rotate_right(&mut self, root: usize, promoted: usize, right: usize) -> usize {
        let first = self.node(promoted).left.expect("旋转分支必须有左子节点");
        let second = self.node(promoted).right.expect("旋转分支必须有右子节点");
        let parent = self.node(root).parent;
        self.replace_parent_link(parent, root, promoted);
        self.node_mut(promoted).parent = parent;
        self.node_mut(promoted).right = Some(root);
        self.node_mut(root).parent = Some(promoted);
        let (outer, inner) = if self.node(first).height > self.node(second).height {
            (first, second)
        } else {
            (second, first)
        };
        self.node_mut(promoted).left = Some(outer);
        self.node_mut(outer).parent = Some(promoted);
        self.node_mut(root).left = Some(inner);
        self.node_mut(inner).parent = Some(root);
        debug_assert_eq!(self.node(root).right, Some(right));
        self.recompute(root);
        self.recompute(promoted);
        promoted
    }

    fn replace_parent_link(&mut self, parent: Option<usize>, old: usize, new: usize) {
        if let Some(parent) = parent {
            if self.node(parent).left == Some(old) {
                self.node_mut(parent).left = Some(new);
            } else {
                debug_assert_eq!(self.node(parent).right, Some(old));
                self.node_mut(parent).right = Some(new);
            }
        } else {
            self.root = Some(new);
        }
    }

    pub(super) fn recompute(&mut self, index: usize) {
        if self.node(index).is_leaf() {
            return;
        }
        let left = self.node(index).left.expect("分支必须有左子节点");
        let right = self.node(index).right.expect("分支必须有右子节点");
        let bounds = self.node(left).bounds.union(&self.node(right).bounds);
        let height = 1 + self.node(left).height.max(self.node(right).height);
        self.node_mut(index).bounds = bounds;
        self.node_mut(index).height = height;
    }
}
