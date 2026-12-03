//! 叶子边界复用的保守三维候选索引。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_spatial::{PackedRTree, PackedRTreeOptions};
use rcmg_topo::{BRepTopology, CurveGeometry};

use super::BoundaryOccurrence;
use crate::exact_face_bounds::curve_bounds_aabb;

/// 将空间粗筛与精确重合认证解耦；索引失败或无法求界的曲线始终保守回退。
pub(super) struct BoundaryCandidateIndex {
    boundary_count: usize,
    indexed: Option<PackedRTree<usize>>,
    unbounded: Vec<usize>,
}

impl BoundaryCandidateIndex {
    /// 为当前叶子边界快照建立不可变 Packed R-Tree。
    pub(super) fn build(
        topology: &BRepTopology,
        boundaries: &[BoundaryOccurrence],
    ) -> Self {
        let mut bounded = Vec::with_capacity(boundaries.len());
        let mut unbounded = Vec::new();
        for (index, boundary) in boundaries.iter().enumerate() {
            let bounds = topology
                .edges
                .get(boundary.edge_id.0)
                .and_then(|edge| curve_bounds_aabb(&edge.curve, boundary.parameter_range));
            match bounds {
                Some(bounds) => bounded.push((index, bounds)),
                None => unbounded.push(index),
            }
        }
        let indexed = if bounded.is_empty() {
            None
        } else {
            PackedRTree::build(bounded, PackedRTreeOptions::default()).ok()
        };
        Self {
            boundary_count: boundaries.len(),
            indexed,
            unbounded,
        }
    }

    /// 返回包围盒可能在容差内相交的边界索引；结果稳定排序且不重复。
    pub(super) fn query(
        &self,
        curve: &CurveGeometry,
        range: (f32, f32),
        tolerance: f32,
    ) -> Vec<usize> {
        let Some(bounds) = curve_bounds_aabb(curve, range) else {
            return (0..self.boundary_count).collect();
        };
        let Some(indexed) = self.indexed.as_ref() else {
            return (0..self.boundary_count).collect();
        };
        let mut candidates = indexed
            .query_aabb(&bounds.expand(tolerance.max(0.0)))
            .into_iter()
            .copied()
            .collect::<Vec<_>>();
        candidates.extend(self.unbounded.iter().copied());
        candidates.sort_unstable();
        candidates.dedup();
        candidates
    }
}
