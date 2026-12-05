//! 原BVH的输入准入；不维护另一份盒、序号表或树状态。
use super::{BVH, BvhBuildOptions, BvhIndexError};
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

fn validate(bounds: &[AABB]) -> Result<(), BvhIndexError> {
    for (index, bounds) in bounds.iter().enumerate() {
        bounds
            .validate()
            .map_err(|error| BvhIndexError::InvalidBounds { index, error })?;
    }
    Ok(())
}
impl BVH {
    /// 校验后使用原构建器；额度由消费者显式传入，不设置库级条目门槛。
    /// 输入为同一笛卡尔系的f32 AABB，Xor长度为m；稳定序号为原切片位置。
    pub fn try_build_with_options(
        bounds: &[AABB],
        options: BvhBuildOptions,
        max_primitives: usize,
    ) -> Result<Self, BvhIndexError> {
        if bounds.len() > max_primitives {
            return Err(BvhIndexError::PrimitiveBudget {
                requested: bounds.len(),
                maximum: max_primitives,
            });
        }
        validate(bounds)?;
        Ok(Self::build_with_options(bounds, options))
    }
    /// 完整校验后才更新原始AABB与节点；失败保留上一状态及输入序号。
    pub fn refit_checked(&mut self, bounds: &[AABB]) -> Result<(), BvhIndexError> {
        if bounds.len() != self.primitive_count() {
            return Err(BvhIndexError::BoundsCountMismatch {
                expected: self.primitive_count(),
                actual: bounds.len(),
            });
        }
        validate(bounds)?;
        let updated = self.refit(bounds);
        debug_assert!(updated, "已校验条目数与树一致");
        Ok(())
    }
    /// 校验有限非零射线后借原候选遍历；保留非单位方向与极小方向的参数合同。
    pub fn traverse_ray_checked(
        &self,
        origin: XYZ<f32>,
        direction: XYZ<f32>,
    ) -> Result<alloc::vec::Vec<usize>, BvhIndexError> {
        if [
            origin.x,
            origin.y,
            origin.z,
            direction.x,
            direction.y,
            direction.z,
        ]
        .iter()
        .any(|v| !v.is_finite())
            || direction == XYZ::ZERO
        {
            return Err(BvhIndexError::InvalidRay);
        }
        if !self.finite_bounds {
            // 兼容未校验构造入口时，仍返回具体原始输入错误，不把坏树伪装成无命中。
            validate(&self.primitive_aabbs)?;
        }
        Ok(self.traverse_ray(origin, direction))
    }
}
