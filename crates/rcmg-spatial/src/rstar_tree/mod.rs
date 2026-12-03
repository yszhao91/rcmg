//! 动态 R*-Tree 正交范围索引。
//!
//! 实现强制重插、R*-split、CondenseTree 和稳定 ID 查询，不拥有领域对象。

mod insertion;
mod node;
mod query;
mod removal;
mod split;
mod types;

use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use node::RStarNode;
pub use types::{RStarTreeError, RStarTreeOptions};

/// 支持动态插删移动的稳定 ID R*-Tree。
#[derive(Debug, Clone)]
pub struct RStarTree<I> {
    pub(super) entries: BTreeMap<I, AABB>,
    pub(super) locations: BTreeMap<I, usize>,
    nodes: Vec<Option<RStarNode<I>>>,
    free_nodes: Vec<usize>,
    pub(super) root: usize,
    pub(super) options: RStarTreeOptions,
}

impl<I: Ord + Clone> RStarTree<I> {
    pub fn new(options: RStarTreeOptions) -> Result<Self, RStarTreeError> {
        let options = options.validate()?;
        Ok(Self {
            entries: BTreeMap::new(),
            locations: BTreeMap::new(),
            nodes: alloc::vec![Some(RStarNode::empty_leaf())],
            free_nodes: Vec::new(),
            root: 0,
            options,
        })
    }

    pub fn build(
        entries: impl IntoIterator<Item = (I, AABB)>,
        options: RStarTreeOptions,
    ) -> Result<Self, RStarTreeError> {
        let mut tree = Self::new(options)?;
        for (id, bounds) in entries {
            tree.insert(id, bounds)?;
        }
        Ok(tree)
    }

    pub fn query_aabb(&self, bounds: &AABB) -> Vec<&I> {
        query::aabb(self, bounds)
    }
    pub fn query_sphere(&self, center: XYZ<f32>, radius: f32) -> Vec<&I> {
        query::sphere(self, center, radius)
    }
    pub fn query_ray(&self, origin: XYZ<f32>, direction: XYZ<f32>, maximum: f32) -> Vec<&I> {
        query::ray(self, origin, direction, maximum)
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
        self.entries.get(id)
    }
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
    pub fn node_count(&self) -> usize {
        self.nodes.iter().flatten().count()
    }
    pub fn height(&self) -> usize {
        self.level(self.root)
    }
    pub fn options(&self) -> RStarTreeOptions {
        self.options
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.locations.clear();
        self.nodes.clear();
        self.free_nodes.clear();
        self.nodes.push(Some(RStarNode::empty_leaf()));
        self.root = 0;
    }

    pub(super) fn level(&self, mut index: usize) -> usize {
        let mut level = 0;
        while let RStarNode::Branch { children, .. } = self.node(index) {
            let Some(child) = children.first() else { break };
            index = *child;
            level += 1;
        }
        level
    }

    pub(super) fn recompute(&mut self, index: usize) {
        let bounds = match self.node(index) {
            RStarNode::Leaf { entries, .. } => self.entry_bounds(entries),
            RStarNode::Branch { children, .. } => self.child_bounds(children),
        };
        self.node_mut(index).set_bounds(bounds);
    }

    pub(super) fn recompute_upwards(&mut self, mut current: Option<usize>) {
        while let Some(index) = current {
            self.recompute(index);
            current = self.node(index).parent();
        }
    }

    pub(super) fn entry_bounds(&self, ids: &[I]) -> AABB {
        ids.iter()
            .fold(AABB::EMPTY, |bounds, id| bounds.union(&self.entries[id]))
    }
    pub(super) fn child_bounds(&self, children: &[usize]) -> AABB {
        children.iter().fold(AABB::EMPTY, |bounds, child| {
            bounds.union(self.node(*child).bounds())
        })
    }
    fn allocate(&mut self, node: RStarNode<I>) -> usize {
        if let Some(index) = self.free_nodes.pop() {
            self.nodes[index] = Some(node);
            index
        } else {
            self.nodes.push(Some(node));
            self.nodes.len() - 1
        }
    }
    pub(super) fn release(&mut self, index: usize) {
        self.nodes[index] = None;
        self.free_nodes.push(index);
    }
    fn node(&self, index: usize) -> &RStarNode<I> {
        self.nodes[index]
            .as_ref()
            .expect("R*-Tree 节点索引必须有效")
    }
    fn node_mut(&mut self, index: usize) -> &mut RStarNode<I> {
        self.nodes[index]
            .as_mut()
            .expect("R*-Tree 节点索引必须有效")
    }
}

pub(super) fn validate_bounds(bounds: &AABB) -> Result<(), RStarTreeError> {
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
        Err(RStarTreeError::InvalidBounds)
    }
}
