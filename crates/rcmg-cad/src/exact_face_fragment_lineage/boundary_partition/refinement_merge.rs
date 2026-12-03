//! 同一事务发现的多个交线图细分增量合并。

use alloc::vec::Vec;

use crate::{ExactIntersectionEdge, ExactIntersectionGraph, FaceFragmentLineageError};

use super::{add_interior_cut, rebuild_graph};

/// 将多个基于同一权威图的独立细分请求合并并只重建一次。
pub(crate) fn merge_graph_refinements(
    base: &ExactIntersectionGraph,
    refinements: &[ExactIntersectionGraph],
) -> Result<ExactIntersectionGraph, FaceFragmentLineageError> {
    if refinements.is_empty()
        || refinements
            .iter()
            .any(|graph| graph.tolerance.to_bits() != base.tolerance.to_bits())
    {
        return Err(FaceFragmentLineageError::InvalidInput);
    }
    let mut cuts = alloc::vec![Vec::<f32>::new(); base.edges.len()];
    for refinement in refinements {
        for refined in &refinement.edges {
            for parameter in [refined.parameter_range.0, refined.parameter_range.1] {
                for source in base
                    .edges
                    .iter()
                    .filter(|source| same_lineage(source, refined))
                {
                    let minimum = source.parameter_range.0.min(source.parameter_range.1);
                    let maximum = source.parameter_range.0.max(source.parameter_range.1);
                    if parameter < minimum
                        || parameter > maximum
                        || parameter.to_bits() == source.parameter_range.0.to_bits()
                        || parameter.to_bits() == source.parameter_range.1.to_bits()
                    {
                        continue;
                    }
                    add_interior_cut(base, source.id, parameter, &mut cuts);
                }
            }
        }
    }
    if cuts.iter().all(Vec::is_empty) {
        // 细分候选只能向基图添加切点；没有新增切点时不得用候选替换基图，
        // 否则候选中的微边清理会令固定点演算回退甚至振荡。
        return Ok(base.clone());
    }
    rebuild_graph(base, &mut cuts)
}

fn same_lineage(source: &ExactIntersectionEdge, refined: &ExactIntersectionEdge) -> bool {
    source.parent_edge == refined.parent_edge
        && source.strand_id == refined.strand_id
        && source.first_face == refined.first_face
        && source.second_face == refined.second_face
        && source.source_name == refined.source_name
}
