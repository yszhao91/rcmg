//! Morton 排序批量装载的不可变 Packed R-Tree。
//!
//! 面向静态、范围查询占主导的数据；动态更新由 Dynamic AABB Tree 或后续 R*-Tree 负责。

mod build;
mod node;
mod query;
mod types;

use alloc::{collections::BTreeMap, collections::BTreeSet, vec::Vec};
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use node::PackedRTreeNode;
pub use types::{PackedRTreeError, PackedRTreeOptions};

/// 高扇出、缓存友好的静态稳定 ID 范围索引。
#[derive(Debug, Clone)]
pub struct PackedRTree<I> {
    pub(super) entries: Vec<(I, AABB)>,
    locations: BTreeMap<I, usize>,
    nodes: Vec<PackedRTreeNode>,
    pub(super) root: Option<usize>,
    options: PackedRTreeOptions,
}

impl<I: Ord + Clone> PackedRTree<I> {
    pub fn build(
        entries: impl IntoIterator<Item = (I, AABB)>,
        options: PackedRTreeOptions,
    ) -> Result<Self, PackedRTreeError> {
        let options = options.validate()?;
        let mut entries = entries.into_iter().collect::<Vec<_>>();
        let mut ids = BTreeSet::new();
        for (id, bounds) in &entries {
            validate_bounds(bounds)?;
            if !ids.insert(id.clone()) {
                return Err(PackedRTreeError::DuplicateId);
            }
        }
        let (nodes, root) = build::hierarchy(&mut entries, options.max_children);
        let locations = entries
            .iter()
            .enumerate()
            .map(|(index, (id, _))| (id.clone(), index))
            .collect();
        Ok(Self {
            entries,
            locations,
            nodes,
            root,
            options,
        })
    }

    pub fn query_aabb(&self, bounds: &AABB) -> Vec<&I> {
        query::aabb(self, bounds)
    }
    pub fn query_sphere(&self, center: XYZ<f32>, radius: f32) -> Vec<&I> {
        query::sphere(self, center, radius)
    }
    pub fn query_ray(&self, origin: XYZ<f32>, direction: XYZ<f32>, max_distance: f32) -> Vec<&I> {
        query::ray(self, origin, direction, max_distance)
    }

    pub fn query_self_pairs(&self) -> Vec<(&I, &I)> {
        let mut pairs = Vec::new();
        for (id, bounds) in &self.entries {
            for other in self.query_aabb(bounds) {
                if id < other {
                    pairs.push((id, other));
                }
            }
        }
        pairs
    }

    pub fn bounds(&self, id: &I) -> Option<&AABB> {
        self.locations.get(id).map(|index| &self.entries[*index].1)
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }
    pub fn options(&self) -> PackedRTreeOptions {
        self.options
    }
}

fn validate_bounds(bounds: &AABB) -> Result<(), PackedRTreeError> {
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
        Err(PackedRTreeError::InvalidBounds)
    }
}
