//! 原同源完整BLAS的有界元素候选；领域只选V/E，不建立另一个几何索引。
use super::{BRepPickElement, BRepPickError, BRepPickIndex, SpatialQueryBudget, element_key};
use crate::{EdgeId, VertexId};
use alloc::vec::Vec;
use rcmg_geometry::AABB;

impl BRepPickIndex {
    /// 输入必须覆盖同次原V/E/F完整表；counts仅证覆盖，调用者仍须证源Arc/修订身份。
    /// 只查询顶点/边，预算由同一对象TLAS与所有BLAS累计实际节点/叶候选消耗。
    /// 叶误报保留；预算失败不会返回部分列表，不能被消费者转成空命中。
    pub fn query_edge_vertex_candidates_budgeted(
        &self,
        bounds: &AABB,
        expected_counts: [usize; 3],
        budget: &mut SpatialQueryBudget,
    ) -> Result<Vec<BRepPickElement>, BRepPickError> {
        if ![
            (bounds.min.x, bounds.max.x),
            (bounds.min.y, bounds.max.y),
            (bounds.min.z, bounds.max.z),
        ]
        .into_iter()
        .all(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo <= hi)
        {
            return Err(BRepPickError::InvalidInput("B-Rep候选范围必须有限且有序"));
        }
        if self.geometry_counts() != expected_counts {
            return Err(BRepPickError::InvalidInput(
                "B-Rep候选索引覆盖与原拓扑数量不一致",
            ));
        }
        let mut output = Vec::new();
        for (kind, index) in [&self.vertex_index, &self.edge_index]
            .into_iter()
            .enumerate()
        {
            let Some(index) = index else { continue };
            for id in index
                .query_aabb_budgeted(bounds, budget)
                .map_err(BRepPickError::Spatial)?
            {
                output.push(if kind == 0 {
                    BRepPickElement::Vertex(VertexId(*id))
                } else {
                    BRepPickElement::Edge(EdgeId(*id))
                });
            }
        }
        output.sort_by_key(|element| element_key(*element));
        output.dedup();
        Ok(output)
    }
}

#[cfg(test)]
mod tests;
