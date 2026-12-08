use alloc::vec::Vec;
use rcmg_scalar::Interval64;

use super::types::IntervalTreeNode;

pub(super) fn hierarchy<I>(entries: &[(I, Interval64)]) -> (Vec<IntervalTreeNode>, Option<usize>) {
    // 桶数取决于重叠程度；全重叠时只有一个节点，不能按输入数预留所有节点。
    let mut nodes = Vec::new();
    let mut indices = (0..entries.len()).collect::<Vec<_>>();
    let midpoints = entries
        .iter()
        .map(|entry| entry.1.midpoint())
        .collect::<Vec<_>>();
    let root = build_node(&mut indices, entries, &midpoints, &mut nodes);
    (nodes, root)
}

fn build_node<I>(
    indices: &mut [usize],
    entries: &[(I, Interval64)],
    midpoints: &[f64],
    nodes: &mut Vec<IntervalTreeNode>,
) -> Option<usize> {
    if indices.is_empty() {
        return None;
    }
    // 只选择中位数，不在每层完整排序；原条目不动，临时序号表原地三向分区。
    let middle = indices.len() / 2;
    indices.select_nth_unstable_by(middle, |a, b| midpoints[*a].total_cmp(&midpoints[*b]));
    let center = midpoints[indices[middle]];
    let (mut left_end, mut cursor, mut right_start) = (0, 0, indices.len());
    let mut hull = entries[indices[0]].1;
    while cursor < right_start {
        let interval = entries[indices[cursor]].1;
        hull = hull.hull(interval);
        if interval.upper() < center {
            indices.swap(left_end, cursor);
            left_end += 1;
            cursor += 1;
        } else if interval.lower() > center {
            right_start -= 1;
            indices.swap(cursor, right_start);
        } else {
            cursor += 1;
        }
    }
    let mut by_lower = indices[left_end..right_start].to_vec();
    by_lower.sort_by(|left, right| {
        entries[*left]
            .1
            .lower()
            .total_cmp(&entries[*right].1.lower())
    });
    let mut by_upper = indices[left_end..right_start].to_vec();
    by_upper.sort_by(|left, right| {
        entries[*right]
            .1
            .upper()
            .total_cmp(&entries[*left].1.upper())
    });
    let left = build_node(&mut indices[..left_end], entries, midpoints, nodes);
    let right = build_node(&mut indices[right_start..], entries, midpoints, nodes);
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
