//! 高阶交线无法唯一配对时，仅接纳全部原生区间已在原面边界上的局部视图。

extern crate alloc;

#[cfg(test)]
mod tests;

use alloc::vec::Vec;
use rcmg_topo::BRepTopology;

use crate::{
    ExactIntersectionGraph, FaceIntersectionChain, IntersectionMaterializeOptions,
    IntersectionOperand, MaterializedIntersectionEdge,
    exact_face_fragment_lineage::boundary_reuse::{
        OperandBoundaryOverlapArrangement, arrange_operand_boundary_overlaps,
    },
    exact_face_intersection_chain::build_validated_face_intersection_chain,
};

/// 调用方已通过原批量提取入口验证全图；本函数只作借用投影和原证书完整性检查。
///
/// 不改变全局图、strand 或两张来源面。未知、部分重叠、需新细分和任一证书失败
/// 均拒绝这条替代路径，由调用方返回原提取错误；不把内部交线当作已有边界。
pub(super) fn prepare(
    topology: &BRepTopology,
    graph: &ExactIntersectionGraph,
    operand: IntersectionOperand,
    options: IntersectionMaterializeOptions,
) -> Option<(
    Vec<FaceIntersectionChain>,
    Vec<MaterializedIntersectionEdge>,
)> {
    let mut chains = Vec::with_capacity(graph.edges.len());
    for edge in &graph.edges {
        let face = match (
            edge.first_face.operand == operand,
            edge.second_face.operand == operand,
        ) {
            (true, false) => edge.first_face,
            (false, true) => edge.second_face,
            _ => return None,
        };
        chains.push(build_validated_face_intersection_chain(graph, face, &[edge.id]).ok()?);
    }
    let OperandBoundaryOverlapArrangement::Prepared(records) =
        arrange_operand_boundary_overlaps(topology, graph, &chains, options).ok()?
    else {
        return None;
    };
    if records.len() != graph.edges.len() {
        return None;
    }
    let mut covered = alloc::vec![false; graph.edges.len()];
    for record in &records {
        let edge = graph.edges.get(record.graph_edge.0)?;
        let chain = chains.get(record.graph_edge.0)?;
        let slot = covered.get_mut(record.graph_edge.0)?;
        if *slot
            || record.graph_subrange != edge.parameter_range
            || record.source_face != chain.face
            || record.operand != operand
            || record.parent_edge != edge.parent_edge
            || record.strand_id != edge.strand_id
            || record.first_face != edge.first_face
            || record.second_face != edge.second_face
        {
            return None;
        }
        *slot = true;
    }
    covered
        .iter()
        .all(|value| *value)
        .then_some((chains, records))
}
