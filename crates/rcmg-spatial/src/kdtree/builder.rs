use alloc::{boxed::Box, vec::Vec};

use super::{KdEntry, KdPoint, types::KDNode};

pub(crate) fn build_balanced<T, P: KdPoint>(
    mut entries: Vec<KdEntry<T, P>>,
    depth: usize,
) -> Option<Box<KDNode<T, P>>> {
    if entries.is_empty() {
        return None;
    }
    let axis = depth % P::DIMENSIONS;
    entries.sort_by(|left, right| {
        left.point
            .coordinate(axis)
            .total_cmp(&right.point.coordinate(axis))
    });
    let median = entries.len() / 2;
    let right_entries = entries.split_off(median + 1);
    let entry = entries.pop().expect("中位数条目必须存在");
    let mut node = KDNode::new(entry, axis);
    node.left = build_balanced(entries, depth + 1);
    node.right = build_balanced(right_entries, depth + 1);
    Some(Box::new(node))
}

pub(crate) fn insert<T, P: KdPoint>(
    node: &mut Option<Box<KDNode<T, P>>>,
    entry: KdEntry<T, P>,
    depth: usize,
) {
    let axis = depth % P::DIMENSIONS;
    match node {
        None => *node = Some(Box::new(KDNode::new(entry, axis))),
        Some(current) => {
            if entry.point.coordinate(axis) < current.entry.point.coordinate(axis) {
                insert(&mut current.left, entry, depth + 1);
            } else {
                insert(&mut current.right, entry, depth + 1);
            }
        }
    }
}

pub(crate) fn drain<T, P>(node: Option<Box<KDNode<T, P>>>, entries: &mut Vec<KdEntry<T, P>>) {
    let Some(node) = node else {
        return;
    };
    let KDNode {
        entry, left, right, ..
    } = *node;
    drain(left, entries);
    entries.push(entry);
    drain(right, entries);
}
