//! 面向时间相干动态对象的 Sweep-and-Prune 宽相索引。

mod types;

use alloc::{collections::BTreeMap, vec::Vec};
use core::cmp::Ordering;
use rcmg_geometry::AABB;

pub use types::{SweepAndPruneError, SweepAndPruneOptions, SweepAxis};

/// 维护主轴最小端点顺序，以活动集生成 AABB 候选对。
#[derive(Debug, Clone)]
pub struct SweepAndPruneIndex<I> {
    entries: BTreeMap<I, AABB>,
    order: Vec<I>,
    axis: usize,
    options: SweepAndPruneOptions,
}

impl<I: Ord + Clone> SweepAndPruneIndex<I> {
    pub fn build(
        entries: impl IntoIterator<Item = (I, AABB)>,
        options: SweepAndPruneOptions,
    ) -> Result<Self, SweepAndPruneError> {
        let mut map = BTreeMap::new();
        for (id, bounds) in entries {
            validate_bounds(&bounds)?;
            if map.insert(id, bounds).is_some() {
                return Err(SweepAndPruneError::DuplicateId);
            }
        }
        let axis = select_axis(&map, options.axis);
        let mut index = Self {
            order: map.keys().cloned().collect(),
            entries: map,
            axis,
            options,
        };
        index.sort_order();
        Ok(index)
    }

    pub fn insert(&mut self, id: I, bounds: AABB) -> Result<(), SweepAndPruneError> {
        validate_bounds(&bounds)?;
        if self.entries.contains_key(&id) {
            return Err(SweepAndPruneError::DuplicateId);
        }
        self.entries.insert(id.clone(), bounds);
        self.insert_ordered(id);
        Ok(())
    }

    pub fn update(&mut self, id: &I, bounds: AABB) -> Result<(), SweepAndPruneError> {
        validate_bounds(&bounds)?;
        if !self.entries.contains_key(id) {
            return Err(SweepAndPruneError::MissingId);
        }
        self.entries.insert(id.clone(), bounds);
        self.order.retain(|candidate| candidate != id);
        self.insert_ordered(id.clone());
        Ok(())
    }

    pub fn remove(&mut self, id: &I) -> Option<AABB> {
        let bounds = self.entries.remove(id)?;
        self.order.retain(|candidate| candidate != id);
        Some(bounds)
    }

    /// 返回全部精确 AABB 相交对，顺序按稳定 ID 确定。
    pub fn query_pairs(&self) -> Vec<(&I, &I)> {
        let mut active = Vec::<&I>::new();
        let mut result = Vec::new();
        for id in &self.order {
            let bounds = &self.entries[id];
            let minimum = axis_min(bounds, self.axis);
            active.retain(|candidate| axis_max(&self.entries[*candidate], self.axis) >= minimum);
            for candidate in &active {
                if self.entries[*candidate].intersects(bounds) {
                    result.push(if *candidate < id {
                        (*candidate, id)
                    } else {
                        (id, *candidate)
                    });
                }
            }
            active.push(id);
        }
        result.sort_unstable();
        result.dedup();
        result
    }

    /// 查询与范围相交的稳定 ID。
    pub fn query_aabb(&self, query: &AABB) -> Vec<&I> {
        let query_min = axis_min(query, self.axis);
        let query_max = axis_max(query, self.axis);
        let mut result = Vec::new();
        for id in &self.order {
            let bounds = &self.entries[id];
            if axis_min(bounds, self.axis) > query_max {
                break;
            }
            if axis_max(bounds, self.axis) >= query_min && bounds.intersects(query) {
                result.push(id);
            }
        }
        result.sort_unstable();
        result
    }

    pub fn bounds(&self, id: &I) -> Option<&AABB> {
        self.entries.get(id)
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn axis(&self) -> SweepAxis {
        match self.axis {
            0 => SweepAxis::X,
            1 => SweepAxis::Y,
            _ => SweepAxis::Z,
        }
    }
    pub fn options(&self) -> SweepAndPruneOptions {
        self.options
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
    }

    fn insert_ordered(&mut self, id: I) {
        let position = self
            .order
            .binary_search_by(|candidate| self.compare(candidate, &id))
            .unwrap_or_else(core::convert::identity);
        self.order.insert(position, id);
    }

    fn sort_order(&mut self) {
        let entries = &self.entries;
        let axis = self.axis;
        self.order
            .sort_by(|left, right| compare(entries, axis, left, right));
    }

    fn compare(&self, left: &I, right: &I) -> Ordering {
        compare(&self.entries, self.axis, left, right)
    }
}

fn compare<I: Ord>(entries: &BTreeMap<I, AABB>, axis: usize, left: &I, right: &I) -> Ordering {
    axis_min(&entries[left], axis)
        .total_cmp(&axis_min(&entries[right], axis))
        .then_with(|| left.cmp(right))
}

fn select_axis<I>(entries: &BTreeMap<I, AABB>, requested: SweepAxis) -> usize {
    match requested {
        SweepAxis::X => 0,
        SweepAxis::Y => 1,
        SweepAxis::Z => 2,
        SweepAxis::Auto => {
            let mut minimum = [f32::INFINITY; 3];
            let mut maximum = [f32::NEG_INFINITY; 3];
            for bounds in entries.values() {
                let center = bounds.center();
                let values = [center.x, center.y, center.z];
                for axis in 0..3 {
                    minimum[axis] = minimum[axis].min(values[axis]);
                    maximum[axis] = maximum[axis].max(values[axis]);
                }
            }
            (0..3)
                .max_by(|left, right| {
                    (maximum[*left] - minimum[*left])
                        .total_cmp(&(maximum[*right] - minimum[*right]))
                })
                .unwrap_or(0)
        }
    }
}

fn axis_min(bounds: &AABB, axis: usize) -> f32 {
    [bounds.min.x, bounds.min.y, bounds.min.z][axis]
}
fn axis_max(bounds: &AABB, axis: usize) -> f32 {
    [bounds.max.x, bounds.max.y, bounds.max.z][axis]
}

fn validate_bounds(bounds: &AABB) -> Result<(), SweepAndPruneError> {
    let values = [
        bounds.min.x,
        bounds.min.y,
        bounds.min.z,
        bounds.max.x,
        bounds.max.y,
        bounds.max.z,
    ];
    if values.into_iter().all(f32::is_finite)
        && bounds.min.x <= bounds.max.x
        && bounds.min.y <= bounds.max.y
        && bounds.min.z <= bounds.max.z
    {
        Ok(())
    } else {
        Err(SweepAndPruneError::InvalidBounds)
    }
}
