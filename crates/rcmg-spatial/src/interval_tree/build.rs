use alloc::vec::Vec;
use rcmg_scalar::Interval64;

use super::types::IntervalTreeNode;

pub(super) fn hierarchy<I>(entries: &[(I, Interval64)]) -> (Vec<IntervalTreeNode>, Option<usize>) {
    let mut nodes = Vec::new();
    let indices = (0..entries.len()).collect::<Vec<_>>();
    let root = build_node(&indices, entries, &mut nodes);
    (nodes, root)
}

fn build_node<I>(
    indices: &[usize],
    entries: &[(I, Interval64)],
    nodes: &mut Vec<IntervalTreeNode>,
) -> Option<usize> {
    if indices.is_empty() {
        return None;
    }
    let mut midpoints = indices
        .iter()
        .map(|index| entries[*index].1.midpoint())
        .collect::<Vec<_>>();
    midpoints.sort_by(f64::total_cmp);
    let center = midpoints[midpoints.len() / 2];
    let mut left_indices = Vec::new();
    let mut right_indices = Vec::new();
    let mut overlap = Vec::new();
    for index in indices {
        let interval = entries[*index].1;
        if interval.upper() < center {
            left_indices.push(*index);
        } else if interval.lower() > center {
            right_indices.push(*index);
        } else {
            overlap.push(*index);
        }
    }
    let mut by_lower = overlap.clone();
    by_lower.sort_by(|left, right| {
        entries[*left]
            .1
            .lower()
            .total_cmp(&entries[*right].1.lower())
    });
    let mut by_upper = overlap;
    by_upper.sort_by(|left, right| {
        entries[*right]
            .1
            .upper()
            .total_cmp(&entries[*left].1.upper())
    });
    let hull = indices[1..]
        .iter()
        .fold(entries[indices[0]].1, |hull, index| {
            hull.hull(entries[*index].1)
        });
    let left = build_node(&left_indices, entries, nodes);
    let right = build_node(&right_indices, entries, nodes);
    let index = nodes.len();
    nodes.push(IntervalTreeNode {
        center,
        hull,
        by_lower,
        by_upper,
        left,
        right,
    });
    Some(index)
}
