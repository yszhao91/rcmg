//! 旧查询和有界查询共享唯一BVH重叠遍历；旧接口不增加逐节点观测成本。
use super::*;
use crate::query_work::{SpatialQueryBudget, SpatialQueryWorkError};
pub(super) fn legacy(tree: &BVH, query: &AABB) -> Vec<usize> {
    // CHECKED=false在单态化时移除计数/准入分支，保旧非法输入和叶误报合同。
    walk::<false, false>(tree, query, &mut SpatialQueryBudget::new(0, 0))
        .expect("旧无预算遍历不产生typed失败")
}
pub(crate) fn budgeted(
    tree: &BVH,
    query: &AABB,
    budget: &mut SpatialQueryBudget,
) -> Result<Vec<usize>, SpatialQueryWorkError> {
    crate::query_work::validate_bounds(query)?;
    if !tree.finite_bounds {
        return Err(SpatialQueryWorkError::InvalidBounds);
    }
    walk::<true, false>(tree, query, budget)
}
pub(crate) fn exact(tree: &BVH, query: &AABB) -> Result<Vec<usize>, SpatialQueryWorkError> {
    crate::query_work::validate_bounds(query)?;
    if !tree.finite_bounds {
        return Err(SpatialQueryWorkError::InvalidBounds);
    }
    walk::<false, true>(tree, query, &mut SpatialQueryBudget::new(0, 0))
}
pub(crate) fn exact_budgeted(
    tree: &BVH,
    query: &AABB,
    budget: &mut SpatialQueryBudget,
) -> Result<Vec<usize>, SpatialQueryWorkError> {
    crate::query_work::validate_bounds(query)?;
    if !tree.finite_bounds {
        return Err(SpatialQueryWorkError::InvalidBounds);
    }
    walk::<true, true>(tree, query, budget)
}
fn walk<const CHECKED: bool, const EXACT: bool>(
    tree: &BVH,
    query: &AABB,
    budget: &mut SpatialQueryBudget,
) -> Result<Vec<usize>, SpatialQueryWorkError> {
    let mut result = Vec::new();
    let mut stack = super::root_stack(tree);
    while let Some(index) = stack.pop() {
        if CHECKED {
            budget.node()?;
        }
        let node = &tree.nodes()[index];
        if CHECKED {
            crate::query_work::validate_bounds(node.aabb())?;
        }
        if !node.aabb().intersects(query) {
            continue;
        }
        match node {
            BVHNode::Leaf {
                primitive_indices, ..
            } => {
                if CHECKED {
                    budget.candidates(primitive_indices.len())?;
                }
                if EXACT {
                    for &index in primitive_indices {
                        if tree.primitive_aabbs[index].intersects(query) {
                            result.push(index);
                        }
                    }
                } else {
                    result.extend_from_slice(primitive_indices);
                }
            }
            BVHNode::Internal { left, right, .. } => {
                stack.push(*right);
                stack.push(*left);
            }
        }
    }
    result.sort_unstable();
    Ok(result)
}
