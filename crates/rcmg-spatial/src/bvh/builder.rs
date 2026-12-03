use alloc::vec::Vec;
use core::cmp::Ordering;
use rcmg_geometry::AABB;

use super::{BVHNode, BvhBuildOptions, BvhBuildStrategy};
use crate::{MortonQuantizer3, order_points_by_morton};

pub(crate) fn build_nodes(
    aabbs: &[AABB],
    options: BvhBuildOptions,
) -> (Vec<BVHNode>, BvhBuildStrategy) {
    if aabbs.is_empty() {
        return (Vec::new(), options.strategy);
    }
    if options.strategy == BvhBuildStrategy::LinearMorton {
        if let Some(nodes) = build_linear_morton(aabbs, options.max_leaf_size) {
            return (nodes, BvhBuildStrategy::LinearMorton);
        }
        let fallback = BvhBuildOptions {
            strategy: BvhBuildStrategy::Median,
            ..options
        };
        return (build_top_down(aabbs, fallback), BvhBuildStrategy::Median);
    }
    (build_top_down(aabbs, options), options.strategy)
}

fn build_top_down(aabbs: &[AABB], options: BvhBuildOptions) -> Vec<BVHNode> {
    let mut nodes = Vec::with_capacity(aabbs.len().saturating_mul(2).saturating_sub(1));
    let mut indices = (0..aabbs.len()).collect::<Vec<_>>();
    // SAH允许真实不均衡分割，但不能形成与输入数等深的递归链。
    let sah_levels = 2 * (usize::BITS - (aabbs.len() - 1).leading_zeros()) as usize;
    build_recursive(aabbs, &mut indices, options, sah_levels, &mut nodes);
    nodes
}

fn build_linear_morton(aabbs: &[AABB], max_leaf_size: usize) -> Option<Vec<BVHNode>> {
    let scene_bounds = bounds_of(aabbs, &(0..aabbs.len()).collect::<Vec<_>>());
    let quantizer = MortonQuantizer3::new(scene_bounds, 21).ok()?;
    let ordered = order_points_by_morton(
        &quantizer,
        aabbs
            .iter()
            .enumerate()
            .map(|(index, bounds)| (index, bounds.center())),
    )
    .ok()?;
    let entries = ordered
        .into_iter()
        .map(|entry| (entry.code.value(), entry.id))
        .collect::<Vec<_>>();
    let mut nodes = Vec::with_capacity(aabbs.len().saturating_mul(2).saturating_sub(1));
    build_morton_recursive(aabbs, &entries, max_leaf_size, &mut nodes);
    Some(nodes)
}

fn build_morton_recursive(
    aabbs: &[AABB],
    entries: &[(u64, usize)],
    max_leaf_size: usize,
    nodes: &mut Vec<BVHNode>,
) -> usize {
    if entries.len() <= max_leaf_size {
        let primitive_indices = entries.iter().map(|entry| entry.1).collect::<Vec<_>>();
        let aabb = bounds_of(aabbs, &primitive_indices);
        let node_index = nodes.len();
        nodes.push(BVHNode::Leaf {
            aabb,
            primitive_indices,
        });
        return node_index;
    }
    let node_index = nodes.len();
    nodes.push(BVHNode::Leaf {
        aabb: AABB::EMPTY,
        primitive_indices: Vec::new(),
    });
    let split = morton_split(entries).clamp(1, entries.len() - 1);
    let left = build_morton_recursive(aabbs, &entries[..split], max_leaf_size, nodes);
    let right = build_morton_recursive(aabbs, &entries[split..], max_leaf_size, nodes);
    let aabb = nodes[left].aabb().union(nodes[right].aabb());
    nodes[node_index] = BVHNode::Internal { aabb, left, right };
    node_index
}

fn morton_split(entries: &[(u64, usize)]) -> usize {
    let first = entries[0].0;
    let last = entries[entries.len() - 1].0;
    if first == last {
        return entries.len() / 2;
    }
    let highest_differing_bit = 63 - (first ^ last).leading_zeros();
    let mask = 1_u64 << highest_differing_bit;
    let first_partition = first & mask;
    entries.partition_point(|entry| entry.0 & mask == first_partition)
}

