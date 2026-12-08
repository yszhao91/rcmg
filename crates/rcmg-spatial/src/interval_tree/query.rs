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
    overlap_with(tree, query, &mut |_| Ok::<_, core::convert::Infallible>(()))
        .expect("无预算回调不会失败")
}
pub(super) fn overlap_with<'a, I: Ord, E>(
    tree: &'a IntervalTree<I>,
    query: Interval64,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<&'a I>, E> {
    let mut result = Vec::new();
    let complete = visit_overlap_with(tree, query, work, &mut |id| {
        result.push(id);
        core::ops::ControlFlow::<core::convert::Infallible>::Continue(())
    })?;
    match complete {
        core::ops::ControlFlow::Continue(()) => {}
        core::ops::ControlFlow::Break(never) => match never {},
    }
    result.sort_unstable();
    Ok(result)
}
pub(super) fn visit_overlap_with<'a, I: Ord, E, B>(
    tree: &'a IntervalTree<I>,
    query: Interval64,
    work: &mut impl FnMut(usize) -> Result<(), E>,
    visit: &mut impl FnMut(&'a I) -> core::ops::ControlFlow<B>,
) -> Result<core::ops::ControlFlow<B>, E> {
    // 中位数分区使每个子树至多容纳父节点一半条目，深度不超过usize位数。
    // 闭区间中点位于原区间内，中心桶至少一项；固定栈只替代遍历临时分配，不截断查询。
    let mut stack = [0; usize::BITS as usize];
    let mut size = usize::from(tree.root.is_some());
    if let Some(root) = tree.root {
        stack[0] = root;
    }
    while size > 0 {
        size -= 1;
        let index = stack[size];
        work(1)?;
        let node = &tree.nodes[index];
        if node.hull.intersection(query).is_none() {
            continue;
        }
        let right_side = query.lower() > node.center;
        let entries = if right_side {
            &node.by_upper
        } else {
            &node.by_lower
        };
        for &entry in entries {
            work(1)?;
            let (id, interval) = &tree.entries[entry];
            if (right_side && interval.upper() < query.lower())
                || (!right_side && interval.lower() > query.upper())
            {
                break;
            }
            if interval.upper() >= query.lower()
                && let core::ops::ControlFlow::Break(value) = visit(id)
            {
                return Ok(core::ops::ControlFlow::Break(value));
            }
        }
        if query.lower() <= node.center
            && let Some(left) = node.left
        {
            stack[size] = left;
            size += 1;
        }
        if query.upper() >= node.center
            && let Some(right) = node.right
        {
            stack[size] = right;
            size += 1;
        }
    }
    Ok(core::ops::ControlFlow::Continue(()))
}
