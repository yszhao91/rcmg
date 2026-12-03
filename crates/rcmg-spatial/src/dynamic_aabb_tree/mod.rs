//! 支持频繁插入、删除和移动的平衡 Dynamic AABB Tree。
//!
//! 树节点只保存稳定 ID 与派生包围盒，不拥有任何领域对象。

mod maintenance;
mod node;
mod query;
mod types;

use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use node::DynamicAabbNode;
pub use types::{DynamicAabbTreeError, DynamicAabbTreeOptions};

/// 具有 fat bounds、SAH 插入和局部旋转平衡的动态层次索引。
#[derive(Debug, Clone)]
pub struct DynamicAabbTree<I> {
    nodes: Vec<Option<DynamicAabbNode<I>>>,
    free_nodes: Vec<usize>,
    pub(super) root: Option<usize>,
    locations: BTreeMap<I, usize>,
    pub(super) exact_bounds: BTreeMap<I, AABB>,
    options: DynamicAabbTreeOptions,
}

impl<I: Ord + Clone> DynamicAabbTree<I> {
    pub fn new(options: DynamicAabbTreeOptions) -> Result<Self, DynamicAabbTreeError> {
        Ok(Self {
            nodes: Vec::new(),
            free_nodes: Vec::new(),
            root: None,
            locations: BTreeMap::new(),
            exact_bounds: BTreeMap::new(),
            options: options.validate()?,
        })
    }

    pub fn build(
        entries: impl IntoIterator<Item = (I, AABB)>,
        options: DynamicAabbTreeOptions,
    ) -> Result<Self, DynamicAabbTreeError> {
        let mut tree = Self::new(options)?;
        for (id, bounds) in entries {
            tree.insert(id, bounds)?;
        }
        Ok(tree)
    }

    pub fn insert(&mut self, id: I, bounds: AABB) -> Result<(), DynamicAabbTreeError> {
        validate_bounds(&bounds)?;
        if self.locations.contains_key(&id) {
            return Err(DynamicAabbTreeError::DuplicateId);
        }
        let leaf = self.allocate(DynamicAabbNode::leaf(id.clone(), self.fatten(bounds)));
        self.locations.insert(id.clone(), leaf);
        self.exact_bounds.insert(id, bounds);
        self.insert_leaf(leaf);
        Ok(())
    }

    /// 更新精确包围盒；返回是否因越出 fat bounds 而重插节点。
    pub fn update(&mut self, id: &I, bounds: AABB) -> Result<bool, DynamicAabbTreeError> {
        validate_bounds(&bounds)?;
        let leaf = *self
            .locations
            .get(id)
            .ok_or(DynamicAabbTreeError::MissingId)?;
        self.exact_bounds.insert(id.clone(), bounds);
        if self.node(leaf).bounds.contains_aabb(&bounds) {
            return Ok(false);
        }
        self.remove_leaf(leaf);
        let fat_bounds = self.fatten(bounds);
        self.node_mut(leaf).bounds = fat_bounds;
        self.insert_leaf(leaf);
        Ok(true)
    }

    pub fn remove(&mut self, id: &I) -> Option<AABB> {
        let leaf = self.locations.remove(id)?;
        self.remove_leaf(leaf);
        self.release(leaf);
        self.exact_bounds.remove(id)
    }

    pub fn query_aabb(&self, bounds: &AABB) -> Vec<&I> {
        query::aabb(self, bounds)
    }

    pub fn query_ray(&self, origin: XYZ<f32>, direction: XYZ<f32>, max_distance: f32) -> Vec<&I> {
        query::ray(self, origin, direction, max_distance)
    }

    pub fn query_self_pairs(&self) -> Vec<(&I, &I)> {
        let mut pairs = Vec::new();
        for (id, bounds) in &self.exact_bounds {
            for other in self.query_aabb(bounds) {
                if id < other {
                    pairs.push((id, other));
                }
            }
        }
        pairs
    }

    pub fn bounds(&self, id: &I) -> Option<&AABB> {
        self.exact_bounds.get(id)
    }
    pub fn len(&self) -> usize {
        self.locations.len()
    }
    pub fn is_empty(&self) -> bool {
        self.locations.is_empty()
    }
    pub fn height(&self) -> i32 {
        self.root.map_or(0, |root| self.node(root).height)
    }
    pub fn options(&self) -> DynamicAabbTreeOptions {
        self.options
    }

    /// 当前内部节点总表面积相对根表面积的比值，可用于重建质量决策。
    pub fn area_ratio(&self) -> f32 {
        let Some(root) = self.root else { return 0.0 };
        let root_area = self.node(root).bounds.surface_area();
        if root_area <= 0.0 {
            return 0.0;
        }
        self.nodes
            .iter()
            .flatten()
            .map(|node| node.bounds.surface_area())
            .sum::<f32>()
            / root_area
    }

