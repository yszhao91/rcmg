//! 原松散 Quadtree 的条目、节点位置与动态维护实现。

use alloc::{collections::BTreeMap, vec::Vec};
use core::mem;
use rcmg_geometry::{Box2, Point2};

use super::{
    QuadtreeError, QuadtreeOptions,
    node::{self, QuadtreeNode},
    query,
};

#[path = "growth.rs"]
mod growth;

/// 支持增量插入、删除、移动与根范围重建的二维稳定 ID 索引。
#[derive(Debug, Clone)]
pub struct QuadtreeIndex<I> {
    nodes: Vec<QuadtreeNode<I>>,
    entries: BTreeMap<I, Box2>,
    locations: BTreeMap<I, (usize, usize)>,
    root_bounds: Box2,
    root_index: usize,
    options: QuadtreeOptions,
}

impl<I: Ord + Clone> QuadtreeIndex<I> {
    pub fn new(root_bounds: Box2, options: QuadtreeOptions) -> Result<Self, QuadtreeError> {
        validate_bounds(&root_bounds)?;
        let options = options.validate()?;
        Ok(Self {
            nodes: alloc::vec![QuadtreeNode::root(root_bounds, options.looseness)],
            entries: BTreeMap::new(),
            locations: BTreeMap::new(),
            root_bounds,
            root_index: 0,
            options,
        })
    }

    pub fn build(
        root_bounds: Box2,
        entries: impl IntoIterator<Item = (I, Box2)>,
        options: QuadtreeOptions,
    ) -> Result<Self, QuadtreeError> {
        let mut tree = Self::new(root_bounds, options)?;
        for (id, bounds) in entries {
            tree.insert(id, bounds)?;
        }
        Ok(tree)
    }

    pub fn insert(&mut self, id: I, bounds: Box2) -> Result<(), QuadtreeError> {
        validate_bounds(&bounds)?;
        if !self.root_bounds.contains_box(&bounds) {
            return Err(QuadtreeError::OutsideRoot);
        }
        if self.entries.contains_key(&id) {
            return Err(QuadtreeError::DuplicateId);
        }
        self.entries.insert(id.clone(), bounds);
        let node = self.storage_node(self.root_index, &bounds);
        self.attach(node, id);
        self.split_if_needed(node);
        Ok(())
    }

    pub fn update(&mut self, id: &I, bounds: Box2) -> Result<(), QuadtreeError> {
        validate_bounds(&bounds)?;
        if !self.root_bounds.contains_box(&bounds) {
            return Err(QuadtreeError::OutsideRoot);
        }
        if !self.entries.contains_key(id) {
            return Err(QuadtreeError::MissingId);
        }
        self.detach(id)
            .expect("已登记 Quadtree ID 必须拥有节点位置");
        self.entries.insert(id.clone(), bounds);
        let node = self.storage_node(self.root_index, &bounds);
        self.attach(node, id.clone());
        self.split_if_needed(node);
        Ok(())
    }

    pub fn remove(&mut self, id: &I) -> Option<Box2> {
        self.detach(id)?;
        self.entries.remove(id)
    }

    pub fn rebuild_root(&mut self, root_bounds: Box2) -> Result<(), QuadtreeError> {
        validate_bounds(&root_bounds)?;
        if self
            .entries
            .values()
            .any(|bounds| !root_bounds.contains_box(bounds))
        {
            return Err(QuadtreeError::OutsideRoot);
        }
        self.root_bounds = root_bounds;
        self.root_index = 0;
        self.nodes = alloc::vec![QuadtreeNode::root(root_bounds, self.options.looseness)];
        self.locations.clear();
        let ids = self.entries.keys().cloned().collect::<Vec<_>>();
        for id in ids {
            let node = self.storage_node(0, &self.entries[&id]);
            self.attach(node, id);
            self.split_if_needed(node);
        }
        Ok(())
    }

    pub fn query_box(&self, bounds: &Box2) -> Vec<&I> {
        query::range(&self.nodes, self.root_index, &self.entries, bounds)
    }
    pub fn query_point(&self, point: Point2) -> Vec<&I> {
        query::point(&self.nodes, self.root_index, &self.entries, point)
    }
    pub fn bounds(&self, id: &I) -> Option<&Box2> {
        self.entries.get(id)
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn root_bounds(&self) -> Box2 {
        self.root_bounds
    }
    pub fn options(&self) -> QuadtreeOptions {
        self.options
    }

    pub fn clear(&mut self) {
        self.root_index = 0;
        self.nodes = alloc::vec![QuadtreeNode::root(self.root_bounds, self.options.looseness)];
        self.entries.clear();
        self.locations.clear();
    }

    fn storage_node(&self, start: usize, bounds: &Box2) -> usize {
        let mut current = start;
        loop {
            let Some(children) = self.nodes[current].children else {
                return current;
            };
            let child = children[node::child_quadrant(&self.nodes[current], bounds)];
            if !self.nodes[child].loose_bounds.contains_box(bounds) {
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

    fn split_if_needed(&mut self, index: usize) {
        if self.nodes[index].depth >= i32::from(self.options.max_depth)
            || self.nodes[index].entries.len() <= self.options.max_entries
            || self.nodes[index].children.is_some()
            || !self.nodes[index].can_split()
        {
            return;
        }
        // storage_node 已把每个新/更新条目送到最深可接纳节点。
        // 已分裂节点的保留项都无法进入现有子节点；重复扫描只会产生二次开销。
        // 只在首次分裂时重新分配原条目，后续更新继续遵守同一归属不变量。
        let children = node::append_children(&mut self.nodes, index, self.options.looseness, None);
        self.nodes[index].children = Some(children);
        let ids = mem::take(&mut self.nodes[index].entries);
        for id in ids {
            let target = self.storage_node(index, &self.entries[&id]);
            self.attach(target, id);
        }
        for child in children {
            self.split_if_needed(child);
        }
    }
}

fn validate_bounds(bounds: &Box2) -> Result<(), QuadtreeError> {
    let values = [
        bounds.min.x(),
        bounds.min.y(),
        bounds.max.x(),
        bounds.max.y(),
    ];
    if values.into_iter().all(f32::is_finite)
        && bounds.min.x() <= bounds.max.x()
        && bounds.min.y() <= bounds.max.y()
    {
        Ok(())
    } else {
        Err(QuadtreeError::InvalidBounds)
    }
}
