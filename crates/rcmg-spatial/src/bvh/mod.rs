//! 统一 BVH 空间索引。
//!
//! 本模块只拥有空间层次、构建策略和通用查询，不包含碰撞、网格或 CAD 语义。

mod builder;
mod capacity;
mod index;
mod query;
mod types;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

pub use index::{BvhIndex, BvhIndexError, SpatialPrimitive};
pub use types::{BVHNode, BvhBuildOptions, BvhBuildStrategy};

/// 基于 AABB 的不可变拓扑 BVH，可通过 `refit` 更新包围盒。
#[derive(Debug, Clone)]
pub struct BVH {
    nodes: Vec<BVHNode>,
    primitive_aabbs: Vec<AABB>,
    options: BvhBuildOptions,
    // 全输入有限有序资格只在构建/refit检查一次；新有界查询不逐次全扫表。
    finite_bounds: bool,
}

impl BVH {
    /// 使用默认 SAH 策略构建 BVH。
    pub fn build(aabbs: &[AABB]) -> Self {
        Self::build_with_options(aabbs, BvhBuildOptions::default())
    }

    /// 使用显式策略构建 BVH。
    pub fn build_with_options(aabbs: &[AABB], options: BvhBuildOptions) -> Self {
        let options = options.normalized();
        let (nodes, strategy) = builder::build_nodes(aabbs, options);
        Self {
            nodes,
            primitive_aabbs: aabbs.to_vec(),
            finite_bounds: aabbs
                .iter()
                .all(|b| crate::query_work::validate_bounds(b).is_ok()),
            options: BvhBuildOptions {
                strategy,
                ..options
            },
        }
    }

    /// 在拓扑不变时更新所有节点包围盒，适用于装配运动和动态场景。
    pub fn refit(&mut self, aabbs: &[AABB]) -> bool {
        if aabbs.len() != self.primitive_aabbs.len() {
            return false;
        }
        self.finite_bounds = aabbs
            .iter()
            .all(|b| crate::query_work::validate_bounds(b).is_ok());
        self.primitive_aabbs.clone_from_slice(aabbs);
        for index in (0..self.nodes.len()).rev() {
            let updated = match &self.nodes[index] {
                BVHNode::Leaf {
                    primitive_indices, ..
                } => bounds_for_indices(aabbs, primitive_indices),
                BVHNode::Internal { left, right, .. } => {
                    self.nodes[*left].aabb().union(self.nodes[*right].aabb())
                }
            };
            self.nodes[index].set_aabb(updated);
        }
        true
    }

    /// 查询与包围盒相交的 primitive index。
    pub fn query_intersections(&self, query: &AABB) -> Vec<usize> {
        query::overlap(self, query)
    }

    /// 有界重叠查询；预算只计实际节点/叶候选，失败不返回部分列表。
    pub fn query_intersections_budgeted(
        &self,
        query: &AABB,
        budget: &mut crate::query_work::SpatialQueryBudget,
    ) -> Result<Vec<usize>, crate::query_work::SpatialQueryWorkError> {
        query::overlap_budgeted(self, query, budget)
    }
    /// 查询射线穿过的 primitive index。
    pub fn traverse_ray(&self, origin: XYZ<f32>, direction: XYZ<f32>) -> Vec<usize> {
        query::ray(self, origin, direction)
    }

    /// 按包围盒距离从近到远返回指定半径内的候选 primitive。
    pub fn query_nearest(&self, point: &XYZ<f32>, max_distance: f32) -> Vec<usize> {
        query::nearest(self, point, max_distance)
    }

    /// 双树遍历，返回两棵树中包围盒相交的 primitive 对。
    pub fn query_pairs(&self, other: &Self) -> Vec<(usize, usize)> {
        query::pairs(self, other)
    }

    /// 查询树内部的候选对，移除自身配对和对称重复项。
    pub fn query_self_pairs(&self) -> Vec<(usize, usize)> {
        let mut pairs = query::pairs(self, self);
        pairs.retain(|(left, right)| left < right);
        pairs
    }

    /// 节点只读视图，供高级遍历器和兼容层使用。
    pub fn nodes(&self) -> &[BVHNode] {
        &self.nodes
    }

    /// 根节点包围盒。
    pub fn root_aabb(&self) -> Option<&AABB> {
        self.nodes.first().map(BVHNode::aabb)
    }

    /// 节点数量。
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// primitive 数量。
    pub fn primitive_count(&self) -> usize {
        self.primitive_aabbs.len()
    }

    /// 当前构建选项。
    pub fn options(&self) -> BvhBuildOptions {
        self.options
    }
}

fn bounds_for_indices(aabbs: &[AABB], indices: &[usize]) -> AABB {
    indices
        .iter()
        .fold(AABB::EMPTY, |bounds, index| bounds.union(&aabbs[*index]))
}