fn build_recursive(
    aabbs: &[AABB],
    indices: &mut [usize],
    options: BvhBuildOptions,
    sah_levels: usize,
    nodes: &mut Vec<BVHNode>,
) -> usize {
    let bounds = bounds_of(aabbs, indices);
    if indices.len() <= options.max_leaf_size {
        let node_index = nodes.len();
        nodes.push(BVHNode::Leaf {
            aabb: bounds,
            primitive_indices: indices.to_vec(),
        });
        return node_index;
    }

    let split = match options.strategy {
        BvhBuildStrategy::SurfaceAreaHeuristic if sah_levels > 0 => {
            sah_partition(aabbs, indices, &bounds)
        }
        _ => median_partition(aabbs, indices, &bounds),
    };
    let split = split.clamp(1, indices.len() - 1);
    let node_index = nodes.len();
    nodes.push(BVHNode::Leaf {
        aabb: bounds,
        primitive_indices: Vec::new(),
    });
    let (left_indices, right_indices) = indices.split_at_mut(split);
    let remaining = sah_levels.saturating_sub(1);
    let left = build_recursive(aabbs, left_indices, options, remaining, nodes);
    let right = build_recursive(aabbs, right_indices, options, remaining, nodes);
    nodes[node_index] = BVHNode::Internal {
        aabb: bounds,
        left,
        right,
    };
    node_index
}

fn sah_partition(aabbs: &[AABB], indices: &mut [usize], bounds: &AABB) -> usize {
    let area = bounds.surface_area();
    let leaf_cost = area * indices.len() as f32;
    // 点/共线盒没有SAH概率度量；溢出代价也不能当作有效分割证书。
    // 仍遵守max_leaf_size，故复用原中位数，而不是放入无限大的叶。
    if !area.is_finite() || area <= 0.0 || !leaf_cost.is_finite() {
        return median_partition(aabbs, indices, bounds);
    }
    let mut best: Option<(f32, usize, usize)> = None;
    for axis in 0..3 {
        let mut ordered = indices.to_vec();
        sort_by_axis(aabbs, &mut ordered, axis);
        let suffix = suffix_bounds(aabbs, &ordered);
        let mut left = AABB::EMPTY;
        for split in 1..ordered.len() {
            left = left.union(&aabbs[ordered[split - 1]]);
            let cost = left.surface_area() * split as f32
                + suffix[split].surface_area() * (ordered.len() - split) as f32;
            if cost.is_finite()
                && best.as_ref().is_none_or(|current| {
                    cost.total_cmp(&current.0) == Ordering::Less
                        || (cost == current.0 && (axis, split) < (current.1, current.2))
                })
            {
                // 每个候选只保存标量；不在每个split复制整份primitive索引。
                best = Some((cost, axis, split));
            }
        }
    }
    let Some((cost, axis, split)) = best else {
        return median_partition(aabbs, indices, bounds);
    };
    if cost >= leaf_cost {
        return median_partition(aabbs, indices, bounds);
    }
    // 原轴排序和primitive索引tie不变，只为最终获胜轴排序一次。
    sort_by_axis(aabbs, indices, axis);
    split
}

fn median_partition(aabbs: &[AABB], indices: &mut [usize], bounds: &AABB) -> usize {
    sort_by_axis(aabbs, indices, longest_axis(bounds));
    indices.len() / 2
}

fn sort_by_axis(aabbs: &[AABB], indices: &mut [usize], axis: usize) {
    indices.sort_by(|left, right| {
        coordinate(aabbs[*left].center(), axis)
            .total_cmp(&coordinate(aabbs[*right].center(), axis))
            .then_with(|| left.cmp(right))
    });
}

fn bounds_of(aabbs: &[AABB], indices: &[usize]) -> AABB {
    indices
        .iter()
        .fold(AABB::EMPTY, |bounds, index| bounds.union(&aabbs[*index]))
}

fn suffix_bounds(aabbs: &[AABB], indices: &[usize]) -> Vec<AABB> {
    let mut suffix = alloc::vec![AABB::EMPTY; indices.len()];
    let mut bounds = AABB::EMPTY;
    for index in (0..indices.len()).rev() {
        bounds = bounds.union(&aabbs[indices[index]]);
        suffix[index] = bounds;
    }
    suffix
}

fn longest_axis(bounds: &AABB) -> usize {
    let size = bounds.size();
    if size.x >= size.y && size.x >= size.z {
        0
    } else if size.y >= size.z {
        1
    } else {
        2
    }
}

fn coordinate(point: rcmg_core::XYZ<f32>, axis: usize) -> f32 {
    match axis {
        0 => point.x,
        1 => point.y,
        _ => point.z,
    }
}

#[cfg(test)]
mod tests;
