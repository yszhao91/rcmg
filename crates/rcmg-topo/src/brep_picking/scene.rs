//! 多个 B-Rep 拾取 BLAS 之上的对象级场景索引。

use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_geometry::{AABB, ConvexVolume};
use rcmg_spatial::{
    AdaptiveBoundsIndex, AdaptiveBoundsOptions, SpatialOptimizationPriority, SpatialWorkloadProfile,
};

use super::{BRepPickError, SpatialQueryBudget};

/// TLAS 风格的对象级 B-Rep 拾取候选索引。
///
/// 该类型只保存稳定对象键和整体包围，不拥有二级 `BRepPickIndex`。调用方取得候选键
/// 后再进入对应 BLAS，因而对象缓存和子拓扑缓存可以独立失效。
#[derive(Debug, Clone)]
pub struct BRepPickSceneIndex<K: Ord + Clone + 'static> {
    index: Option<AdaptiveBoundsIndex<K>>,
    item_count: usize,
}

impl<K: Ord + Clone + 'static> BRepPickSceneIndex<K> {
    /// 从稳定对象键和保守模型空间包围构建不可变场景快照。
    pub fn build(items: impl IntoIterator<Item = (K, AABB)>) -> Result<Self, BRepPickError> {
        let entries = items.into_iter().collect::<Vec<_>>();
        let item_count = entries.len();
        let index = if entries.is_empty() {
            None
        } else {
            let profile = SpatialWorkloadProfile::static_bounds_ray(
                item_count,
                SpatialOptimizationPriority::QueryQuality,
            );
            Some(
                AdaptiveBoundsIndex::build(profile, entries, AdaptiveBoundsOptions::default())
                    .map_err(BRepPickError::Spatial)?,
            )
        };
        Ok(Self { index, item_count })
    }

    /// 借用原TLAS输入记录；多个领域共用一棵树时只重装配变化的域。
    pub fn entries(&self) -> impl Iterator<Item = (&K, &AABB)> {
        self.index.iter().flat_map(|index| index.entries())
    }

    /// 返回场景索引中的对象数量。
    pub const fn item_count(&self) -> usize {
        self.item_count
    }

    /// 返回有限射线穿过的对象候选键。
    pub fn query_ray(
        &self,
        origin: XYZ<f32>,
        direction: XYZ<f32>,
        maximum_distance: f32,
    ) -> Result<Vec<K>, BRepPickError> {
        let direction_length = direction.length();
        if !origin.x.is_finite()
            || !origin.y.is_finite()
            || !origin.z.is_finite()
            || !direction_length.is_finite()
            || direction_length <= 1.0e-12
            || !maximum_distance.is_finite()
            || maximum_distance <= 0.0
        {
            return Err(BRepPickError::InvalidInput("B-Rep 场景射线非法"));
        }
        let Some(index) = &self.index else {
            return Ok(Vec::new());
        };
        index
            .query_ray(origin, direction / direction_length, maximum_distance)
            .map(|items| items.into_iter().cloned().collect())
            .map_err(BRepPickError::Spatial)
    }

    /// 返回与有限凸选择体相交的对象候选键。
    pub fn query_volume(&self, volume: &ConvexVolume) -> Result<Vec<K>, BRepPickError> {
        let Some(index) = &self.index else {
            return Ok(Vec::new());
        };
        index
            .query_convex_volume(volume)
            .map(|items| items.into_iter().cloned().collect())
            .map_err(BRepPickError::Spatial)
    }
    /// 有界对象重叠候选；共享原TLAS及查询预算，不以全场景条目数限制小视域。
    pub fn query_aabb_budgeted(
        &self,
        bounds: &AABB,
        budget: &mut SpatialQueryBudget,
    ) -> Result<Vec<K>, BRepPickError> {
        rcmg_spatial::query_work::validate_bounds(bounds)
            .map_err(|e| BRepPickError::Spatial(rcmg_spatial::AdaptiveBoundsError::QueryWork(e)))?;
        let Some(index) = &self.index else {
            return Ok(Vec::new());
        };
        index
            .query_aabb_budgeted(bounds, budget)
            .map(|items| items.into_iter().cloned().collect())
            .map_err(BRepPickError::Spatial)
    }
}
