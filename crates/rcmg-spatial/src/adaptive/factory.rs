//! 包围盒 adaptive 门面的内建类型化后端工厂。

use alloc::vec::Vec;
use alloc::{boxed::Box, collections::BTreeMap};
use core::marker::PhantomData;

use rcmg_core::{StructureBackendFactory, StructureFactoryBuildError, StructureFactoryRegistry};

use super::runtime::{AdaptiveBoundsBackendPort, BuiltInBoundsBackend};
use super::types::{AdaptiveBoundsError, AdaptiveBoundsOptions};
use crate::{
    AABB, BvhBuildOptions, BvhBuildStrategy, BvhIndex, DynamicAabbTree, OctreeIndex, PackedRTree,
    RStarTree, SpatialRuntimePlan, UniformGridIndex,
};

/// 当前内建包围体端口实际装配的稳定后端 ID。
///
/// 选择器和工厂共享这一清单，避免目录能力已经实现但 Adaptive 门面遗漏装配。
pub(super) const BUILT_IN_BOUNDS_BACKEND_IDS: &[&str] = &[
    "bounds.bvh",
    "bounds.lbvh",
    "broad_phase.dynamic_aabb_tree",
    "range.packed_rtree",
    "range.rstar_tree",
    "range.loose_octree",
    "broad_phase.uniform_grid",
];

/// 外部包围体索引工厂接收的规范构建输入。
///
/// 输入只包含稳定 ID、规范 AABB、运行计划和后端参数，不暴露 adaptive
/// 门面的内部状态。第三方后端因此可以独立装配，而不需要依赖内建后端枚举。
#[derive(Debug, Clone)]
pub struct AdaptiveBoundsFactoryInput<I> {
    entries: Vec<(I, AABB)>,
    plan: SpatialRuntimePlan,
    options: AdaptiveBoundsOptions,
}

impl<I> AdaptiveBoundsFactoryInput<I> {
    pub(crate) fn new(
        entries: Vec<(I, AABB)>,
        plan: SpatialRuntimePlan,
        options: AdaptiveBoundsOptions,
    ) -> Self {
        Self {
            entries,
            plan,
            options,
        }
    }

    /// 返回保持稳定 ID 顺序的规范条目。
    pub fn entries(&self) -> &[(I, AABB)] {
        &self.entries
    }

    /// 返回能力选择产生的开放式运行计划。
    pub const fn plan(&self) -> SpatialRuntimePlan {
        self.plan
    }

    /// 返回后端构建参数。
    pub const fn options(&self) -> AdaptiveBoundsOptions {
        self.options
    }

    /// 消费输入并交出全部构建数据。
    pub fn into_parts(self) -> (Vec<(I, AABB)>, SpatialRuntimePlan, AdaptiveBoundsOptions) {
        (self.entries, self.plan, self.options)
    }
}

struct BvhFactory<I>(PhantomData<fn() -> I>);
struct LbvhFactory<I>(PhantomData<fn() -> I>);
struct DynamicAabbFactory<I>(PhantomData<fn() -> I>);
struct PackedRTreeFactory<I>(PhantomData<fn() -> I>);
struct RStarTreeFactory<I>(PhantomData<fn() -> I>);
struct OctreeFactory<I>(PhantomData<fn() -> I>);
struct UniformGridFactory<I>(PhantomData<fn() -> I>);

macro_rules! factory_default {
    ($($name:ident),+ $(,)?) => {$(
        impl<I> Default for $name<I> {
            fn default() -> Self { Self(PhantomData) }
        }
    )+};
}

factory_default!(
    BvhFactory,
    LbvhFactory,
    DynamicAabbFactory,
    PackedRTreeFactory,
    RStarTreeFactory,
    OctreeFactory,
    UniformGridFactory,
);

impl<I: Ord + Clone + 'static> StructureBackendFactory for BvhFactory<I> {
    type Input = AdaptiveBoundsFactoryInput<I>;
    type Output = Box<dyn AdaptiveBoundsBackendPort<I>>;
    type Error = AdaptiveBoundsError;

    fn backend_id(&self) -> &'static str {
        "bounds.bvh"
    }

    fn build(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(Box::new(BuiltInBoundsBackend::Bvh(
            BvhIndex::build_with_options(input.entries, input.plan.bvh_options.unwrap_or_default()),
        )))
    }
}

impl<I: Ord + Clone + 'static> StructureBackendFactory for LbvhFactory<I> {
    type Input = AdaptiveBoundsFactoryInput<I>;
    type Output = Box<dyn AdaptiveBoundsBackendPort<I>>;
    type Error = AdaptiveBoundsError;

    fn backend_id(&self) -> &'static str {
        "bounds.lbvh"
    }

    fn build(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        let options = BvhBuildOptions {
            strategy: BvhBuildStrategy::LinearMorton,
            ..input.plan.bvh_options.unwrap_or_default()
        };
        let index = BvhIndex::build_with_options(input.entries, options);
        if index.tree().options().strategy != BvhBuildStrategy::LinearMorton {
            return Err(AdaptiveBoundsError::BackendBuildRejected {
                backend_id: "bounds.lbvh",
                reason: "输入包围盒或中心点无法建立有限 Morton 量化域",
            });
        }
        Ok(Box::new(BuiltInBoundsBackend::Bvh(index)))
    }
}

