use alloc::vec::Vec;

use rcmg_core::XYZ;

use super::{AdaptivePointError, AdaptivePointIndex, PointEntryRef, PointQueryHit, validate_point};

impl<I: Ord + Clone + 'static> AdaptivePointIndex<I> {
    /// 查询最近点；即使当前负载选择了网格，也保证精确结果。
    pub fn query_nearest(
        &self,
        target: XYZ<f32>,
    ) -> Result<Option<PointQueryHit<'_, I>>, AdaptivePointError> {
        validate_point(target)?;
        self.backend.query_nearest(&self.entries, target)
    }

    /// 查询最近的 `count` 个点，结果按距离平方升序。
    pub fn query_k_nearest(
        &self,
        target: XYZ<f32>,
        count: usize,
    ) -> Result<Vec<PointQueryHit<'_, I>>, AdaptivePointError> {
        validate_point(target)?;
        self.backend.query_k_nearest(&self.entries, target, count)
    }

    /// 查询半径内的点，结果按距离平方升序。
    pub fn query_radius(
        &self,
        target: XYZ<f32>,
        radius: f32,
    ) -> Result<Vec<PointQueryHit<'_, I>>, AdaptivePointError> {
        validate_point(target)?;
        if !radius.is_finite() || radius < 0.0 {
            return Err(AdaptivePointError::InvalidQuery("半径必须为有限非负数"));
        }
        self.backend.query_radius(&self.entries, target, radius)
    }

    /// 查询轴对齐范围内的点。
    pub fn query_range(
        &self,
        minimum: XYZ<f32>,
        maximum: XYZ<f32>,
    ) -> Result<Vec<PointEntryRef<'_, I>>, AdaptivePointError> {
        validate_point(minimum)?;
        validate_point(maximum)?;
        if minimum.x > maximum.x || minimum.y > maximum.y || minimum.z > maximum.z {
            return Err(AdaptivePointError::InvalidQuery("范围最小值不能大于最大值"));
        }
        self.backend.query_range(&self.entries, minimum, maximum)
    }
}
