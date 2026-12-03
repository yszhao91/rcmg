//! 解析面对求交的保守空间宽相候选。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_spatial::{PackedRTree, PackedRTreeOptions};

use crate::exact_face_bounds::FaceBounds;

/// 为每个目标面返回稳定排序的工具面局部索引。
pub(super) fn candidate_tool_faces(
    target_bounds: &[Option<FaceBounds>],
    tool_bounds: &[Option<FaceBounds>],
    tolerance: f32,
) -> Vec<Vec<usize>> {
    let mut bounded_tools = Vec::new();
    let mut unbounded_tools = Vec::new();
    for (index, bounds) in tool_bounds.iter().copied().enumerate() {
        match bounds {
            Some(bounds) => bounded_tools.push((index, bounds.aabb())),
            None => unbounded_tools.push(index),
        }
    }
    let index = if bounded_tools.is_empty() {
        None
    } else {
        PackedRTree::build(bounded_tools, PackedRTreeOptions::default()).ok()
    };
    let all_tools = (0..tool_bounds.len()).collect::<Vec<_>>();
    target_bounds
        .iter()
        .copied()
        .map(|target| {
            let (Some(target), Some(index)) = (target, index.as_ref()) else {
                return all_tools.clone();
            };
            let mut candidates = index
                .query_aabb(&target.aabb().expand(tolerance.max(0.0)))
                .into_iter()
                .copied()
                .collect::<Vec<_>>();
            candidates.extend(unbounded_tools.iter().copied());
            candidates.sort_unstable();
            candidates.dedup();
            candidates
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use rcmg_core::XYZ;

    use super::*;

    #[test]
    fn broadphase_is_stable_and_keeps_unbounded_fallbacks() {
        let target = [Some(bounds(0.0, 1.0)), None];
        let tools = [Some(bounds(10.0, 11.0)), None, Some(bounds(0.5, 2.0))];

        let candidates = candidate_tool_faces(&target, &tools, 1.0e-6);

        assert_eq!(candidates[0], vec![1, 2]);
        assert_eq!(candidates[1], vec![0, 1, 2]);
    }

    fn bounds(minimum: f32, maximum: f32) -> FaceBounds {
        FaceBounds::from_min_max(
            XYZ::new(minimum, minimum, minimum),
            XYZ::new(maximum, maximum, maximum),
        )
    }
}
