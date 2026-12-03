use alloc::vec::Vec;
use rcmg_geometry::AABB;

use super::{SweptBvhIndex, TimeInterval};

pub(super) fn window<'a, I: Ord + Clone>(
    index: &'a SweptBvhIndex<I>,
    interval: TimeInterval,
    bounds: &AABB,
) -> Vec<&'a I> {
    index
        .bvh
        .query_intersections(bounds)
        .into_iter()
        .filter_map(|primitive| {
            let entry = &index.entries[primitive];
            entry
                .motion
                .interval
                .overlaps(interval)
                .then_some(&entry.id)
        })
        .collect()
}

pub(super) fn pairs<I: Ord + Clone>(
    index: &SweptBvhIndex<I>,
    interval: TimeInterval,
) -> Vec<(&I, &I)> {
    index
        .bvh
        .query_self_pairs()
        .into_iter()
        .filter_map(|(left, right)| {
            let left = &index.entries[left];
            let right = &index.entries[right];
            (left.motion.interval.overlaps(interval)
                && right.motion.interval.overlaps(interval)
                && left.motion.interval.overlaps(right.motion.interval))
            .then_some((&left.id, &right.id))
        })
        .collect()
}
