use super::{AdaptiveBoundsError, AdaptiveBoundsIndex};
use crate::AABB;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::{ConvexVolume, ConvexVolumeRelation};

impl<I: Ord + Clone + 'static> AdaptiveBoundsIndex<I> {
    /// 借用原规范ID/包围盒表；重装配可复用未失效域，不复制索引或作者。
    pub fn entries(&self) -> impl Iterator<Item = (&I, &AABB)> {
        self.entries.iter()
    }

    /// 查询与有限凸体相交的稳定 ID。
    pub fn query_convex_volume(
        &self,
        volume: &ConvexVolume,
    ) -> Result<Vec<&I>, AdaptiveBoundsError> {
        Ok(self
            .query_aabb(volume.bounds())?
            .into_iter()
            .filter(|id| {
                self.entries.get(*id).is_some_and(|bounds| {
                    volume.classify_aabb(bounds, 1.0e-6) != ConvexVolumeRelation::Outside
                })
            })
            .collect())
    }
    /// 查询与给定 AABB 相交的稳定 ID。
    pub fn query_aabb(&self, bounds: &AABB) -> Result<Vec<&I>, AdaptiveBoundsError> {
        self.backend.query_aabb(bounds)
    }
    /// 将同一实际工作额度传给已装配后端；不以dataset条目数代替查询成本。
    pub fn query_aabb_budgeted<'a>(
        &'a self,
        bounds: &AABB,
        budget: &mut crate::query_work::SpatialQueryBudget,
    ) -> Result<Vec<&'a I>, AdaptiveBoundsError> {
        self.backend.query_aabb_budgeted(bounds, budget)
    }
    /// 查询与球体相交的稳定 ID。
    pub fn query_sphere(
        &self,
        center: XYZ<f32>,
        radius: f32,
    ) -> Result<Vec<&I>, AdaptiveBoundsError> {
        if !radius.is_finite() || radius < 0.0 {
            return Err(AdaptiveBoundsError::InvalidQuery(
                "球体半径必须为有限非负数",
            ));
        }
        self.backend.query_sphere(&self.entries, center, radius)
    }
    /// 查询有限射线段穿过的稳定 ID。
    pub fn query_ray(
        &self,
        origin: XYZ<f32>,
        direction: XYZ<f32>,
        max_distance: f32,
    ) -> Result<Vec<&I>, AdaptiveBoundsError> {
        if !max_distance.is_finite() || max_distance < 0.0 {
            return Err(AdaptiveBoundsError::InvalidQuery(
                "射线最大距离必须为有限非负数",
            ));
        }
        self.backend
            .query_ray(&self.entries, origin, direction, max_distance)
    }
}