impl<I: Ord + Clone + 'static> StructureBackendFactory for DynamicAabbFactory<I> {
    type Input = AdaptiveBoundsFactoryInput<I>;
    type Output = Box<dyn AdaptiveBoundsBackendPort<I>>;
    type Error = AdaptiveBoundsError;

    fn backend_id(&self) -> &'static str {
        "broad_phase.dynamic_aabb_tree"
    }

    fn build(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(Box::new(BuiltInBoundsBackend::DynamicAabbTree(
            DynamicAabbTree::build(input.entries, input.options.dynamic_tree)?,
        )))
    }
}

impl<I: Ord + Clone + 'static> StructureBackendFactory for PackedRTreeFactory<I> {
    type Input = AdaptiveBoundsFactoryInput<I>;
    type Output = Box<dyn AdaptiveBoundsBackendPort<I>>;
    type Error = AdaptiveBoundsError;

    fn backend_id(&self) -> &'static str {
        "range.packed_rtree"
    }

    fn build(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(Box::new(BuiltInBoundsBackend::PackedRTree(
            PackedRTree::build(input.entries, input.options.packed_rtree)?,
        )))
    }
}

impl<I: Ord + Clone + 'static> StructureBackendFactory for RStarTreeFactory<I> {
    type Input = AdaptiveBoundsFactoryInput<I>;
    type Output = Box<dyn AdaptiveBoundsBackendPort<I>>;
    type Error = AdaptiveBoundsError;

    fn backend_id(&self) -> &'static str {
        "range.rstar_tree"
    }

    fn build(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(Box::new(BuiltInBoundsBackend::RStarTree(RStarTree::build(
            input.entries,
            input.options.rstar_tree,
        )?)))
    }
}

impl<I: Ord + Clone + 'static> StructureBackendFactory for OctreeFactory<I> {
    type Input = AdaptiveBoundsFactoryInput<I>;
    type Output = Box<dyn AdaptiveBoundsBackendPort<I>>;
    type Error = AdaptiveBoundsError;

    fn backend_id(&self) -> &'static str {
        "range.loose_octree"
    }

    fn build(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        let root_bounds = input
            .options
            .root_bounds
            .ok_or(AdaptiveBoundsError::MissingRootBounds)?;
        Ok(Box::new(BuiltInBoundsBackend::Octree(OctreeIndex::build(
            root_bounds,
            input.entries,
            input.options.octree,
        )?)))
    }
}

impl<I: Ord + Clone + 'static> StructureBackendFactory for UniformGridFactory<I> {
    type Input = AdaptiveBoundsFactoryInput<I>;
    type Output = Box<dyn AdaptiveBoundsBackendPort<I>>;
    type Error = AdaptiveBoundsError;

    fn backend_id(&self) -> &'static str {
        "broad_phase.uniform_grid"
    }

    fn build(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(Box::new(BuiltInBoundsBackend::UniformGrid(
            UniformGridIndex::build(input.entries, input.options.uniform_grid)?,
        )))
    }
}

pub(super) fn build_bounds_backend<I: Ord + Clone + 'static>(
    plan: SpatialRuntimePlan,
    entries: &BTreeMap<I, AABB>,
    options: AdaptiveBoundsOptions,
) -> Result<Box<dyn AdaptiveBoundsBackendPort<I>>, AdaptiveBoundsError> {
    let bvh = BvhFactory::<I>::default();
    let lbvh = LbvhFactory::<I>::default();
    let dynamic = DynamicAabbFactory::<I>::default();
    let packed = PackedRTreeFactory::<I>::default();
    let rstar = RStarTreeFactory::<I>::default();
    let octree = OctreeFactory::<I>::default();
    let grid = UniformGridFactory::<I>::default();
    let factories: &[&dyn StructureBackendFactory<
        Input = AdaptiveBoundsFactoryInput<I>,
        Output = Box<dyn AdaptiveBoundsBackendPort<I>>,
        Error = AdaptiveBoundsError,
    >] = &[&bvh, &lbvh, &dynamic, &packed, &rstar, &octree, &grid];
    let registry = StructureFactoryRegistry::try_new(factories)
        .map_err(|_| AdaptiveBoundsError::InternalInvariant("包围盒后端工厂 ID 冲突"))?;
    let input = AdaptiveBoundsFactoryInput::new(
        entries
            .iter()
            .map(|(id, bounds)| (id.clone(), *bounds))
            .collect(),
        plan,
        options,
    );
    match registry.build(plan.backend_id, input) {
        Ok(backend) => Ok(backend),
        Err(StructureFactoryBuildError::UnknownBackend { backend_id }) => {
            Err(AdaptiveBoundsError::UnsupportedBackend(backend_id))
        }
        Err(StructureFactoryBuildError::Backend(error)) => Err(error),
    }
}