    pub fn clear(&mut self) {
        self.nodes.clear();
        self.free_nodes.clear();
        self.root = None;
        self.locations.clear();
        self.exact_bounds.clear();
    }

    fn insert_leaf(&mut self, leaf: usize) {
        let Some(sibling) = self.best_sibling(self.node(leaf).bounds) else {
            self.root = Some(leaf);
            self.node_mut(leaf).parent = None;
            return;
        };
        let old_parent = self.node(sibling).parent;
        let bounds = self.node(sibling).bounds.union(&self.node(leaf).bounds);
        let height = self.node(sibling).height + 1;
        let parent = self.allocate(DynamicAabbNode::branch(sibling, leaf, bounds, height));
        self.node_mut(parent).parent = old_parent;
        self.node_mut(sibling).parent = Some(parent);
        self.node_mut(leaf).parent = Some(parent);
        if let Some(old_parent) = old_parent {
            if self.node(old_parent).left == Some(sibling) {
                self.node_mut(old_parent).left = Some(parent);
            } else {
                self.node_mut(old_parent).right = Some(parent);
            }
        } else {
            self.root = Some(parent);
        }
        self.fix_upward(Some(parent));
    }

    fn remove_leaf(&mut self, leaf: usize) {
        if self.root == Some(leaf) {
            self.root = None;
            self.node_mut(leaf).parent = None;
            return;
        }
        let parent = self.node(leaf).parent.expect("非根叶节点必须有父节点");
        let grandparent = self.node(parent).parent;
        let sibling = if self.node(parent).left == Some(leaf) {
            self.node(parent).right.expect("分支必须有右子节点")
        } else {
            self.node(parent).left.expect("分支必须有左子节点")
        };
        if let Some(grandparent) = grandparent {
            if self.node(grandparent).left == Some(parent) {
                self.node_mut(grandparent).left = Some(sibling);
            } else {
                self.node_mut(grandparent).right = Some(sibling);
            }
            self.node_mut(sibling).parent = Some(grandparent);
            self.release(parent);
            self.fix_upward(Some(grandparent));
        } else {
            self.root = Some(sibling);
            self.node_mut(sibling).parent = None;
            self.release(parent);
        }
        self.node_mut(leaf).parent = None;
    }

    fn best_sibling(&self, leaf_bounds: AABB) -> Option<usize> {
        let mut index = self.root?;
        while !self.node(index).is_leaf() {
            let node = self.node(index);
            let left = node.left.expect("分支必须有左子节点");
            let right = node.right.expect("分支必须有右子节点");
            let combined = node.bounds.union(&leaf_bounds);
            let direct = 2.0 * combined.surface_area();
            let inherited = 2.0 * (combined.surface_area() - node.bounds.surface_area());
            let left_cost = branch_cost(self.node(left), leaf_bounds, inherited);
            let right_cost = branch_cost(self.node(right), leaf_bounds, inherited);
            if direct < left_cost && direct < right_cost {
                break;
            }
            index = if left_cost < right_cost { left } else { right };
        }
        Some(index)
    }

    fn fatten(&self, bounds: AABB) -> AABB {
        bounds.expand(self.options.fat_margin)
    }

    fn allocate(&mut self, node: DynamicAabbNode<I>) -> usize {
        if let Some(index) = self.free_nodes.pop() {
            self.nodes[index] = Some(node);
            index
        } else {
            self.nodes.push(Some(node));
            self.nodes.len() - 1
        }
    }

    fn release(&mut self, index: usize) {
        self.nodes[index] = None;
        self.free_nodes.push(index);
    }
    fn node(&self, index: usize) -> &DynamicAabbNode<I> {
        self.nodes[index].as_ref().expect("动态树节点索引必须有效")
    }
    fn node_mut(&mut self, index: usize) -> &mut DynamicAabbNode<I> {
        self.nodes[index].as_mut().expect("动态树节点索引必须有效")
    }
}

fn branch_cost<I>(node: &DynamicAabbNode<I>, bounds: AABB, inherited: f32) -> f32 {
    let combined = node.bounds.union(&bounds).surface_area();
    if node.is_leaf() {
        combined + inherited
    } else {
        combined - node.bounds.surface_area() + inherited
    }
}

fn validate_bounds(bounds: &AABB) -> Result<(), DynamicAabbTreeError> {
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
        Err(DynamicAabbTreeError::InvalidBounds)
    }
}
