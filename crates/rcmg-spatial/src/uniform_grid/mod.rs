//! 类型化无限均匀网格空间索引。

mod query;
mod types;

use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

pub use types::{GridCellKey, UniformGridError, UniformGridOptions};

/// 稳定 ID 到空间单元的双向索引。
#[derive(Debug, Clone)]
pub struct UniformGridIndex<I> {
    cells: BTreeMap<GridCellKey, Vec<I>>,
    entries: BTreeMap<I, AABB>,
    memberships: BTreeMap<I, Vec<GridCellKey>>,
    options: UniformGridOptions,
}

impl<I: Ord + Clone> UniformGridIndex<I> {
    /// 创建空网格。
    pub fn new(options: UniformGridOptions) -> Result<Self, UniformGridError> {
        Ok(Self {
            cells: BTreeMap::new(),
            entries: BTreeMap::new(),
            memberships: BTreeMap::new(),
            options: options.validate()?,
        })
    }

    /// 批量构建网格。
    pub fn build(
        entries: impl IntoIterator<Item = (I, AABB)>,
        options: UniformGridOptions,
    ) -> Result<Self, UniformGridError> {
        let mut grid = Self::new(options)?;
        for (id, bounds) in entries {
            grid.insert(id, bounds)?;
        }
        Ok(grid)
    }

    /// 插入稳定 ID 和包围盒。
    pub fn insert(&mut self, id: I, bounds: AABB) -> Result<(), UniformGridError> {
        query::validate_bounds(&bounds)?;
        if self.entries.contains_key(&id) {
            return Err(UniformGridError::DuplicateId);
        }
        let keys = query::cell_keys_for_bounds(&bounds, self.options, false)?;
        for key in &keys {
            self.cells.entry(*key).or_default().push(id.clone());
        }
        self.memberships.insert(id.clone(), keys);
        self.entries.insert(id, bounds);
        Ok(())
    }

    /// 删除稳定 ID，返回原包围盒。
    pub fn remove(&mut self, id: &I) -> Option<AABB> {
        let keys = self.memberships.remove(id)?;
        for key in keys {
            let remove_cell = if let Some(ids) = self.cells.get_mut(&key) {
                if let Ok(position) = ids.binary_search(id) {
                    ids.remove(position);
                } else if let Some(position) = ids.iter().position(|candidate| candidate == id) {
                    ids.swap_remove(position);
                    ids.sort_unstable();
                }
                ids.is_empty()
            } else {
                false
            };
            if remove_cell {
                self.cells.remove(&key);
            }
        }
        self.entries.remove(id)
    }

    /// 更新稳定 ID 的包围盒，失败时保持原状态。
    pub fn update(&mut self, id: &I, bounds: AABB) -> Result<(), UniformGridError> {
        query::validate_bounds(&bounds)?;
        if !self.entries.contains_key(id) {
            return Err(UniformGridError::MissingId);
        }
        let new_keys = query::cell_keys_for_bounds(&bounds, self.options, false)?;
        self.remove_from_cells(id);
        for key in &new_keys {
            let ids = self.cells.entry(*key).or_default();
            ids.push(id.clone());
            ids.sort_unstable();
        }
        self.memberships.insert(id.clone(), new_keys);
        self.entries.insert(id.clone(), bounds);
        Ok(())
    }

    /// 查询与 AABB 精确相交的稳定 ID。
    pub fn query_aabb(&self, bounds: &AABB) -> Result<Vec<&I>, UniformGridError> {
        query::aabb(&self.cells, &self.entries, bounds, self.options)
    }

    /// 查询与球体相交的稳定 ID。
    pub fn query_sphere(&self, center: XYZ<f32>, radius: f32) -> Result<Vec<&I>, UniformGridError> {
        query::sphere(&self.cells, &self.entries, center, radius, self.options)
    }

    /// 查询有限射线段穿过的稳定 ID。
    pub fn query_ray(
        &self,
        origin: XYZ<f32>,
        direction: XYZ<f32>,
        max_distance: f32,
    ) -> Result<Vec<&I>, UniformGridError> {
        query::ray(
            &self.cells,
            &self.entries,
            origin,
            direction,
            max_distance,
            self.options,
        )
    }

    /// 返回稳定 ID 的包围盒。
    pub fn bounds(&self, id: &I) -> Option<&AABB> {
        self.entries.get(id)
    }

    pub fn clear(&mut self) {
        self.cells.clear();
        self.entries.clear();
        self.memberships.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn options(&self) -> UniformGridOptions {
        self.options
    }

    fn remove_from_cells(&mut self, id: &I) {
        let Some(keys) = self.memberships.get(id) else {
            return;
        };
        let mut empty = Vec::new();
        for key in keys {
            if let Some(ids) = self.cells.get_mut(key) {
                ids.retain(|candidate| candidate != id);
                if ids.is_empty() {
                    empty.push(*key);
                }
            }
        }
        for key in empty {
            self.cells.remove(&key);
        }
    }
}
