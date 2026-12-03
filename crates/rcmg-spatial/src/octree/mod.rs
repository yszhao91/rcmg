//! 动态松散 Octree。
//!
//! 树只保存稳定 ID 和 AABB，不拥有引擎实体、网格或 CAD 拓扑对象。

mod node;
mod query;
mod types;

use alloc::{collections::BTreeMap, vec::Vec};
use core::mem;
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use node::OctreeNode;
pub use types::{OctreeError, OctreeOptions};

/// 支持插入、删除、更新和空间查询的类型化松散 Octree。
#[derive(Debug, Clone)]
pub struct OctreeIndex<I> {
    nodes: Vec<OctreeNode<I>>,
    entries: BTreeMap<I, AABB>,
    locations: BTreeMap<I, (usize, usize)>,
    root_bounds: AABB,
    options: OctreeOptions,
}

impl<I: Ord + Clone> OctreeIndex<I> {
    /// 创建空索引。
    pub fn new(root_bounds: AABB, options: OctreeOptions) -> Result<Self, OctreeError> {
        validate_bounds(&root_bounds)?;
        let options = options.validate()?;
        Ok(Self {
            nodes: alloc::vec![OctreeNode::root(root_bounds, options.looseness)],
            entries: BTreeMap::new(),
            locations: BTreeMap::new(),
            root_bounds,
            options,
        })
    }

    /// 批量构建索引。
    pub fn build(
        root_bounds: AABB,
        entries: impl IntoIterator<Item = (I, AABB)>,
        options: OctreeOptions,
    ) -> Result<Self, OctreeError> {
        let mut index = Self::new(root_bounds, options)?;
        for (id, bounds) in entries {
            index.insert(id, bounds)?;
        }
        Ok(index)
    }

    /// 插入稳定 ID 和包围盒。
    pub fn insert(&mut self, id: I, bounds: AABB) -> Result<(), OctreeError> {
        validate_bounds(&bounds)?;
        if !self.root_bounds.contains_aabb(&bounds) {
            return Err(OctreeError::OutsideRoot);
        }
        if self.entries.contains_key(&id) {
            return Err(OctreeError::DuplicateId);
        }
        self.entries.insert(id.clone(), bounds);
        let node = self.find_storage_node(0, &bounds);
        self.attach(node, id);
        self.split_if_needed(node);
        Ok(())
    }

    /// 删除稳定 ID，返回它原来的包围盒。
    pub fn remove(&mut self, id: &I) -> Option<AABB> {
        self.detach(id)?;
        self.entries.remove(id)
    }

    /// 更新稳定 ID 的包围盒。
    pub fn update(&mut self, id: &I, bounds: AABB) -> Result<(), OctreeError> {
        validate_bounds(&bounds)?;
        if !self.root_bounds.contains_aabb(&bounds) {
            return Err(OctreeError::OutsideRoot);
        }
        if !self.entries.contains_key(id) {
            return Err(OctreeError::MissingId);
        }
        self.detach(id).expect("已验证的 Octree ID 必须有节点位置");
        self.entries.insert(id.clone(), bounds);
        let node = self.find_storage_node(0, &bounds);
        self.attach(node, id.clone());
        self.split_if_needed(node);
        Ok(())
    }

    /// 重设根范围并重建节点层次，稳定 ID 保持不变。
    pub fn rebuild_root(&mut self, root_bounds: AABB) -> Result<(), OctreeError> {
        validate_bounds(&root_bounds)?;
        if self
            .entries
            .values()
            .any(|bounds| !root_bounds.contains_aabb(bounds))
        {
            return Err(OctreeError::OutsideRoot);
        }
        self.root_bounds = root_bounds;
        self.nodes = alloc::vec![OctreeNode::root(root_bounds, self.options.looseness)];
        self.locations.clear();
        let ids = self.entries.keys().cloned().collect::<Vec<_>>();
        for id in ids {
            let bounds = self.entries[&id];
            let node = self.find_storage_node(0, &bounds);
            self.attach(node, id);
            self.split_if_needed(node);
        }
        Ok(())
    }

    /// 查询与 AABB 相交的稳定 ID。
    pub fn query_aabb(&self, bounds: &AABB) -> Vec<&I> {
        query::aabb(&self.nodes, &self.entries, bounds)
    }

    /// 查询与球体相交的稳定 ID。
    pub fn query_sphere(&self, center: XYZ<f32>, radius: f32) -> Vec<&I> {
        query::sphere(&self.nodes, &self.entries, center, radius)
    }

    /// 查询射线段穿过的稳定 ID。
    pub fn query_ray(&self, origin: XYZ<f32>, direction: XYZ<f32>, max_distance: f32) -> Vec<&I> {
        query::ray(&self.nodes, &self.entries, origin, direction, max_distance)
    }

    /// 返回稳定 ID 的包围盒。
    pub fn bounds(&self, id: &I) -> Option<&AABB> {
        self.entries.get(id)
    }

    /// 删除全部条目并保留配置和根范围。
    pub fn clear(&mut self) {
        self.nodes = alloc::vec![OctreeNode::root(self.root_bounds, self.options.looseness,)];
        self.entries.clear();
        self.locations.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn root_bounds(&self) -> AABB {
        self.root_bounds
    }

    pub fn options(&self) -> OctreeOptions {
        self.options
    }

    fn find_storage_node(&self, start: usize, bounds: &AABB) -> usize {
        let mut current = start;
        loop {
            let Some(children) = self.nodes[current].children else {
                return current;
            };
            let child = children[node::child_octant(&self.nodes[current].tight_bounds, bounds)];
            if !self.nodes[child].loose_bounds.contains_aabb(bounds) {
                return current;
            }
            current = child;
        }
    }

    fn attach(&mut self, node: usize, id: I) {
        let position = self.nodes[node].entries.len();
        self.locations.insert(id.clone(), (node, position));
        self.nodes[node].entries.push(id);
    }

    fn detach(&mut self, id: &I) -> Option<()> {
        let (node, position) = self.locations.remove(id)?;
        self.nodes[node].entries.swap_remove(position);
        if let Some(moved) = self.nodes[node].entries.get(position) {
            self.locations.insert(moved.clone(), (node, position));
        }
        Some(())
    }

    fn split_if_needed(&mut self, node_index: usize) {
        if self.nodes[node_index].depth >= self.options.max_depth
            || self.nodes[node_index].entries.len() <= self.options.max_entries
        {
            return;
        }
        if self.nodes[node_index].children.is_none() {
            let children =
                node::append_children(&mut self.nodes, node_index, self.options.looseness);
            self.nodes[node_index].children = Some(children);
        }
        let ids = mem::take(&mut self.nodes[node_index].entries);
        for id in ids {
            let bounds = self.entries[&id];
            let target = self.find_storage_node(node_index, &bounds);
            self.attach(target, id);
        }
        if let Some(children) = self.nodes[node_index].children {
            for child in children {
                self.split_if_needed(child);
            }
        }
    }
}

fn validate_bounds(bounds: &AABB) -> Result<(), OctreeError> {
    let finite = [
        bounds.min.x,
        bounds.min.y,
        bounds.min.z,
        bounds.max.x,
        bounds.max.y,
        bounds.max.z,
    ]
    .into_iter()
    .all(f32::is_finite);
    if !finite
        || bounds.min.x > bounds.max.x
        || bounds.min.y > bounds.max.y
        || bounds.min.z > bounds.max.z
    {
        Err(OctreeError::InvalidBounds)
    } else {
        Ok(())
    }
}
