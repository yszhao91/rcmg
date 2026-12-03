use alloc::vec::Vec;
use rcmg_geometry::{Box2, Point2};

use super::node::QuadtreeNode;

pub(super) fn range<'a, I: Ord>(
    nodes: &'a [QuadtreeNode<I>],
    root: usize,
    entries: &'a alloc::collections::BTreeMap<I, Box2>,
    bounds: &Box2,
) -> Vec<&'a I> {
    let mut result = Vec::new();
    let mut stack = if nodes.is_empty() {
        Vec::new()
    } else {
        alloc::vec![root]
    };
    while let Some(index) = stack.pop() {
        let node = &nodes[index];
        if !node.loose_bounds.intersects(bounds) {
            continue;
        }
        result.extend(node.entries.iter().filter(|id| {
            entries
                .get(*id)
                .is_some_and(|entry| entry.intersects(bounds))
        }));
        if let Some(children) = node.children {
            stack.extend(children);
        }
    }
    result.sort_unstable();
    result.dedup();
    result
}

pub(super) fn point<'a, I: Ord>(
    nodes: &'a [QuadtreeNode<I>],
    root: usize,
    entries: &'a alloc::collections::BTreeMap<I, Box2>,
    point: Point2,
) -> Vec<&'a I> {
    let bounds = Box2::new(point, point);
    range(nodes, root, entries, &bounds)
}
