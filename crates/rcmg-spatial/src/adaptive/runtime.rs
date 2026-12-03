//! 包围盒索引运行期端口与内建后端适配。

use super::{AdaptiveBoundsError, AdaptiveBoundsOptions};
use crate::{
    AABB, BvhBuildStrategy, BvhIndex, DynamicAabbTree, OctreeIndex, PackedRTree, RStarTree,
    SpatialRuntimePlan, SpatialStructureDescriptor, SpatialUpdateStrategy, UniformGridIndex,
    spatial_structure_descriptor,
};
use alloc::{boxed::Box, collections::BTreeMap, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;

/// 包围盒后端增量编辑后的维护要求。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundsBackendMutation {
    /// 后端已原位完成修改。
    Applied,
    /// 后端需要使用完整条目重建。
    RebuildRequired,
}

/// adaptive bounds 运行期使用的类型化后端端口。
pub trait AdaptiveBoundsBackendPort<I>: fmt::Debug {
    /// 返回稳定后端 ID。
    fn backend_id(&self) -> &'static str;
    /// 返回机器可读描述符。
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor;
    /// 克隆完整后端状态。
    fn clone_box(&self) -> Box<dyn AdaptiveBoundsBackendPort<I>>;
    /// 使用规范条目重建同一种后端。
    fn rebuild(
        &self,
        plan: SpatialRuntimePlan,
        entries: &BTreeMap<I, AABB>,
        options: AdaptiveBoundsOptions,
    ) -> Result<Box<dyn AdaptiveBoundsBackendPort<I>>, AdaptiveBoundsError>;
    /// 查询 AABB 候选。
    fn query_aabb<'a>(&'a self, bounds: &AABB) -> Result<Vec<&'a I>, AdaptiveBoundsError>;
    /// 实际工作额度端口；未实现后端明确拒绝，不能隐式转成无预算查询。
    fn query_aabb_budgeted<'a>(
        &'a self,
        _bounds: &AABB,
        _budget: &mut crate::query_work::SpatialQueryBudget,
    ) -> Result<Vec<&'a I>, AdaptiveBoundsError> {
        Err(AdaptiveBoundsError::UnsupportedBackend(self.backend_id()))
    }
    /// 查询球体候选。
    fn query_sphere<'a>(
        &'a self,
        entries: &'a BTreeMap<I, AABB>,
        center: XYZ<f32>,
        radius: f32,
    ) -> Result<Vec<&'a I>, AdaptiveBoundsError>;
    /// 查询有限射线段候选。
    fn query_ray<'a>(
        &'a self,
        entries: &'a BTreeMap<I, AABB>,
        origin: XYZ<f32>,
        direction: XYZ<f32>,
        max_distance: f32,
    ) -> Result<Vec<&'a I>, AdaptiveBoundsError>;
    /// 尝试增量插入。
    fn insert(
        &mut self,
        id: &I,
        bounds: AABB,
    ) -> Result<BoundsBackendMutation, AdaptiveBoundsError>;
    /// 尝试增量更新。
    fn update(
        &mut self,
        id: &I,
        bounds: AABB,
        replacement: &BTreeMap<I, AABB>,
        strategy: SpatialUpdateStrategy,
    ) -> Result<BoundsBackendMutation, AdaptiveBoundsError>;
    /// 尝试增量删除。
    fn remove(&mut self, id: &I) -> Result<BoundsBackendMutation, AdaptiveBoundsError>;
    /// 尝试原位清空。
    fn clear(&mut self) -> Result<BoundsBackendMutation, AdaptiveBoundsError>;
}

impl<I> Clone for Box<dyn AdaptiveBoundsBackendPort<I>> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

#[derive(Clone)]
pub(crate) enum BuiltInBoundsBackend<I> {
    Bvh(BvhIndex<I>),
    DynamicAabbTree(DynamicAabbTree<I>),
    PackedRTree(PackedRTree<I>),
    RStarTree(RStarTree<I>),
    Octree(OctreeIndex<I>),
    UniformGrid(UniformGridIndex<I>),
}

impl<I> fmt::Debug for BuiltInBoundsBackend<I> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Bvh(_) => "BuiltInBoundsBackend::Bvh",
            Self::DynamicAabbTree(_) => "BuiltInBoundsBackend::DynamicAabbTree",
            Self::PackedRTree(_) => "BuiltInBoundsBackend::PackedRTree",
            Self::RStarTree(_) => "BuiltInBoundsBackend::RStarTree",
            Self::Octree(_) => "BuiltInBoundsBackend::Octree",
            Self::UniformGrid(_) => "BuiltInBoundsBackend::UniformGrid",
        })
    }
}

mod built_in;
