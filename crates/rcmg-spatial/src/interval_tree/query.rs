use alloc::vec::Vec;
use rcmg_scalar::Interval64;

use super::IntervalTree;

pub(super) fn point<I: Ord>(tree: &IntervalTree<I>, parameter: f64) -> Vec<&I> {
    if parameter.is_nan() {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut current = tree.root;
    while let Some(index) = current {
        let node = &tree.nodes[index];
        if !node.hull.contains(parameter) {
            break;
        }
        if parameter < node.center {
            for entry in &node.by_lower {
                if tree.entries[*entry].1.lower() > parameter {
                    break;
                }
                result.push(&tree.entries[*entry].0);
            }
            current = node.left;
        } else if parameter > node.center {
            for entry in &node.by_upper {
                if tree.entries[*entry].1.upper() < parameter {
                    break;
                }
                result.push(&tree.entries[*entry].0);
            }
            current = node.right;
        } else {
            result.extend(node.by_lower.iter().map(|entry| &tree.entries[*entry].0));
            break;
        }
    }
    result.sort_unstable();
    result
}

pub(super) fn overlap<I: Ord>(tree: &IntervalTree<I>, query: Interval64) -> Vec<&I> {
    let mut result = Vec::new();
    let mut stack = tree.root.into_iter().collect::<Vec<_>>();
    while let Some(index) = stack.pop() {
        let node = &tree.nodes[index];
        if node.hull.intersection(query).is_none() {
            continue;
        }
        result.extend(node.by_lower.iter().filter_map(|entry| {
            tree.entries[*entry]
                .1
                .intersection(query)
                .is_some()
                .then_some(&tree.entries[*entry].0)
        }));
        if let Some(left) = node.left {
            stack.push(left);
        }
        if let Some(right) = node.right {
            stack.push(right);
        }
    }
    result.sort_unstable();
    result
}
