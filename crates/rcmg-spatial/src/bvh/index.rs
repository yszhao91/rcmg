use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use super::{BVH, BvhBuildOptions};

/// 可由通用 BVH 索引的领域 primitive。
pub trait SpatialPrimitive {
    type Id: Clone;

    /// 返回领域稳定标识，不把业务对象存入 BVH 节点。
    fn spatial_id(&self) -> Self::Id;

    /// 返回世界空间包围盒。
    fn spatial_bounds(&self) -> AABB;
}

/// BVH 类型化索引错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BvhIndexError {
    BoundsCountMismatch {
        expected: usize,
        actual: usize,
    },
    /// 构造超出调用方显式条目额度。
    PrimitiveBudget {
        requested: usize,
        maximum: usize,
    },
    /// 指定输入包围盒不满足有限/有序合同。
    InvalidBounds {
        index: usize,
        error: rcmg_geometry::AabbInputError,
    },
    /// 射线原点/方向必须有限，方向不能全零；不要求单位长度。
    InvalidRay,
}

impl fmt::Display for BvhIndexError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PrimitiveBudget { requested, maximum } => {
                write!(formatter, "包围盒数{requested}超过索引预算{maximum}")
            }
            Self::InvalidBounds { index, error } => write!(formatter, "BVH输入{index}: {error}"),
            Self::InvalidRay => formatter.write_str("空间射线原点和方向必须有限且方向非零"),
            Self::BoundsCountMismatch { expected, actual } => write!(
                formatter,
                "BVH refit 包围盒数量不匹配：期望 {expected}，实际 {actual}"
            ),
        }
    }
}
impl core::error::Error for BvhIndexError {
    fn source(&self) -> Option<&(dyn core::error::Error + 'static)> {
        match self {
            Self::InvalidBounds { error, .. } => Some(error),
            _ => None,
        }
    }
}

/// 将通用 BVH primitive index 映射到领域稳定 ID 的薄门面。
#[derive(Debug, Clone)]
pub struct BvhIndex<I> {
    tree: BVH,
    ids: Vec<I>,
}

impl<I> BvhIndex<I> {
    /// 从稳定 ID 与包围盒构建索引。
    pub fn build(entries: impl IntoIterator<Item = (I, AABB)>) -> Self {
        Self::build_with_options(entries, BvhBuildOptions::default())
    }

    /// 从稳定 ID、包围盒和显式构建选项构建索引。
    pub fn build_with_options(
        entries: impl IntoIterator<Item = (I, AABB)>,
        options: BvhBuildOptions,
    ) -> Self {
        let (ids, bounds): (Vec<_>, Vec<_>) = entries.into_iter().unzip();
        Self {
            tree: BVH::build_with_options(&bounds, options),
            ids,
        }
    }

    /// 从领域 primitive 构建类型化索引。
    pub fn from_primitives<P>(primitives: &[P], options: BvhBuildOptions) -> Self
    where
        P: SpatialPrimitive<Id = I>,
    {
        Self::build_with_options(
            primitives
                .iter()
                .map(|primitive| (primitive.spatial_id(), primitive.spatial_bounds())),
            options,
        )
    }

    /// 在稳定 ID 顺序不变时更新包围盒。
    pub fn refit(&mut self, bounds: &[AABB]) -> Result<(), BvhIndexError> {
        if self.tree.refit(bounds) {
            Ok(())
        } else {
            Err(BvhIndexError::BoundsCountMismatch {
                expected: self.ids.len(),
                actual: bounds.len(),
            })
        }
    }

    /// 按稳定 ID 计算新包围盒并执行 refit。
    pub fn refit_with(&mut self, mut bounds_of: impl FnMut(&I) -> AABB) {
        let bounds = self.ids.iter().map(&mut bounds_of).collect::<Vec<_>>();
        let updated = self.tree.refit(&bounds);
        debug_assert!(updated, "类型化 BVH 的 ID 与内部 primitive 数量必须一致");
    }

    /// 保守叶候选的领域ID；原始盒精确重叠使用query_aabb_intersections。
    pub fn query_intersections(&self, bounds: &AABB) -> Vec<&I> {
        self.map_indices(self.tree.query_intersections(bounds))
    }

    /// 精确原始盒重叠，返回借用的原领域ID；结果仍按输入序号排序。
    pub fn query_aabb_intersections(
        &self,
        bounds: &AABB,
    ) -> Result<Vec<&I>, crate::query_work::SpatialQueryWorkError> {
        Ok(self.map_indices(self.tree.query_aabb_intersections(bounds)?))
    }

    /// 原类型化ID映射复用同一有界BVH，完整输入数不作为查询上限。
    pub fn query_intersections_budgeted<'a>(
        &'a self,
        bounds: &AABB,
        budget: &mut crate::query_work::SpatialQueryBudget,
    ) -> Result<Vec<&'a I>, crate::query_work::SpatialQueryWorkError> {
        Ok(self.map_indices(self.tree.query_intersections_budgeted(bounds, budget)?))
    }
    /// 查询射线穿过的领域 ID。
    pub fn query_ray(&self, origin: XYZ<f32>, direction: XYZ<f32>) -> Vec<&I> {
        self.map_indices(self.tree.traverse_ray(origin, direction))
    }

    /// 查询指定距离内的领域 ID，顺序由近到远。
    pub fn query_nearest(&self, point: &XYZ<f32>, max_distance: f32) -> Vec<&I> {
        self.map_indices(self.tree.query_nearest(point, max_distance))
    }

    /// 双树查询，返回两个领域索引之间的候选 ID 对。
    pub fn query_pairs<'a, J>(&'a self, other: &'a BvhIndex<J>) -> Vec<(&'a I, &'a J)> {
        self.tree
            .query_pairs(&other.tree)
            .into_iter()
            .map(|(left, right)| (&self.ids[left], &other.ids[right]))
            .collect()
    }

    /// 同一索引内部查询，移除自身配对和对称重复项。
    pub fn query_self_pairs(&self) -> Vec<(&I, &I)> {
        self.tree
            .query_self_pairs()
            .into_iter()
            .map(|(left, right)| (&self.ids[left], &self.ids[right]))
            .collect()
    }

    /// 索引条目数量。
    pub fn len(&self) -> usize {
        self.ids.len()
    }

    /// 原树及稳定ID表真实堆容量，不包含调用方的领域载荷。
    pub fn capacity_bytes(&self) -> u64 {
        self.tree
            .capacity_bytes()
            .saturating_add(self.ids.capacity() as u64 * core::mem::size_of::<I>() as u64)
    }

    /// 索引是否为空。
    pub fn is_empty(&self) -> bool {
        self.ids.is_empty()
    }

    /// 底层通用 BVH 的只读视图。
    pub fn tree(&self) -> &BVH {
        &self.tree
    }

    fn map_indices(&self, indices: Vec<usize>) -> Vec<&I> {
        indices.into_iter().map(|index| &self.ids[index]).collect()
    }
}
