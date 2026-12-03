//! 点索引运行期端口与内建后端适配。

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use core::fmt;

use rcmg_core::XYZ;

use super::{AdaptivePointError, AdaptivePointOptions, PointEntryRef, PointQueryHit, point_bounds};
use crate::{
    KdEntry, KdTree, SpatialStructureDescriptor, UniformGridIndex, spatial_structure_descriptor,
};

/// 后端增量编辑后的维护要求。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointBackendMutation {
    /// 后端已原位完成修改。
    Applied,
    /// 后端不可原位维护，需要使用完整条目重建。
    RebuildRequired,
}

/// adaptive point 运行期使用的类型化后端端口。
pub trait AdaptivePointBackendPort<I>: fmt::Debug {
    /// 返回与叶级目录一致的稳定后端 ID。
    fn backend_id(&self) -> &'static str;
    /// 返回后端自己的机器可读结构描述符。
    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor;
    /// 克隆完整后端状态。
    fn clone_box(&self) -> Box<dyn AdaptivePointBackendPort<I>>;
    /// 使用完整规范条目重建同一种后端。
    fn rebuild(
        &self,
        entries: &BTreeMap<I, XYZ<f32>>,
        options: AdaptivePointOptions,
    ) -> Result<Box<dyn AdaptivePointBackendPort<I>>, AdaptivePointError>;
    /// 查询最近点。
    fn query_nearest<'a>(
        &'a self,
        entries: &'a BTreeMap<I, XYZ<f32>>,
        target: XYZ<f32>,
    ) -> Result<Option<PointQueryHit<'a, I>>, AdaptivePointError>;
    /// 查询最近的若干点。
    fn query_k_nearest<'a>(
        &'a self,
        entries: &'a BTreeMap<I, XYZ<f32>>,
        target: XYZ<f32>,
        count: usize,
    ) -> Result<Vec<PointQueryHit<'a, I>>, AdaptivePointError>;
    /// 查询半径内的点。
    fn query_radius<'a>(
        &'a self,
        entries: &'a BTreeMap<I, XYZ<f32>>,
        target: XYZ<f32>,
        radius: f32,
    ) -> Result<Vec<PointQueryHit<'a, I>>, AdaptivePointError>;
    /// 查询轴对齐范围内的点。
    fn query_range<'a>(
        &'a self,
        entries: &'a BTreeMap<I, XYZ<f32>>,
        minimum: XYZ<f32>,
        maximum: XYZ<f32>,
    ) -> Result<Vec<PointEntryRef<'a, I>>, AdaptivePointError>;
    /// 尝试增量插入。
    fn insert(
        &mut self,
        id: &I,
        point: XYZ<f32>,
    ) -> Result<PointBackendMutation, AdaptivePointError>;
    /// 尝试增量更新。
    fn update(
        &mut self,
        id: &I,
        point: XYZ<f32>,
    ) -> Result<PointBackendMutation, AdaptivePointError>;
    /// 尝试增量删除。
    fn remove(&mut self, id: &I) -> Result<PointBackendMutation, AdaptivePointError>;
    /// 尝试原位清空。
    fn clear(&mut self) -> Result<PointBackendMutation, AdaptivePointError>;
}

impl<I> Clone for Box<dyn AdaptivePointBackendPort<I>> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

#[derive(Clone)]
pub(crate) enum BuiltInPointBackend<I> {
    KdTree(KdTree<I>),
    UniformGrid(UniformGridIndex<I>),
}

impl<I> fmt::Debug for BuiltInPointBackend<I> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::KdTree(_) => "BuiltInPointBackend::KdTree",
            Self::UniformGrid(_) => "BuiltInPointBackend::UniformGrid",
        })
    }
}

