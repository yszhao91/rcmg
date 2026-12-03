//! 点 adaptive 门面的内建类型化后端工厂。

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::marker::PhantomData;

use rcmg_core::{
    StructureBackendFactory, StructureFactoryBuildError, StructureFactoryRegistry, XYZ,
};

use super::point_bounds;
use super::runtime::{AdaptivePointBackendPort, BuiltInPointBackend};
use super::types::{AdaptivePointError, AdaptivePointOptions};
use crate::{KdEntry, KdTree, SpatialRuntimePlan, UniformGridIndex};

/// 第三方点后端工厂接收的完整类型化输入。
pub struct AdaptivePointFactoryInput<I> {
    entries: Vec<(I, XYZ<f32>)>,
    options: AdaptivePointOptions,
}

impl<I> AdaptivePointFactoryInput<I> {
    pub(super) fn from_entries(entries: Vec<(I, XYZ<f32>)>, options: AdaptivePointOptions) -> Self {
        Self { entries, options }
    }

    /// 消费输入并返回稳定条目和构建选项。
    pub fn into_parts(self) -> (Vec<(I, XYZ<f32>)>, AdaptivePointOptions) {
        (self.entries, self.options)
    }
}

struct KdTreeFactory<I>(PhantomData<fn() -> I>);
struct UniformGridPointFactory<I>(PhantomData<fn() -> I>);

impl<I> Default for KdTreeFactory<I> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<I> Default for UniformGridPointFactory<I> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<I: Ord + Clone + 'static> StructureBackendFactory for KdTreeFactory<I> {
    type Input = AdaptivePointFactoryInput<I>;
    type Output = Box<dyn AdaptivePointBackendPort<I>>;
    type Error = AdaptivePointError;

    fn backend_id(&self) -> &'static str {
        "metric.kd_tree"
    }

    fn build(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(Box::new(BuiltInPointBackend::KdTree(KdTree::from_entries(
            input
                .entries
                .into_iter()
                .map(|(id, point)| KdEntry::new(point, id))
                .collect(),
        )?)))
    }
}

impl<I: Ord + Clone + 'static> StructureBackendFactory for UniformGridPointFactory<I> {
    type Input = AdaptivePointFactoryInput<I>;
    type Output = Box<dyn AdaptivePointBackendPort<I>>;
    type Error = AdaptivePointError;

    fn backend_id(&self) -> &'static str {
        "broad_phase.uniform_grid"
    }

    fn build(&self, input: Self::Input) -> Result<Self::Output, Self::Error> {
        Ok(Box::new(BuiltInPointBackend::UniformGrid(
            UniformGridIndex::build(
                input
                    .entries
                    .into_iter()
                    .map(|(id, point)| (id, point_bounds(point))),
                input.options.uniform_grid,
            )?,
        )))
    }
}

pub(super) fn build_point_backend<I: Ord + Clone + 'static>(
    plan: SpatialRuntimePlan,
    entries: &BTreeMap<I, XYZ<f32>>,
    options: AdaptivePointOptions,
) -> Result<Box<dyn AdaptivePointBackendPort<I>>, AdaptivePointError> {
    let kd_tree = KdTreeFactory::<I>::default();
    let grid = UniformGridPointFactory::<I>::default();
    let factories: &[&dyn StructureBackendFactory<
        Input = AdaptivePointFactoryInput<I>,
        Output = Box<dyn AdaptivePointBackendPort<I>>,
        Error = AdaptivePointError,
    >] = &[&kd_tree, &grid];
    let registry = StructureFactoryRegistry::try_new(factories)
        .map_err(|_| AdaptivePointError::InternalInvariant("点后端工厂 ID 冲突"))?;
    let input = AdaptivePointFactoryInput::from_entries(
        entries
            .iter()
            .map(|(id, point)| (id.clone(), *point))
            .collect(),
        options,
    );
    match registry.build(plan.backend_id, input) {
        Ok(backend) => Ok(backend),
        Err(StructureFactoryBuildError::UnknownBackend { backend_id }) => {
            Err(AdaptivePointError::UnsupportedBackend(backend_id))
        }
        Err(StructureFactoryBuildError::Backend(error)) => Err(error),
    }
}
