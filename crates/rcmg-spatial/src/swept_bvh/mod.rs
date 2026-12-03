//! 连续运动的保守扫掠 BVH。
//!
//! 索引只负责时空候选生成。真实首次接触时间、曲面接触与机构约束仍由领域窄相求解。

mod query;
mod types;

use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use rcmg_geometry::AABB;

use crate::{BVH, BvhBuildOptions};
use types::validate_bounds;
pub use types::{SweptBounds, SweptBvhError, TimeInterval};

#[derive(Debug, Clone)]
pub(super) struct SweptEntry<I> {
    pub id: I,
    pub motion: SweptBounds,
}

/// 以稳定 ID 为对象、支持事务式运动 refit 的扫掠 BVH。
#[derive(Debug, Clone)]
pub struct SweptBvhIndex<I> {
    pub(super) entries: Vec<SweptEntry<I>>,
    locations: BTreeMap<I, usize>,
    pub(super) bvh: BVH,
    options: BvhBuildOptions,
}

impl<I: Ord + Clone> SweptBvhIndex<I> {
    /// 以稳定 ID 顺序确定性构建索引。
    pub fn build(
        entries: impl IntoIterator<Item = (I, SweptBounds)>,
        options: BvhBuildOptions,
    ) -> Result<Self, SweptBvhError> {
        let mut ordered = BTreeMap::new();
        for (id, motion) in entries {
            validate_motion(motion)?;
            if ordered.insert(id, motion).is_some() {
                return Err(SweptBvhError::DuplicateId);
            }
        }
        let entries = ordered
            .into_iter()
            .map(|(id, motion)| SweptEntry { id, motion })
            .collect::<Vec<_>>();
        let locations = entries
            .iter()
            .enumerate()
            .map(|(index, entry)| (entry.id.clone(), index))
            .collect();
        let bounds = entries
            .iter()
            .map(|entry| entry.motion.envelope)
            .collect::<Vec<_>>();
        let bvh = BVH::build_with_options(&bounds, options);
        Ok(Self {
            entries,
            locations,
            bvh,
            options,
        })
    }

    /// 原子更新一批对象运动包络，全部校验成功后只执行一次 BVH refit。
    pub fn refit(
        &mut self,
        updates: impl IntoIterator<Item = (I, SweptBounds)>,
    ) -> Result<(), SweptBvhError> {
        let mut seen = BTreeSet::new();
        let mut staged = Vec::new();
        for (id, motion) in updates {
            validate_motion(motion)?;
            let index = *self.locations.get(&id).ok_or(SweptBvhError::MissingId)?;
            if !seen.insert(index) {
                return Err(SweptBvhError::DuplicateUpdate);
            }
            staged.push((index, motion));
        }
        for (index, motion) in staged {
            self.entries[index].motion = motion;
        }
        let bounds = self
            .entries
            .iter()
            .map(|entry| entry.motion.envelope)
            .collect::<Vec<_>>();
        let updated = self.bvh.refit(&bounds);
        debug_assert!(updated, "扫掠 BVH refit 不得改变 primitive 数量");
        Ok(())
    }

    pub fn query_at_time(&self, time: f32, bounds: &AABB) -> Result<Vec<&I>, SweptBvhError> {
        if !time.is_finite() {
            return Err(SweptBvhError::InvalidTimeInterval);
        }
        validate_bounds(bounds)?;
        let instant = TimeInterval::new(time, time)?;
        Ok(query::window(self, instant, bounds))
    }

    pub fn query_window(
        &self,
        interval: TimeInterval,
        bounds: &AABB,
    ) -> Result<Vec<&I>, SweptBvhError> {
        TimeInterval::new(interval.start, interval.end)?;
        validate_bounds(bounds)?;
        Ok(query::window(self, interval, bounds))
    }

    pub fn query_pairs(&self, interval: TimeInterval) -> Result<Vec<(&I, &I)>, SweptBvhError> {
        TimeInterval::new(interval.start, interval.end)?;
        Ok(query::pairs(self, interval))
    }

    pub fn query_all_pairs(&self) -> Vec<(&I, &I)> {
        self.bvh
            .query_self_pairs()
            .into_iter()
            .filter_map(|(left, right)| {
                let left = &self.entries[left];
                let right = &self.entries[right];
                left.motion
                    .interval
                    .overlaps(right.motion.interval)
                    .then_some((&left.id, &right.id))
            })
            .collect()
    }

    pub fn motion(&self, id: &I) -> Option<&SweptBounds> {
        self.locations
            .get(id)
            .map(|index| &self.entries[*index].motion)
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn options(&self) -> BvhBuildOptions {
        self.options
    }
}

fn validate_motion(motion: SweptBounds) -> Result<(), SweptBvhError> {
    TimeInterval::new(motion.interval.start, motion.interval.end)?;
    validate_bounds(&motion.start_bounds)?;
    validate_bounds(&motion.end_bounds)?;
    validate_bounds(&motion.envelope)?;
    if motion.envelope.contains_aabb(&motion.start_bounds)
        && motion.envelope.contains_aabb(&motion.end_bounds)
    {
        Ok(())
    } else {
        Err(SweptBvhError::NonConservativeEnvelope)
    }
}