impl<I: Ord + Clone + 'static> AdaptivePointBackendPort<I> for BuiltInPointBackend<I> {
    fn backend_id(&self) -> &'static str {
        match self {
            Self::KdTree(_) => "metric.kd_tree",
            Self::UniformGrid(_) => "broad_phase.uniform_grid",
        }
    }

    fn spatial_structure(&self) -> &'static SpatialStructureDescriptor {
        spatial_structure_descriptor(self.backend_id())
            .expect("内建点后端必须存在于唯一空间结构目录")
    }

    fn clone_box(&self) -> Box<dyn AdaptivePointBackendPort<I>> {
        Box::new(self.clone())
    }

    fn rebuild(
        &self,
        entries: &BTreeMap<I, XYZ<f32>>,
        options: AdaptivePointOptions,
    ) -> Result<Box<dyn AdaptivePointBackendPort<I>>, AdaptivePointError> {
        match self {
            Self::KdTree(_) => Ok(Box::new(Self::KdTree(KdTree::from_entries(
                entries
                    .iter()
                    .map(|(id, point)| KdEntry::new(*point, id.clone()))
                    .collect(),
            )?))),
            Self::UniformGrid(_) => Ok(Box::new(Self::UniformGrid(UniformGridIndex::build(
                entries
                    .iter()
                    .map(|(id, point)| (id.clone(), point_bounds(*point))),
                options.uniform_grid,
            )?))),
        }
    }

    fn query_nearest<'a>(
        &'a self,
        entries: &'a BTreeMap<I, XYZ<f32>>,
        target: XYZ<f32>,
    ) -> Result<Option<PointQueryHit<'a, I>>, AdaptivePointError> {
        match self {
            Self::KdTree(index) => Ok(index
                .nearest(&target)
                .and_then(|(point, id)| hit(entries, id, *point, target.distance_squared(*point)))),
            Self::UniformGrid(_) => Ok(entries
                .iter()
                .map(|(id, point)| PointQueryHit {
                    id,
                    point: *point,
                    distance_squared: target.distance_squared(*point),
                })
                .min_by(|left, right| left.distance_squared.total_cmp(&right.distance_squared))),
        }
    }

    fn query_k_nearest<'a>(
        &'a self,
        entries: &'a BTreeMap<I, XYZ<f32>>,
        target: XYZ<f32>,
        count: usize,
    ) -> Result<Vec<PointQueryHit<'a, I>>, AdaptivePointError> {
        let mut result: Vec<PointQueryHit<'a, I>> = match self {
            Self::KdTree(index) => index
                .k_nearest(&target, count)
                .into_iter()
                .filter_map(|(point, id, distance_squared)| {
                    hit(entries, id, *point, distance_squared)
                })
                .collect(),
            Self::UniformGrid(_) => entries
                .iter()
                .map(|(id, point)| PointQueryHit {
                    id,
                    point: *point,
                    distance_squared: target.distance_squared(*point),
                })
                .collect(),
        };
        result.sort_by(|left, right| left.distance_squared.total_cmp(&right.distance_squared));
        result.truncate(count);
        Ok(result)
    }

    fn query_radius<'a>(
        &'a self,
        entries: &'a BTreeMap<I, XYZ<f32>>,
        target: XYZ<f32>,
        radius: f32,
    ) -> Result<Vec<PointQueryHit<'a, I>>, AdaptivePointError> {
        let mut result: Vec<PointQueryHit<'a, I>> = match self {
            Self::KdTree(index) => index
                .radius_search(&target, radius)
                .into_iter()
                .filter_map(|(point, id, distance_squared)| {
                    hit(entries, id, *point, distance_squared)
                })
                .collect(),
            Self::UniformGrid(index) => index
                .query_sphere(target, radius)?
                .into_iter()
                .filter_map(|id| {
                    let (id, point) = entries.get_key_value(id)?;
                    Some(PointQueryHit {
                        id,
                        point: *point,
                        distance_squared: target.distance_squared(*point),
                    })
                })
                .collect(),
        };
        result.sort_by(|left, right| left.distance_squared.total_cmp(&right.distance_squared));
        Ok(result)
    }

    fn query_range<'a>(
        &'a self,
        entries: &'a BTreeMap<I, XYZ<f32>>,
        minimum: XYZ<f32>,
        maximum: XYZ<f32>,
    ) -> Result<Vec<PointEntryRef<'a, I>>, AdaptivePointError> {
        match self {
            Self::KdTree(index) => Ok(index
                .range_search(&minimum, &maximum)
                .into_iter()
                .filter_map(|(point, id)| entry(entries, id, *point))
                .collect()),
            Self::UniformGrid(index) => Ok(index
                .query_aabb(&crate::AABB::from_min_max(minimum, maximum))?
                .into_iter()
                .filter_map(|id| {
                    let (id, point) = entries.get_key_value(id)?;
                    Some(PointEntryRef { id, point: *point })
                })
                .collect()),
        }
    }

    fn insert(
        &mut self,
        id: &I,
        point: XYZ<f32>,
    ) -> Result<PointBackendMutation, AdaptivePointError> {
        match self {
            Self::KdTree(_) => Ok(PointBackendMutation::RebuildRequired),
            Self::UniformGrid(index) => {
                index.insert(id.clone(), point_bounds(point))?;
                Ok(PointBackendMutation::Applied)
            }
        }
    }

    fn update(
        &mut self,
        id: &I,
        point: XYZ<f32>,
    ) -> Result<PointBackendMutation, AdaptivePointError> {
        match self {
            Self::KdTree(_) => Ok(PointBackendMutation::RebuildRequired),
            Self::UniformGrid(index) => {
                index.update(id, point_bounds(point))?;
                Ok(PointBackendMutation::Applied)
            }
        }
    }

    fn remove(&mut self, id: &I) -> Result<PointBackendMutation, AdaptivePointError> {
        match self {
            Self::KdTree(_) => Ok(PointBackendMutation::RebuildRequired),
            Self::UniformGrid(index) => {
                index
                    .remove(id)
                    .ok_or(AdaptivePointError::InternalInvariant(
                        "Uniform Grid 后端缺少已登记稳定 ID",
                    ))?;
                Ok(PointBackendMutation::Applied)
            }
        }
    }

    fn clear(&mut self) -> Result<PointBackendMutation, AdaptivePointError> {
        match self {
            Self::KdTree(_) => Ok(PointBackendMutation::RebuildRequired),
            Self::UniformGrid(index) => {
                index.clear();
                Ok(PointBackendMutation::Applied)
            }
        }
    }
}

fn hit<'a, I: Ord>(
    entries: &'a BTreeMap<I, XYZ<f32>>,
    id: &I,
    point: XYZ<f32>,
    distance_squared: f32,
) -> Option<PointQueryHit<'a, I>> {
    let (id, _) = entries.get_key_value(id)?;
    Some(PointQueryHit {
        id,
        point,
        distance_squared,
    })
}

fn entry<'a, I: Ord>(
    entries: &'a BTreeMap<I, XYZ<f32>>,
    id: &I,
    point: XYZ<f32>,
) -> Option<PointEntryRef<'a, I>> {
    let (id, _) = entries.get_key_value(id)?;
    Some(PointEntryRef { id, point })
}
